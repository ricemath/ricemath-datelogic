// The entry of the add-in: it gives each function to Excel (Office.js custom functions).
import { ExcelError, functionIds, invoke } from './functions.js';
import type { Value } from './functions.js';

interface OfficeCustomFunctions {
  associate(id: string, implementation: (...args: Value[]) => unknown): void;
  Error: new (code: string, message?: string) => unknown;
  ErrorCode: { invalidValue: string; invalidNumber: string };
}

/** Gives each function to Excel. `host` is the object `CustomFunctions` of Office.js. */
export function registerAll(host: OfficeCustomFunctions): void {
  const wrap = (v: Value): unknown =>
    v instanceof ExcelError
      ? new host.Error(v.code === '#NUM!' ? host.ErrorCode.invalidNumber : host.ErrorCode.invalidValue, v.message)
      : Array.isArray(v)
        ? v.map((row: readonly Value[]) => row.map(wrap))
        : v;
  for (const id of functionIds) host.associate(id, (...args) => wrap(invoke(id, args)));
}

declare const CustomFunctions: OfficeCustomFunctions | undefined;
if (typeof CustomFunctions !== 'undefined') registerAll(CustomFunctions);
