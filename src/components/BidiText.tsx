import type { BidiTextProps } from "../types/ui";

/** Text that picks its own direction (Persian or English) and truncates with an ellipsis. */
export function BidiText({ text, as: Tag = "span", className, tooltip }: BidiTextProps) {
  return (
    <Tag dir="auto" title={tooltip} className={className ? `bidi-text ${className}` : "bidi-text"}>
      {text}
    </Tag>
  );
}
