import type { MouseEvent } from "react";

import type { MenuOrigin } from "../../types/menu";

/** Where a track menu opens, and what gets focus back when it closes. */
export class MenuOrigins {
  /** Right-click: at the pointer. */
  static atPointer(event: MouseEvent<HTMLElement>): MenuOrigin {
    return { x: event.clientX, y: event.clientY, opener: event.currentTarget };
  }

  /** The ⋯ button (or the context-menu key through it): under the button. */
  static belowButton(button: HTMLElement): MenuOrigin {
    const box = button.getBoundingClientRect();
    return { x: box.left, y: box.bottom, opener: button };
  }
}
