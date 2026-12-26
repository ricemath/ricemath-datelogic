// The Excel functions of RICEMATH.DATELOGIC. Each function calls one function of the package in
// wasm/js. This file has no date logic: it moves Excel values (numbers, text, ranges) in and out.
import * as dl from '../../wasm/js/index.js';
import { ExcelError } from './model.js';
import type { Cell, FunctionSpec, OutSpec, ParamSpec, Value } from './model.js';
import { specs } from './spec.generated.js';

export { ExcelError } from './model.js';
export type { Cell, FunctionSpec, Value } from './model.js';

/** The namespace of the functions in Excel. */
export const NAMESPACE = 'RICEMATH.DATELOGIC';

type Library = Record<string, (...args: unknown[]) => unknown>;
const library = dl as unknown as Library;

// Excel date numbers: 1 is 1900-01-01. Excel counts a day 1900-02-29 that did not exist (number 60),
// so the numbers from 61 on are 25569 days from the Unix day, and the numbers before 60 are 25568.
const FIRST_AFTER_FALSE_DAY = 61;
const UNIX_OFFSET = 25569;
const BEFORE_FALSE_DAY_OFFSET = 25568;
const LAST_SERIAL = 2958465; // 9999-12-31
const SECONDS_PER_DAY = 86400;

/** A failure with the code of the cell and the argument that caused it. */
class Failure extends Error {
  constructor(
    readonly code: '#VALUE!' | '#NUM!',
    readonly argument: string,
    text: string,
  ) {
    super(text);
  }
}

function serialToDateTime(serial: unknown, argument: string): dl.DateTime {
  if (typeof serial !== 'number' || !Number.isFinite(serial)) {
    throw new Failure('#VALUE!', argument, 'must be an Excel date number');
  }
  const day = Math.floor(serial);
  if (day < 1 || day === FIRST_AFTER_FALSE_DAY - 1 || day > LAST_SERIAL) {
    throw new Failure('#NUM!', argument, 'is not an Excel date number of a real day from 1900-01-01 to 9999-12-31');
  }
  const unixDay = day - (day < FIRST_AFTER_FALSE_DAY ? BEFORE_FALSE_DAY_OFFSET : UNIX_OFFSET);
  const seconds = Math.round((serial - day) * SECONDS_PER_DAY);
  return dl.calendarCivilFromEpoch(unixDay * SECONDS_PER_DAY + seconds);
}

function dateTimeToSerial(value: dl.DateTime, argument: string): number {
  const seconds = dl.calendarEpochSeconds(value);
  const day = Math.floor(seconds / SECONDS_PER_DAY);
  const serialDay = day + (day < FIRST_AFTER_FALSE_DAY - UNIX_OFFSET ? BEFORE_FALSE_DAY_OFFSET : UNIX_OFFSET);
  if (serialDay < 1) throw new Failure('#NUM!', argument, 'is before 1900-01-01, and Excel has no such date');
  return serialDay + (seconds - day * SECONDS_PER_DAY) / SECONDS_PER_DAY;
}

/** Reads the settings text, for example `language=de;order=day-first;workday=09:00-17:00;holiday=2026-12-25|Christmas`. */
function parseSettings(text: string, argument: string): dl.SettingsOptions {
  const options: dl.SettingsOptions = {};
  const holidays: { date: string; name: string }[] = [];
  for (const part of text.split(';').map((p) => p.trim()).filter((p) => p !== '')) {
    const at = part.indexOf('=');
    const key = at < 0 ? part : part.slice(0, at).trim();
    const value = at < 0 ? '' : part.slice(at + 1).trim();
    if (key === 'language') options.language = value;
    else if (key === 'order' && (value === 'month-first' || value === 'day-first')) options.dateOrder = value;
    else if (key === 'workday' && /^[^-]+-[^-]+$/.test(value)) {
      const [start = '', end = ''] = value.split('-');
      options.workingDay = { start, end };
    } else if (key === 'holiday' && value.includes('|')) {
      const [date = '', name = ''] = value.split('|');
      holidays.push({ date: date.trim(), name: name.trim() });
    } else throw new Failure('#VALUE!', argument, `has a part that is not understood: "${part}"`);
  }
  if (holidays.length > 0) options.holidays = holidays;
  return options;
}

const isRange = (v: Value): v is readonly (readonly Cell[])[] => Array.isArray(v);

/** The cells of a range or of one value, row by row. */
function cells(v: Value): Cell[] {
  return isRange(v) ? v.flatMap((row) => [...row]) : [v];
}

/** A range of one cell is the cell. */
function unwrap(v: Value): Value {
  return isRange(v) && v.length === 1 && v[0]?.length === 1 ? v[0][0] : v;
}

