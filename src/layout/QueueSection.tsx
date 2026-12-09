import type { QueueSectionProps } from "../types/queue";

/** A titled block of the queue drawer. */
export function QueueSection({ heading, action, children }: QueueSectionProps) {
  return (
    <section className="queue-section">
      <div className="queue-section__head">
        <h3>{heading}</h3>
        {action}
      </div>
      {children}
    </section>
  );
}
