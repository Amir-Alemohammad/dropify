import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";

import { ModalDialog } from "../ModalDialog";

describe("ModalDialog", () => {
  afterEach(cleanup);

  function open(onEscape = vi.fn()) {
    const onOutside = vi.fn();
    render(
      <div onKeyDown={onOutside}>
        <ModalDialog labelledBy="h" onEscape={onEscape}>
          <h2 id="h">Title</h2>
          <button type="button">Inside</button>
        </ModalDialog>
      </div>,
    );
    return { onEscape, onOutside };
  }

  it("is a labelled modal dialog that the shortcuts can recognise", () => {
    open();

    const dialog = screen.getByRole("dialog", { name: "Title" });
    expect(dialog.getAttribute("aria-modal")).toBe("true");
    expect(dialog.classList.contains("dialog")).toBe(true);
  });

  it("renders into a portal on document.body, so no page stacking context can cover it", () => {
    const { container } = render(
      <div className="list-wrap">
        <ModalDialog labelledBy="p" onEscape={vi.fn()}>
          <h2 id="p">Portal</h2>
        </ModalDialog>
      </div>,
    );

    const backdrop = screen.getByRole("dialog", { name: "Portal" }).parentElement;
    expect(backdrop?.classList.contains("dialog-backdrop")).toBe(true);
    expect(backdrop?.parentElement).toBe(document.body);
    expect(container.querySelector(".dialog-backdrop")).toBeNull();
  });

  it("moves focus inside", () => {
    open();

    expect(document.activeElement).toBe(screen.getByRole("button", { name: "Inside" }));
  });

  it("handles Escape itself and does not let it reach the queue drawer", () => {
    const { onEscape, onOutside } = open();

    fireEvent.keyDown(screen.getByRole("dialog"), { key: "Escape" });

    expect(onEscape).toHaveBeenCalledTimes(1);
    expect(onOutside).not.toHaveBeenCalled();
  });

  it("does not let Escape reach a native document listener, which is how the queue drawer hears it", () => {
    const drawer = vi.fn();
    document.addEventListener("keydown", drawer);
    const { onEscape } = open();

    fireEvent.keyDown(screen.getByRole("dialog"), { key: "Escape" });
    document.removeEventListener("keydown", drawer);

    expect(onEscape).toHaveBeenCalledTimes(1);
    expect(drawer).not.toHaveBeenCalled();
  });
});
