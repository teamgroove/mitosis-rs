/** @module Interface mitosis:compiler/compile **/
/**
 * @throws {Error & { payload: string }} The error of the result, as the `payload` of the thrown error.
 */
export function compile(source: string, path: string, target: string): string;
/**
 * @throws {Error & { payload: string }} The error of the result, as the `payload` of the thrown error.
 */
export function emitIr(source: string): string;
export function targets(): Array<string>;
