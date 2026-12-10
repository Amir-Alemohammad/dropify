import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";

import { ConfirmInline } from "../ConfirmInline";

function open() {
  const onConfirm = vi.fn();
  const onCancel = vi.fn();
  render(
    <ConfirmInline
      message="Already in Road. Add again?"
      confirmLabel="Yes"
      cancelLabel="No"
      onConfirm={onConfirm}
      onCancel={onCancel}
    />,
  );
  return { onConfirm, onCancel };
}

describe("ConfirmInline", () => {
  afterEach(cleanup);

  it("shows the question, labelled, with the safe answer focused", () => {
    open();

    expect(screen.getByRole("alertdialog", { name: "Already in Road. Add again?" })).toBeTruthy();
    expect(document.activeElement).toBe(screen.getByRole("button", { name: "No" }));
  });

  it("confirms with Yes and cancels with No", () => {
    const { onConfirm, onCancel } = open();

    fireEvent.click(screen.getByRole("button", { name: "Yes" }));
    expect(onConfirm).toHaveBeenCalledTimes(1);
    fireEvent.click(screen.getByRole("button", { name: "No" }));
    expect(onCancel).toHaveBeenCalledTimes(1);
  });

  it("cancels on Escape and moves between the answers with the arrow keys", () => {
    const { onCancel } = open();
    const group = screen.getByRole("alertdialog");

    fireEvent.keyDown(group, { key: "ArrowLeft" });
    expect(document.activeElement).toBe(screen.getByRole("button", { name: "Yes" }));
    fireEvent.keyDown(group, { key: "ArrowRight" });
    expect(document.activeElement).toBe(screen.getByRole("button", { name: "No" }));
    fireEvent.keyDown(group, { key: "Escape" });
    expect(onCancel).toHaveBeenCalledTimes(1);
  });
});
