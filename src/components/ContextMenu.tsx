import { useEffect, useLayoutEffect, useRef, useState } from "react";
import { createPortal } from "react-dom";

import { MenuPlacement } from "../services/library/MenuPlacement";
import { MenuFocus } from "../services/library/MenuFocus";
import type { ContextMenuProps, MenuPosition } from "../types/menu";

/** A popup menu at a point: arrow keys move, Esc closes, focus goes back to the opener. */
export function ContextMenu({ label, items = [], children, origin, onClose }: ContextMenuProps) {
  const menuRef = useRef<HTMLDivElement>(null);
  const [position, setPosition] = useState<MenuPosition>({ left: origin.x, top: origin.y });
  const { opener } = origin;

  useLayoutEffect(() => {
    const box = menuRef.current?.getBoundingClientRect();
    if (box) {
      const viewport = { width: window.innerWidth, height: window.innerHeight };
      setPosition(MenuPlacement.clamp(origin.x, origin.y, box, viewport));
    }
  }, [origin.x, origin.y]);

  useEffect(() => {
    if (menuRef.current) {
      MenuFocus.first(menuRef.current);
    }
    return () => opener?.focus();
  }, [opener]);

  useEffect(() => {
    const closeOutside = (event: PointerEvent) => {
      if (!menuRef.current?.contains(event.target as Node)) {
        onClose();
      }
    };
    // Scrolling inside the menu (a long list) must not close it.
    const closeOnOuterScroll = (event: Event) => {
      if (!menuRef.current?.contains(event.target as Node)) {
        onClose();
      }
    };
    // The menu is fixed to the window, so it would drift from its row when anything scrolls or resizes.
    document.addEventListener("pointerdown", closeOutside);
    document.addEventListener("scroll", closeOnOuterScroll, true);
    window.addEventListener("resize", onClose);
    return () => {
      document.removeEventListener("pointerdown", closeOutside);
      document.removeEventListener("scroll", closeOnOuterScroll, true);
      window.removeEventListener("resize", onClose);
    };
  }, [onClose]);

  function onKeyDown(event: React.KeyboardEvent<HTMLDivElement>) {
    const tabsInside = event.key === "Tab" && children !== undefined;
    if (event.key === "Escape" || (event.key === "Tab" && !tabsInside)) {
      event.preventDefault();
      // Esc closes the menu only; it must not also clear the selection (window shortcut).
      event.stopPropagation();
      onClose();
    } else if (
      children === undefined &&
      menuRef.current &&
      MenuFocus.handle(menuRef.current, event.key)
    ) {
      event.preventDefault();
    }
  }

  return createPortal(
    <div
      ref={menuRef}
      className="context-menu"
      role="menu"
      aria-label={label}
      style={position}
      onKeyDown={onKeyDown}
      onContextMenu={(event) => event.preventDefault()}
    >
      {children}
      {items.map((item) => (
        <button
          key={item.id}
          type="button"
          role="menuitem"
          tabIndex={-1}
          className={item.separatorBefore ? "menu-item has-separator" : "menu-item"}
          aria-disabled={item.disabled || undefined}
          dir="auto"
          title={item.tooltip}
          onClick={() => {
            if (!item.disabled) {
              item.onSelect();
              if (!item.keepOpen) {
                onClose();
              }
            }
          }}
        >
          {item.label}
        </button>
      ))}
    </div>,
    document.body,
  );
}
