import { act, cleanup, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { TOAST_DURATION_MS } from "../../constants/library";
import { useUiStore } from "../../state/useUiStore";
import { Toast } from "../Toast";

describe("Toast", () => {
  beforeEach(() => {
    vi.useFakeTimers();
    useUiStore.setState({ toast: null });
  });
  afterEach(() => {
    cleanup();
    vi.useRealTimers();
  });

  it("dismisses itself after the duration", () => {
    render(<Toast />);
    act(() => useUiStore.getState().showToast("No new files"));
    expect(screen.getByRole("status").textContent).toBe("No new files");

    act(() => vi.advanceTimersByTime(TOAST_DURATION_MS));
    expect(screen.queryByRole("status")).toBeNull();
  });

  it("restarts the timer when the same message is shown again", () => {
    render(<Toast />);
    act(() => useUiStore.getState().showToast("No new files"));
    act(() => vi.advanceTimersByTime(TOAST_DURATION_MS - 1000));
    act(() => useUiStore.getState().showToast("No new files"));

    act(() => vi.advanceTimersByTime(TOAST_DURATION_MS - 1000));
    expect(screen.getByRole("status")).toBeTruthy();
    act(() => vi.advanceTimersByTime(1000));
    expect(screen.queryByRole("status")).toBeNull();
  });
});
