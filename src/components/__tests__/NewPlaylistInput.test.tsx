import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../../services/TauriBridge", () => ({
  TauriBridge: { invoke: vi.fn(), listen: vi.fn() },
}));

import { PLAYLIST_LABELS } from "../../constants/labels";
import { TauriBridge } from "../../services/TauriBridge";
import { NewPlaylistInput } from "../NewPlaylistInput";

const bridge = vi.mocked(TauriBridge);

function open() {
  const onCreated = vi.fn();
  const onCancel = vi.fn();
  render(<NewPlaylistInput onCreated={onCreated} onCancel={onCancel} />);
  const field = screen.getByRole("textbox", { name: PLAYLIST_LABELS.nameLabel });
  const create = screen.getByRole("button", { name: PLAYLIST_LABELS.create });
  return { onCreated, onCancel, field, create };
}

describe("NewPlaylistInput", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    bridge.invoke.mockResolvedValue({ id: 3, name: "Road", track_ids: [], position: 0 });
  });
  afterEach(cleanup);

  it("is focused, auto-direction, and disables Create while empty or blank", () => {
    const { field, create } = open();

    expect(document.activeElement).toBe(field);
    expect(field.getAttribute("dir")).toBe("auto");
    expect(create.hasAttribute("disabled")).toBe(true);
    fireEvent.change(field, { target: { value: "   " } });
    expect(create.hasAttribute("disabled")).toBe(true);
  });

  it("accepts 80 characters and disables Create at 81", () => {
    const { field, create } = open();

    fireEvent.change(field, { target: { value: "a".repeat(80) } });
    expect(create.hasAttribute("disabled")).toBe(false);
    fireEvent.change(field, { target: { value: "a".repeat(81) } });
    expect(create.hasAttribute("disabled")).toBe(true);
  });

  it("counts characters, not bytes, so 80 Persian letters are allowed", () => {
    const { field, create } = open();

    fireEvent.change(field, { target: { value: "ر".repeat(80) } });

    expect(create.hasAttribute("disabled")).toBe(false);
  });

  it("calls create_playlist with the trimmed name on Enter, then reports the playlist", async () => {
    const { field, onCreated } = open();

    fireEvent.change(field, { target: { value: "  Road  " } });
    fireEvent.keyDown(field, { key: "Enter" });

    await waitFor(() => expect(onCreated).toHaveBeenCalledWith(expect.objectContaining({ id: 3 })));
    expect(bridge.invoke).toHaveBeenCalledWith("create_playlist", { name: "Road" });
  });

  it("creates through the Create button", async () => {
    const { field, create, onCreated } = open();

    fireEvent.change(field, { target: { value: "Road" } });
    fireEvent.click(create);

    await waitFor(() => expect(onCreated).toHaveBeenCalled());
  });

  it("does nothing on Enter while the name is invalid", () => {
    const { field } = open();

    fireEvent.keyDown(field, { key: "Enter" });

    expect(bridge.invoke).not.toHaveBeenCalled();
  });

  it("cancels on Escape without creating, and keeps the key from the page", () => {
    const { field, onCancel } = open();
    const reachedPage = vi.fn();
    document.addEventListener("keydown", reachedPage);

    fireEvent.keyDown(field, { key: "Escape" });
    document.removeEventListener("keydown", reachedPage);

    expect(onCancel).toHaveBeenCalled();
    expect(bridge.invoke).not.toHaveBeenCalled();
    expect(reachedPage).not.toHaveBeenCalled();
  });

  it("has a Cancel button for the mouse", () => {
    const { onCancel } = open();

    fireEvent.click(screen.getByRole("button", { name: PLAYLIST_LABELS.cancel }));

    expect(onCancel).toHaveBeenCalled();
  });

  it("shows the core's refusal inline and stays open", async () => {
    bridge.invoke.mockRejectedValue({
      code: "invalid_name",
      message: "Name must be 1-80 characters",
    });
    const { field, onCreated } = open();

    fireEvent.change(field, { target: { value: "Road" } });
    fireEvent.keyDown(field, { key: "Enter" });

    const alert = await screen.findByRole("alert");
    expect(alert.textContent).toBe("Name must be 1-80 characters");
    expect(onCreated).not.toHaveBeenCalled();
  });
});
