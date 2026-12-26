// Runtime of @ricemath/datelogic: it loads the WebAssembly module, moves plain values in and out of
// its memory, and turns a status of the library into an error. It has no date logic of its own:
// every result comes from the Rust library.
import { readFileSync } from 'node:fs';
import { signatures } from './signatures.js';

const STATUS = ['ok', 'null-pointer', 'invalid-utf8', 'buffer-too-small', 'error', 'panic'];
const DATETIME_SIZE = 40;
const DIFFERENCE_SIZE = 56;
const DIFFERENCE_FIELDS = ['years', 'months', 'weeks', 'days', 'hours', 'minutes', 'seconds'];

/** The error of every function when the library rejects the input. */
export class DatelogicError extends Error {
  constructor(kind, argument, reason, message) {
    super(message ?? `${kind}${argument ? ` in argument ${argument}` : ''}${reason ? `, reason ${reason}` : ''}`);
    this.name = 'DatelogicError';
    this.kind = kind;
    this.argument = argument;
    this.reason = reason;
  }
}

const wasmPath = new URL('./ricemath_datelogic_wasm.wasm', import.meta.url);
let exportsCache = null;
function wasm() {
  if (exportsCache === null) {
    let bytes;
    try {
      bytes = readFileSync(wasmPath);
    } catch {
      throw new DatelogicError('missing-module', null, 0,
        'ricemath_datelogic_wasm.wasm is not in the package folder: run tools/build_wasm.sh');
    }
    exportsCache = new WebAssembly.Instance(new WebAssembly.Module(bytes), {}).exports;
  }
  return exportsCache;
}

const HANDLE_FREE = {
  settings: 'settingsContextFree',
  recurrence: 'recurrenceRecurrenceFree',
  datevalue: 'dateSetDatevalueFree',
  business_calendar: 'businessCalendarFree',
};

/** A handle of the library. Call `free()` when you do not need it any more. */
class Handle {
  constructor(type, pointer) {
    this.type = type;
    this.pointer = pointer;
  }

  free() {
    if (this.pointer !== 0) {
      const pointer = this.pointer;
      call(bySignature.get(HANDLE_FREE[this.type]), [this]);
      this.pointer = 0;
      return pointer;
    }
    return 0;
  }
}

// ---- dates -------------------------------------------------------------------------------------

const ISO = /^(-?\d{4,})-(\d{2})-(\d{2})(?:[T ](\d{2}):(\d{2})(?::(\d{2}))?(?:\.\d+)?)?\s*(Z|[+-]\d{2}:?\d{2})?$/;

/** Gives a date-time object from ISO text, or throws a DatelogicError. */
export function fromIso(text, argument = 'text') {
  const m = typeof text === 'string' ? ISO.exec(text.trim()) : null;
  if (m === null) throw new DatelogicError('invalid-date-text', argument, 0, `not ISO date text in ${argument}`);
  let offsetSeconds = 0;
  if (m[7] && m[7] !== 'Z') {
    const digits = m[7].replace(':', '');
    offsetSeconds = (digits[0] === '-' ? -1 : 1) * (Number(digits.slice(1, 3)) * 3600 + Number(digits.slice(3, 5)) * 60);
  }
  return {
    year: Number(m[1]), month: Number(m[2]), day: Number(m[3]),
    hour: Number(m[4] ?? 0), minute: Number(m[5] ?? 0), second: Number(m[6] ?? 0),
    offsetSeconds, zoneIndex: 0,
  };
}

/** Gives a date-time object from a JavaScript `Date` (in UTC). */
export function fromDate(date) {
  if (!(date instanceof Date) || Number.isNaN(date.getTime())) {
    throw new DatelogicError('invalid-date', 'date', 0, 'not a valid Date');
  }
  return {
    year: date.getUTCFullYear(), month: date.getUTCMonth() + 1, day: date.getUTCDate(),
    hour: date.getUTCHours(), minute: date.getUTCMinutes(), second: date.getUTCSeconds(),
    offsetSeconds: 0, zoneIndex: 0,
  };
}

