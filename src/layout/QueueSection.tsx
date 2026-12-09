import type { ReactNode } from "react";

interface QueueSectionProps {
  heading: string;
  /** A control at the end of the heading line, such as Clear. */
  action?: ReactNode | false;
  children: ReactNode;
}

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
