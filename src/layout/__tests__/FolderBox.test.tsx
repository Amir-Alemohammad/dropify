import { act, cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../../services/LibraryService", () => ({ LibraryService: { rescan: vi.fn() } }));

import { LibraryService } from "../../services/LibraryService";
import { useLibraryStore } from "../../state/useLibraryStore";
import { useUiStore } from "../../state/useUiStore";
import type { ScanReport } from "../../types/generated/ScanReport";
import { FolderBox } from "../FolderBox";

const report = (added: number): ScanReport => ({
  added,
  updated: 0,
  missing: 0,
  restored: 0,
  total: 5,
  finished_at: 1,
});

describe("FolderBox", () => {
  beforeEach(() => {
    vi.resetAllMocks();
    useUiStore.setState({ toast: null });
    useLibraryStore.setState({
      order: [1, 2, 3],
      scanning: false,
      folder: {
        path: "/music",
        exists: true,
        watching: false,
        watch_error: null,
        counts_by_format: [
          ["Mp3", 2],
          ["Flac", 1],
        ],
        last_scan_at: null,
      },
    });
  });
  afterEach(cleanup);

  it("shows path, track count and per-format counts", () => {
    render(<FolderBox />);

    expect(screen.getByText("/music")).toBeTruthy();
    expect(screen.getByText("3 tracks")).toBeTruthy();
    expect(screen.getByText("MP3 2")).toBeTruthy();
    expect(screen.getByText("FLAC 1")).toBeTruthy();
  });

  it.each([
    [0, "No new files"],
    [4, "4 new files"],
  ])("toasts after a rescan that added %i files", async (added, message) => {
    vi.mocked(LibraryService.rescan).mockResolvedValue(report(added));
    render(<FolderBox />);

    await act(async () => fireEvent.click(screen.getByRole("button", { name: "Rescan" })));

    await waitFor(() => expect(useUiStore.getState().toast?.text).toBe(message));
  });
});