function normalize(value, argument) {
  if (value instanceof Date) return fromDate(value);
  if (typeof value === 'string') return fromIso(value, argument);
  if (value !== null && typeof value === 'object' && Number.isInteger(value.year)) {
    return {
      year: value.year, month: value.month ?? 1, day: value.day ?? 1,
      hour: value.hour ?? 0, minute: value.minute ?? 0, second: value.second ?? 0,
      offsetSeconds: value.offsetSeconds ?? 0, zoneIndex: value.zoneIndex ?? 0,
    };
  }
  throw new DatelogicError('invalid-type', argument, 0, `${argument} must be a date-time object, ISO text or a Date`);
}

const pad = (n, width = 2) => String(Math.abs(n)).padStart(width, '0');

/** Gives ISO text from a date-time (with the offset when it is not 0). */
export function toIso(value) {
  const v = normalize(value, 'value');
  let text = `${v.year < 0 ? '-' : ''}${pad(v.year, 4)}-${pad(v.month)}-${pad(v.day)}T${pad(v.hour)}:${pad(v.minute)}:${pad(v.second)}`;
  if (v.offsetSeconds !== 0) {
    const a = Math.abs(v.offsetSeconds);
    text += `${v.offsetSeconds < 0 ? '-' : '+'}${pad(Math.floor(a / 3600))}:${pad(Math.floor(a / 60) % 60)}`;
  } else {
    text += 'Z';
  }
  return text;
}

/** Gives a JavaScript `Date` from a date-time (the offset is applied). */
export function toDate(value) {
  const v = normalize(value, 'value');
  const date = new Date(0);
  date.setUTCFullYear(v.year, v.month - 1, v.day);
  date.setUTCHours(v.hour, v.minute, v.second, 0);
  return new Date(date.getTime() - v.offsetSeconds * 1000);
}

// ---- calls -------------------------------------------------------------------------------------

const bySignature = new Map(signatures.map((s) => [s.name, s]));
export const functionNames = Object.freeze(signatures.map((s) => s.name));
const OUT_SIZE = { 'o:i64': 8, 'o:i32': 4, 'o:u32': 4, 'o:datetime': DATETIME_SIZE, 'o:difference': DIFFERENCE_SIZE, 'o:u32x12': 48, 'o:handle': 4 };

function bad(argument, what) {
  return new DatelogicError('invalid-type', argument, 0, `${argument} must be ${what}`);
}

