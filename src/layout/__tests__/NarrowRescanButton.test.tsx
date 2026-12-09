import { act, cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../../services/LibraryService", () => ({ LibraryService: { rescan: vi.fn() } }));

import { NARROW_WINDOW_QUERY } from "../../constants/layout";
import { LibraryService } from "../../services/LibraryService";
import { useLibraryStore } from "../../state/useLibraryStore";
import { useUiStore } from "../../state/useUiStore";
import type { ScanReport } from "../../types/generated/ScanReport";
import { ViewHeader } from "../ViewHeader";

const report = (added: number): ScanReport => ({
  added,
  updated: 0,
  missing: 0,
  restored: 0,
  total: 5,
  finished_at: 1,
});

/** Pretends the window is (or is not) 760 px wide or narrower. */
function setNarrow(narrow: boolean) {
  vi.stubGlobal("matchMedia", (query: string) => ({
    matches: narrow && query === NARROW_WINDOW_QUERY,
    addEventListener: () => {},
    removeEventListener: () => {},
  }));
}

const renderHeader = () => render(<ViewHeader route="all" subtitle="3 tracks" />);

describe("NarrowRescanButton in the view header", () => {
  beforeEach(() => {
    vi.resetAllMocks();
    useUiStore.setState({ toast: null, query: "" });
    useLibraryStore.setState({
      scanning: false,
      folder: { path: "/music", exists: true } as never,
    });
  });
  afterEach(() => {
    cleanup();
    vi.unstubAllGlobals();
  });

  it("is absent in a wide window, where the sidebar folder box has Rescan", () => {
    setNarrow(false);
    renderHeader();

    expect(screen.queryByRole("button", { name: "Rescan" })).toBeNull();
  });

  it("is absent when there is no folder to rescan", () => {
    setNarrow(true);
    useLibraryStore.setState({ folder: null });
    renderHeader();

    expect(screen.queryByRole("button", { name: "Rescan" })).toBeNull();
  });

  it.each([
    [0, "No new files"],
    [4, "4 new files"],
  ])("rescans with the same toast as the folder box (%i added)", async (added, message) => {
    setNarrow(true);
    vi.mocked(LibraryService.rescan).mockResolvedValue(report(added));
    renderHeader();

    await act(async () => fireEvent.click(screen.getByRole("button", { name: "Rescan" })));

    await waitFor(() => expect(useUiStore.getState().toast?.text).toBe(message));
  });

  it("is disabled while a scan runs", () => {
    setNarrow(true);
    useLibraryStore.setState({ scanning: true });
    renderHeader();

    expect((screen.getByRole("button", { name: "Rescan" }) as HTMLButtonElement).disabled).toBe(
      true,
    );
  });
});
