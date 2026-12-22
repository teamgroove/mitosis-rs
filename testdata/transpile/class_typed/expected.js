class Counter {
  constructor(start) {
    this.count = 0;
    if (start) this.count = start;
  }
  inc(by = 1) {
    this.count += by;
    return this.count;
  }
}
export { Counter }