function call(sig, args) {
  const api = wasm();
  const blocks = [];
  const alloc = (size) => {
    const pointer = api.rm_wasm_alloc(size);
    blocks.push([pointer, size]);
    return pointer;
  };
  const view = () => new DataView(api.memory.buffer);
  const inputs = sig.params.filter((p) => !p.kind.startsWith('o:'));
  if (args.length > inputs.length) {
    throw new DatelogicError('invalid-arguments', null, 0, `${sig.name} takes ${inputs.length} arguments, ${args.length} were given`);
  }
  try {
    const cArgs = [];
    const argNames = []; // the name of each C argument, for the number of the detail
    const outs = [];
    let next = 0;
    const clock = new Date();
    for (const p of sig.params) {
      const kind = p.kind;
      if (kind.startsWith('o:')) {
        outs.push({ p, cIndex: cArgs.length });
        if (kind === 'o:text') {
          cArgs.push(0, 0, 0); argNames.push(p.name, p.name, p.name);
        } else if (kind === 'o:datetimes') {
          cArgs.push(0, 0, 0); argNames.push(p.name, p.name, p.name);
        } else {
          p.pointer = undefined;
          cArgs.push(alloc(OUT_SIZE[kind])); argNames.push(p.name);
        }
        continue;
      }
      let arg = args[next++];
      if (arg === undefined && (p.name === 'now' || p.name === 'today') && kind === 'datetime') arg = clock;
      if (arg === undefined) throw bad(p.name, 'given');
      switch (kind) {
        case 'i64': {
          if (typeof arg === 'bigint') { cArgs.push(arg); } else if (Number.isSafeInteger(arg)) { cArgs.push(BigInt(arg)); } else throw bad(p.name, 'a whole number');
          argNames.push(p.name);
          break;
        }
        case 'i32': case 'u32': case 'size': case 'f64': {
          const n = typeof arg === 'boolean' ? Number(arg) : arg;
          if (typeof n !== 'number' || !Number.isFinite(n) || (kind !== 'f64' && !Number.isInteger(n))) throw bad(p.name, 'a whole number');
          if (kind !== 'i32' && kind !== 'f64' && n < 0) throw bad(p.name, 'not negative');
          cArgs.push(n); argNames.push(p.name);
          break;
        }
        case 'text': {
          if (typeof arg !== 'string') throw bad(p.name, 'text');
          const bytes = new TextEncoder().encode(arg);
          const pointer = alloc(bytes.length);
          new Uint8Array(api.memory.buffer, pointer, bytes.length).set(bytes);
          cArgs.push(pointer, bytes.length); argNames.push(p.name, p.name);
          break;
        }
        case 'i64s': {
          if (!Array.isArray(arg)) throw bad(p.name, 'a list of whole numbers');
          const pointer = alloc(arg.length * 8);
          arg.forEach((n, i) => {
            if (!Number.isSafeInteger(n)) throw bad(p.name, 'a list of whole numbers');
            view().setBigInt64(pointer + i * 8, BigInt(n), true);
          });
          cArgs.push(pointer, arg.length); argNames.push(p.name, p.name);
          break;
        }
        case 'datetime': {
          const v = normalize(arg, p.name);
          for (const key of ['year', 'month', 'day', 'hour', 'minute', 'second', 'offsetSeconds', 'zoneIndex']) {
            if (!Number.isSafeInteger(v[key])) throw bad(`${p.name}.${key}`, 'a whole number');
          }
          const pointer = alloc(DATETIME_SIZE);
          const dv = view();
          dv.setBigInt64(pointer, BigInt(v.year), true);
          [v.month, v.day, v.hour, v.minute, v.second, v.offsetSeconds, v.zoneIndex].forEach((n, i) => dv.setInt32(pointer + 8 + i * 4, n, true));
          cArgs.push(pointer); argNames.push(p.name);
          break;
        }
        case 'difference': {
          if (arg === null || typeof arg !== 'object') throw bad(p.name, 'a difference object');
          const pointer = alloc(DIFFERENCE_SIZE);
          DIFFERENCE_FIELDS.forEach((field, i) => {
            const n = arg[field] ?? 0;
            if (!Number.isSafeInteger(n)) throw bad(`${p.name}.${field}`, 'a whole number');
            view().setBigInt64(pointer + i * 8, BigInt(n), true);
          });
          cArgs.push(pointer); argNames.push(p.name);
          break;
        }
        case 'handle': {
          if (!(arg instanceof Handle) || arg.type !== p.handle) throw bad(p.name, `a ${p.handle} handle`);
          if (arg.pointer === 0) throw new DatelogicError('freed-handle', p.name, 0, `${p.name} is freed`);
          cArgs.push(arg.pointer); argNames.push(p.name);
          break;
        }
        default:
          throw new DatelogicError('internal', p.name, 0, `unknown kind ${kind}`);
      }
    }
    const detail = alloc(12);
    const fn = api[sig.c];
    const textOut = outs.find((o) => o.p.kind === 'o:text' || o.p.kind === 'o:datetimes');
    let capacity = textOut ? (textOut.p.kind === 'o:text' ? 256 : 64) : 0;
    let status;
    let needed = 0;
    for (let attempt = 0; attempt < 3; attempt += 1) {
      let neededPointer = 0;
      let bufferPointer = 0;
      if (textOut) {
        const unit = textOut.p.kind === 'o:text' ? 1 : DATETIME_SIZE;
        bufferPointer = alloc(Math.max(capacity * unit, 1));
        neededPointer = alloc(4);
        cArgs.splice(textOut.cIndex, 3, bufferPointer, capacity, neededPointer);
      }
      try {
        status = fn(...cArgs, detail);
      } catch (error) {
        if (error instanceof WebAssembly.RuntimeError) throw new DatelogicError('trap', null, 0, `the module stopped: ${error.message}`);
        throw error;
      }
      if (textOut) needed = view().getUint32(neededPointer, true);
      if (status === 3 && textOut && needed > capacity) { capacity = needed; continue; }
      break;
    }
    if (status !== 0) {
      const dv = view();
      const argument = dv.getInt32(detail + 4, true);
      // The library does not name the argument of a typed error (-1). With one input only, that is it.
      const named = argument >= 0 ? (argNames[argument] ?? null) : (inputs.length === 1 ? inputs[0].name : null);
      throw new DatelogicError(STATUS[dv.getInt32(detail, true)] ?? 'error', named, dv.getInt32(detail + 8, true));
    }
    const results = outs.map(({ p, cIndex }) => {
      const dv = view();
      const pointer = cArgs[cIndex];
      switch (p.kind) {
        case 'o:i64': return Number(dv.getBigInt64(pointer, true));
        case 'o:i32': return dv.getInt32(pointer, true);
        case 'o:u32': return dv.getUint32(pointer, true);
        case 'o:u32x12': return Array.from({ length: 12 }, (_, i) => dv.getUint32(pointer + i * 4, true));
        case 'o:difference': return readDifference(dv, pointer);
        case 'o:datetime': return readDateTime(dv, pointer);
        case 'o:handle': return new Handle(p.handle, dv.getUint32(pointer, true));
        case 'o:text': return new TextDecoder().decode(new Uint8Array(api.memory.buffer, pointer, needed));
        case 'o:datetimes': return Array.from({ length: needed }, (_, i) => readDateTime(dv, pointer + i * DATETIME_SIZE));
        default: throw new DatelogicError('internal', p.name, 0, `unknown kind ${p.kind}`);
      }
    });
    if (outs.length === 0) return undefined;
    if (outs.length === 1) return results[0];
    return Object.fromEntries(outs.map(({ p }, i) => [p.name, results[i]]));
  } finally {
    for (const [pointer, size] of blocks) api.rm_wasm_free(pointer, size);
  }
}

