import { readFileSync } from "fs";
import type { Foo } from "./foo";
export type Bar = string | number;
export const used: Bar = 1;
export function helper(a: number) { return a + used; }
export { readFileSync };
