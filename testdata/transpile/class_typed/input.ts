export class Counter {
  private count: number = 0;
  constructor(start?: number) { if (start) this.count = start; }
  inc(by: number = 1): number {
    this.count += by;
    return this.count;
  }
}
