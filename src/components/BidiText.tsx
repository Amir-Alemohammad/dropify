import type { BidiTextProps } from "../types/ui";

/** Text that picks its own direction (Persian or English) and truncates with an ellipsis. */
export function BidiText({ text, as: Tag = "span", className }: BidiTextProps) {
  return (
    <Tag dir="auto" className={className ? `bidi-text ${className}` : "bidi-text"}>
      {text}
    </Tag>
  );
}
