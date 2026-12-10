import { MENU_ITEM_SELECTOR } from "../../constants/menu";

/** Moves focus between the items of a menu with the keyboard. */
export class MenuFocus {
  static first(menu: HTMLElement): void {
    MenuFocus.items(menu)[0]?.focus();
  }

  /** Returns true when `key` moved focus. */
  static handle(menu: HTMLElement, key: string): boolean {
    const items = MenuFocus.items(menu);
    const current = items.indexOf(document.activeElement as HTMLElement);
    const target = MenuFocus.targetIndex(key, current, items.length);
    if (target === null) {
      return false;
    }
    items[target]?.focus();
    items[target]?.scrollIntoView?.({ block: "nearest" });
    return true;
  }

  private static items(menu: HTMLElement): HTMLElement[] {
    return Array.from(menu.querySelectorAll<HTMLElement>(MENU_ITEM_SELECTOR));
  }

  private static targetIndex(key: string, current: number, count: number): number | null {
    switch (key) {
      case "ArrowDown":
        return (current + 1) % count;
      case "ArrowUp":
        return (current - 1 + count) % count;
      case "Home":
        return 0;
      case "End":
        return count - 1;
      default:
        return null;
    }
  }
}