function readDateTime(dv, pointer) {
  return {
    year: Number(dv.getBigInt64(pointer, true)),
    month: dv.getInt32(pointer + 8, true), day: dv.getInt32(pointer + 12, true),
    hour: dv.getInt32(pointer + 16, true), minute: dv.getInt32(pointer + 20, true),
    second: dv.getInt32(pointer + 24, true), offsetSeconds: dv.getInt32(pointer + 28, true),
    zoneIndex: dv.getInt32(pointer + 32, true),
  };
}

function readDifference(dv, pointer) {
  return Object.fromEntries(DIFFERENCE_FIELDS.map((f, i) => [f, Number(dv.getBigInt64(pointer + i * 8, true))]));
}

/** Makes the JavaScript function of one signature. */
export function bind(name) {
  const sig = bySignature.get(name);
  const fn = (...args) => call(sig, args);
  Object.defineProperty(fn, 'name', { value: name });
  return fn;
}

// ---- settings ----------------------------------------------------------------------------------

function seconds(text, argument) {
  const m = typeof text === 'string' ? /^(\d{1,2}):(\d{2})(?::(\d{2}))?$/.exec(text) : null;
  if (m === null) throw bad(argument, 'a time like "09:00"');
  return Number(m[1]) * 3600 + Number(m[2]) * 60 + Number(m[3] ?? 0);
}

/** Makes a settings handle from plain options: language, dateOrder, holidays, workingDay. */
export function createSettings(options = {}) {
  const run = (name, ...args) => call(bySignature.get(name), args);
  const settings = run('settingsContextNew');
  try {
    if (options.language !== undefined) run('settingsSetLanguage', settings, options.language);
    if (options.dateOrder !== undefined) {
      if (options.dateOrder !== 'month-first' && options.dateOrder !== 'day-first') throw bad('dateOrder', '"month-first" or "day-first"');
      run('settingsSetDateOrder', settings, options.dateOrder === 'month-first' ? 1 : 0);
    }
    for (const holiday of options.holidays ?? []) run('settingsContextAddHoliday', settings, holiday.date, holiday.name);
    if (options.workingDay !== undefined) {
      run('settingsSetWorkingDay', settings, seconds(options.workingDay.start, 'workingDay.start'), seconds(options.workingDay.end, 'workingDay.end'));
    }
  } catch (error) {
    settings.free();
    throw error;
  }
  return settings;
}
