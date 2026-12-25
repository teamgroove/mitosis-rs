// Browser replacement for Node's `assert`, which babel-plugin-jsx-dom-expressions
// pulls in via @babel/helper-module-imports. Only the functions that are used.
function assert(value, message) {
  if (!value) throw new Error(message || 'Assertion failed');
}
assert.ok = assert;
assert.fail = (message) => {
  throw new Error(message || 'Assertion failed');
};
assert.strictEqual = (a, b, message) => {
  if (a !== b) throw new Error(message || `Expected ${a} === ${b}`);
};
export default assert;
export { assert };
