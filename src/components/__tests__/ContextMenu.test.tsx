import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";

import type { MenuItem } from "../../types/menu";
import { ContextMenu } from "../ContextMenu";

function items(): MenuItem[] {
  return [
    { id: "a", label: "Alpha", onSelect: vi.fn() },
    { id: "b", label: "Beta", disabled: true, tooltip: "Not yet", onSelect: vi.fn() },
    { id: "c", label: "Gamma", separatorBefore: true, onSelect: vi.fn() },
  ];
}

function open(list: MenuItem[], opener: HTMLElement | null = null) {
  const onClose = vi.fn();
  render(
    <ContextMenu
      label="Actions"
      items={list}
      origin={{ x: 10, y: 20, opener }}
      onClose={onClose}
    />,
  );
  return { onClose, menu: screen.getByRole("menu", { name: "Actions" }) };
}

describe("ContextMenu", () => {
  afterEach(cleanup);

  it("is a menu of menuitems with the first one focused", () => {
    open(items());

    expect(screen.getAllByRole("menuitem").map((item) => item.textContent)).toEqual([
      "Alpha",
      "Beta",
      "Gamma",
    ]);
    expect(document.activeElement).toBe(screen.getByRole("menuitem", { name: "Alpha" }));
  });

  it("moves focus with the arrow keys, wrapping, and with Home and End", () => {
    const { menu } = open(items());

    fireEvent.keyDown(menu, { key: "ArrowDown" });
    expect(document.activeElement).toBe(screen.getByRole("menuitem", { name: "Beta" }));
    fireEvent.keyDown(menu, { key: "End" });
    expect(document.activeElement).toBe(screen.getByRole("menuitem", { name: "Gamma" }));
    fireEvent.keyDown(menu, { key: "ArrowDown" });
    expect(document.activeElement).toBe(screen.getByRole("menuitem", { name: "Alpha" }));
    fireEvent.keyDown(menu, { key: "ArrowUp" });
    expect(document.activeElement).toBe(screen.getByRole("menuitem", { name: "Gamma" }));
    fireEvent.keyDown(menu, { key: "Home" });
    expect(document.activeElement).toBe(screen.getByRole("menuitem", { name: "Alpha" }));
  });

  it("runs the chosen item and closes", () => {
    const list = items();
    const { onClose } = open(list);

    fireEvent.click(screen.getByRole("menuitem", { name: "Gamma" }));

    expect(list[2].onSelect).toHaveBeenCalledTimes(1);
    expect(onClose).toHaveBeenCalledTimes(1);
  });

  it("shows a disabled item with its tooltip and does not run it", () => {
    const list = items();
    const { onClose } = open(list);
    const beta = screen.getByRole("menuitem", { name: "Beta" });

    fireEvent.click(beta);

    expect(beta.getAttribute("aria-disabled")).toBe("true");
    expect(beta.getAttribute("title")).toBe("Not yet");
    expect(list[1].onSelect).not.toHaveBeenCalled();
    expect(onClose).not.toHaveBeenCalled();
  });

  it("closes on Escape and on Tab", () => {
    const { menu, onClose } = open(items());

    fireEvent.keyDown(menu, { key: "Escape" });
    fireEvent.keyDown(menu, { key: "Tab" });

    expect(onClose).toHaveBeenCalledTimes(2);
  });

  it("closes when the pointer goes down outside it", () => {
    const { onClose } = open(items());

    fireEvent.pointerDown(document.body);

    expect(onClose).toHaveBeenCalledTimes(1);
  });

  it("returns focus to the opener when it goes away", () => {
    const opener = document.createElement("button");
    document.body.append(opener);
    const { unmount } = render(
      <ContextMenu
        label="Actions"
        items={items()}
        origin={{ x: 0, y: 0, opener }}
        onClose={vi.fn()}
      />,
    );

    unmount();

    expect(document.activeElement).toBe(opener);
    opener.remove();
  });

  it("is placed where it was opened", () => {
    const { menu } = open(items());

    expect(menu.style.left).toBe("10px");
    expect(menu.style.top).toBe("20px");
  });

  it("keeps Escape from reaching the window, so the selection stays", () => {
    const { menu } = open(items());
    const onWindow = vi.fn();
    window.addEventListener("keydown", onWindow);

    fireEvent.keyDown(menu, { key: "Escape" });

    window.removeEventListener("keydown", onWindow);
    expect(onWindow).not.toHaveBeenCalled();
  });

  it("closes when the page scrolls or the window resizes", () => {
    const { onClose } = open(items());

    fireEvent.scroll(document.body);
    fireEvent(window, new Event("resize"));

    expect(onClose).toHaveBeenCalledTimes(2);
  });

  it("suppresses the native context menu on itself", () => {
    const { menu } = open(items());

    expect(fireEvent.contextMenu(menu)).toBe(false);
  });

  it("stays open after an item that keeps it open", () => {
    const keep = { id: "k", label: "Keep", keepOpen: true, onSelect: vi.fn() };
    const { onClose } = open([keep]);

    fireEvent.click(screen.getByRole("menuitem", { name: "Keep" }));

    expect(keep.onSelect).toHaveBeenCalledTimes(1);
    expect(onClose).not.toHaveBeenCalled();
  });

  it("shows its children instead of items, and lets Tab move inside them", () => {
    const onClose = vi.fn();
    render(
      <ContextMenu label="Ask" origin={{ x: 0, y: 0, opener: null }} onClose={onClose}>
        <input aria-label="Field" />
      </ContextMenu>,
    );
    const menu = screen.getByRole("menu", { name: "Ask" });

    fireEvent.keyDown(menu, { key: "Tab" });

    expect(screen.getByRole("textbox", { name: "Field" })).toBeTruthy();
    expect(screen.queryAllByRole("menuitem")).toHaveLength(0);
    expect(onClose).not.toHaveBeenCalled();
  });

  it("leaves Home, End and the vertical arrows to a field inside its children", () => {
    render(
      <ContextMenu label="Ask" origin={{ x: 0, y: 0, opener: null }} onClose={vi.fn()}>
        <input aria-label="Field" />
      </ContextMenu>,
    );
    const field = screen.getByRole("textbox", { name: "Field" });

    for (const key of ["Home", "End", "ArrowUp", "ArrowDown"]) {
      expect(fireEvent.keyDown(field, { key })).toBe(true);
    }
  });

  it("stays open when its own list scrolls, but closes when something else does", () => {
    const { menu, onClose } = open(items());

    fireEvent.scroll(menu);
    expect(onClose).not.toHaveBeenCalled();
    fireEvent.scroll(document.body);
    expect(onClose).toHaveBeenCalledTimes(1);
  });

  it("scrolls the item it moves focus to into view", () => {
    const { menu } = open(items());
    const beta = screen.getByRole("menuitem", { name: "Beta" });
    beta.scrollIntoView = vi.fn();

    fireEvent.keyDown(menu, { key: "ArrowDown" });

    expect(beta.scrollIntoView).toHaveBeenCalledWith({ block: "nearest" });
  });
});
