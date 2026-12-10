import { act, cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../../services/LibraryService", () => ({
  LibraryService: { rescan: vi.fn(), chooseFolder: vi.fn() },
}));

import { LibraryService } from "../../services/LibraryService";
import { useLibraryStore } from "../../state/useLibraryStore";
import { useUiStore } from "../../state/useUiStore";
import type { FolderStatus } from "../../types/generated/FolderStatus";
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

const watchedFolder = (): FolderStatus => ({
  path: "/music",
  exists: true,
  watching: false,
  watch_error: null,
  counts_by_format: [],
  last_scan_at: null,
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

  it("shows the pulse and the watching text while the folder is watched", () => {
    useLibraryStore.setState({ folder: { ...watchedFolder(), watching: true } });
    render(<FolderBox />);

    expect(screen.getByText("Watching folder")).toBeTruthy();
    expect(screen.queryByRole("button", { name: "Retry" })).toBeNull();
    expect(document.querySelector(".watch-pulse")?.getAttribute("aria-hidden")).toBe("true");
  });

  it("shows the reason and a Retry button when the folder is not watched", () => {
    useLibraryStore.setState({
      folder: { ...watchedFolder(), watching: false, watch_error: "Too many watched folders" },
    });
    render(<FolderBox />);

    expect(screen.getByText("Not watching")).toBeTruthy();
    expect(screen.getByText("Too many watched folders")).toBeTruthy();
    expect(screen.getByRole("button", { name: "Retry" })).toBeTruthy();
  });

  it("retries by choosing the current folder again and disables Retry meanwhile", async () => {
    let finish: (status: FolderStatus) => void = () => {};
    vi.mocked(LibraryService.chooseFolder).mockReturnValue(
      new Promise<FolderStatus>((resolve) => (finish = resolve)),
    );
    render(<FolderBox />);

    fireEvent.click(screen.getByRole("button", { name: "Retry" }));

    expect(LibraryService.chooseFolder).toHaveBeenCalledWith("/music");
    await waitFor(() =>
      expect(
        (screen.getByRole("button", { name: "Retrying…" }) as HTMLButtonElement).disabled,
      ).toBe(true),
    );
    await act(async () => finish({ ...watchedFolder(), watching: true }));
    await waitFor(() => expect(screen.getByText("Watching folder")).toBeTruthy());
  });
});
