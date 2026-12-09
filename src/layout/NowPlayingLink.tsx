import { BidiText } from "../components/BidiText";
import type { NowPlayingLinkProps } from "../types/layout";

/** Now-playing text that opens a view; looks like the plain line it replaces (R70). */
export function NowPlayingLink({ text, className, onOpen }: NowPlayingLinkProps) {
  return (
    <button type="button" className="np__link" onClick={onOpen}>
      <BidiText className={className} text={text} tooltip={text} />
    </button>
  );
}
