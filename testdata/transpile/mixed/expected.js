import { readFileSync } from "fs";
const used = 1;
function helper(a) {
  return a + used;
}
export { helper, readFileSync, used }