import { act, cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../../services/LibraryService", () => ({
  LibraryService: { chooseFolder: vi.fn() },
}));

import { LibraryService } from "../../services/LibraryService";
import type { FolderStatus } from "../../types/generated/FolderStatus";
import type { FolderPicker } from "../../types/library";
import { useLibraryStore } from "../../state/useLibraryStore";
import { ChooseFolderView } from "../ChooseFolderView";

const missing: FolderStatus = {
  path: "/home/user/Downloads/موسیقی",
  exists: false,
  watching: false,
  watch_error: null,
  counts_by_format: [],
  last_scan_at: null,
};

function pickerReturning(path: string | null): FolderPicker {
  return { pick: vi.fn().mockResolvedValue(path) };
}

describe("ChooseFolderView", () => {
  beforeEach(() => {
    vi.resetAllMocks();
    useLibraryStore.setState({ folder: missing, progress: null });
  });
  afterEach(cleanup);

  it("shows the missing path", () => {
    render(<ChooseFolderView picker={pickerReturning(null)} />);

    expect(screen.getByText(missing.path)).toBeTruthy();
    expect(screen.getByRole("button", { name: "Choose folder" })).toBeTruthy();
  });

  it("calls chooseFolder with the picked path", async () => {
    vi.mocked(LibraryService.chooseFolder).mockResolvedValue({
      ...missing,
      path: "/music",
      exists: true,
    });
    render(<ChooseFolderView picker={pickerReturning("/music")} />);

    fireEvent.click(screen.getByRole("button", { name: "Choose folder" }));

    await waitFor(() => expect(LibraryService.chooseFolder).toHaveBeenCalledWith("/music"));
  });

  it("stays disabled and shows the scan progress until the chosen folder is scanned", async () => {
    let finishScan: (status: FolderStatus) => void = () => undefined;
    vi.mocked(LibraryService.chooseFolder).mockReturnValue(
      new Promise((resolve) => (finishScan = resolve)),
    );
    render(<ChooseFolderView picker={pickerReturning("/music")} />);

    fireEvent.click(screen.getByRole("button", { name: "Choose folder" }));
    const busy = await screen.findByRole("button", { name: "Scanning…" });
    expect((busy as HTMLButtonElement).disabled).toBe(true);
    act(() => useLibraryStore.setState({ progress: { seen: 10, read: 4 } }));
    expect(screen.getByRole("status").textContent).toBe("4 of 10 files");
    fireEvent.click(busy);
    expect(LibraryService.chooseFolder).toHaveBeenCalledTimes(1);

    act(() => finishScan({ ...missing, path: "/music", exists: true }));
    const idle = await screen.findByRole("button", { name: "Choose folder" });
    expect((idle as HTMLButtonElement).disabled).toBe(false);
  });

  it("does nothing when the picker is cancelled", async () => {
    const picker = pickerReturning(null);
    render(<ChooseFolderView picker={picker} />);

    fireEvent.click(screen.getByRole("button", { name: "Choose folder" }));

    await waitFor(() => expect(picker.pick).toHaveBeenCalled());
    expect(LibraryService.chooseFolder).not.toHaveBeenCalled();
  });

  it("shows the core's message when the chosen folder is rejected", async () => {
    vi.mocked(LibraryService.chooseFolder).mockRejectedValue({
      code: "invalid",
      message: "Not a folder",
    });
    render(<ChooseFolderView picker={pickerReturning("/file")} />);

    fireEvent.click(screen.getByRole("button", { name: "Choose folder" }));

    expect((await screen.findByRole("alert")).textContent).toContain("Not a folder");
  });

  it.each([
    ["a plain string", "dialog failed"],
    ["an Error", new Error("dialog crashed")],
  ])("shows a message when the picker rejects with %s", async (_name, rejection) => {
    const picker: FolderPicker = { pick: vi.fn().mockRejectedValue(rejection) };
    render(<ChooseFolderView picker={picker} />);

    fireEvent.click(screen.getByRole("button", { name: "Choose folder" }));

    const alert = await screen.findByRole("alert");
    expect(alert.textContent).toMatch(/dialog (failed|crashed)/);
  });
});
