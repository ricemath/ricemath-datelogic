/** The kind of an input of an Excel function. */
export type ParamKind = 'number' | 'text' | 'datetime' | 'numbers' | 'settings';
/** The kind of a result of an Excel function. */
export type OutKind = 'number' | 'text' | 'datetime' | 'numbers' | 'dates';

export interface ParamSpec {
  readonly name: string;
  readonly kind: ParamKind;
  readonly optional: boolean;
  /** The place of the input in the call of the package (Excel puts inputs that can be left out last). */
  readonly at: number;
}

export interface OutSpec {
  readonly name: string;
  readonly kind: OutKind;
}

/** One Excel function: its id, the export of wasm/js that it calls, and its inputs and results. */
export interface FunctionSpec {
  readonly id: string;
  readonly export: string;
  readonly c: string;
  readonly params: readonly ParamSpec[];
  readonly outs: readonly OutSpec[];
}

/** The error of a cell: `#VALUE!` for a wrong kind of input, `#NUM!` when the library rejects it. */
export class ExcelError {
  constructor(
    readonly code: '#VALUE!' | '#NUM!',
    readonly message: string,
  ) {}
}

/** A value of one cell. */
export type Cell = number | string | boolean | null | undefined | ExcelError;
/** A value that goes in or out of a function: one cell or a range (rows of cells). */
export type Value = Cell | readonly (readonly Cell[])[];
