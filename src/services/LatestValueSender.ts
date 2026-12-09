/**
 * Sends values one at a time: while one send is in flight, newer values replace each other
 * and only the latest goes out once it settles, so the receiver ends on the final value, in order.
 */
export class LatestValueSender<T> {
  private waiting: { value: T } | null = null;
  private flight: Promise<void> | null = null;

  constructor(private readonly send: (value: T) => Promise<void>) {}

  /** Resolves when nothing is left to send. */
  submit(value: T): Promise<void> {
    this.waiting = { value };
    this.flight ??= this.drain();
    return this.flight;
  }

  private async drain(): Promise<void> {
    try {
      while (this.waiting !== null) {
        const { value } = this.waiting;
        this.waiting = null;
        await this.send(value);
      }
    } finally {
      this.flight = null;
    }
  }
}