function convertParam(p: ParamSpec, v: Cell): { value: unknown; free?: dl.Handle } {
  if (v instanceof ExcelError) throw new Failure(v.code, p.name, v.message);
  const left = v === null || v === undefined || v === '';
  switch (p.kind) {
    case 'datetime':
      return { value: left && p.optional ? undefined : serialToDateTime(v, p.name) };
    case 'settings': {
      if (!left && typeof v !== 'string') throw new Failure('#VALUE!', p.name, 'must be settings text');
      const handle = dl.createSettings(left ? {} : parseSettings(v as string, p.name));
      return { value: handle, free: handle };
    }
    default:
      return { value: left ? undefined : v };
  }
}

function outCells(out: OutSpec, value: unknown, argument: string): Cell[][] {
  switch (out.kind) {
    case 'datetime':
      return [[dateTimeToSerial(value as dl.DateTime, argument)]];
    case 'dates':
      return (value as dl.DateTime[]).map((d) => [dateTimeToSerial(d, argument)]);
    case 'numbers':
      return [(value as number[]).slice()];
    default:
      return [[value as Cell]];
  }
}

function resultOf(spec: FunctionSpec, raw: unknown): Value {
  const argument = spec.params[0]?.name ?? 'value';
  if (spec.outs.length === 1) {
    const [out] = spec.outs as [OutSpec];
    return unwrap(outCells(out, raw, argument));
  }
  const record = raw as Record<string, unknown>;
  return [spec.outs.flatMap((out) => outCells(out, record[out.name], argument).flat())];
}

function toError(spec: FunctionSpec, error: unknown): ExcelError {
  if (error instanceof Failure) return new ExcelError(error.code, `${spec.id}: argument ${error.argument} ${error.message}`);
  if (error instanceof dl.DatelogicError) {
    const wrongKind = ['invalid-type', 'invalid-arguments', 'invalid-date-text', 'invalid-date', 'freed-handle'].includes(error.kind);
    // The library does not name the argument of every rejection: then all inputs are named.
    const name = error.argument ?? `one of ${spec.params.map((p) => p.name).join(', ')}`;
    return new ExcelError(wrongKind ? '#VALUE!' : '#NUM!', `${spec.id}: argument ${name}: ${error.message}`);
  }
  throw error;
}

function callOne(spec: FunctionSpec, args: readonly Cell[]): Value {
  const handles: dl.Handle[] = [];
  try {
    const converted = spec.params.map((p, i) => {
      const made = convertParam(p, args[i]);
      if (made.free) handles.push(made.free);
      return made.value;
    });
    // The present time is left out: the package takes the clock of the system.
    while (converted.length > 0 && converted[converted.length - 1] === undefined && spec.params[converted.length - 1]?.optional) {
      converted.pop();
    }
    return resultOf(spec, library[spec.export]?.(...converted));
  } catch (error) {
    return toError(spec, error);
  } finally {
    for (const handle of handles) handle.free();
  }
}

/** Gives the list of one input: a range or a value. */
function listOf(p: ParamSpec, v: Value): Cell[] {
  return p.kind === 'numbers' ? cells(v) : [];
}

/**
 * Calls an Excel function by its id. A range in a scalar input gives a range of results (the shape
 * of all ranges must be the same). An error is a value of the type ExcelError, never an exception.
 */
export function invoke(id: string, args: readonly Value[]): Value {
  const spec = specs.find((s) => s.id === id);
  if (spec === undefined) return new ExcelError('#VALUE!', `${id} is not a function of ${NAMESPACE}`);
  const flat: Cell[] = spec.params.map((p, i) => {
    const arg = args[i];
    if (p.kind === 'numbers') return listOf(p, arg) as unknown as Cell;
    return unwrap(arg) as Cell;
  });
  const ranges = spec.params.map((p, i) => ({ p, i, v: flat[i] })).filter((r) => r.p.kind !== 'numbers' && isRange(r.v as Value));
  const first = ranges[0];
  if (first === undefined) return callOne(spec, flat);
  const rows = first.v as unknown as readonly (readonly Cell[])[];
  const single = spec.outs.length === 1 && (spec.outs[0] as OutSpec).kind !== 'numbers' && (spec.outs[0] as OutSpec).kind !== 'dates';
  if (!single) return new ExcelError('#VALUE!', `${spec.id}: argument ${first.p.name} must be one value, not a range`);
  for (const r of ranges) {
    const other = r.v as unknown as readonly (readonly Cell[])[];
    if (other.length !== rows.length || other.some((row, k) => row.length !== rows[k]?.length)) {
      return new ExcelError('#VALUE!', `${spec.id}: argument ${r.p.name} has a different shape from argument ${first.p.name}`);
    }
  }
  return rows.map((row, y) =>
    row.map((_, x) => {
      const one = flat.map((v, i) => (ranges.some((r) => r.i === i) ? ((v as unknown as Cell[][])[y]?.[x] as Cell) : v));
      const result = callOne(spec, one);
      return isRange(result) ? ((result[0]?.[0] ?? null) as Cell) : result;
    }),
  );
}

/** The ids of all Excel functions. */
export const functionIds: readonly string[] = specs.map((s) => s.id);

/** The table of the Excel functions. */
export const functionSpecs: readonly FunctionSpec[] = specs;
