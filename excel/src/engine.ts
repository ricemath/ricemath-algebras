import { AlgebrasError, STATUS } from "../../wasm/js/algebras.js";
import type { Algebras } from "../../wasm/js/algebras.js";

export type ExcelErrorCode = "#NUM!" | "#N/A" | "#VALUE!";
let current: Algebras | undefined;
let errorFactory = (code: ExcelErrorCode, message: string): Error =>
  new Error(`${code}: ${message}`);

export function setEngine(value: Algebras): void {
  current = value;
}

export function engine(): Algebras {
  if (!current) throw new Error("Algebras engine not initialized");
  return current;
}

export function setErrorFactory(factory: (code: ExcelErrorCode, message: string) => Error): void {
  errorFactory = factory;
}

export function call<T>(fn: () => T): T {
  try {
    return fn();
  } catch (error: unknown) {
    if (!(error instanceof AlgebrasError)) throw error;
    const code =
      error.code === "invalid_input" ||
      error.code === "no_value" ||
      error.status === STATUS.INVALID_INPUT ||
      error.status === STATUS.NO_VALUE
        ? "#NUM!"
        : "#VALUE!";
    throw errorFactory(code, `${error.input ? `${error.input}: ` : ""}${error.reason}`);
  }
}
