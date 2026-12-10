import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../../services/AppService", () => ({
  AppService: { version: () => Promise.resolve("9.9.9") },
}));

vi.mock("../../services/LibraryService", () => ({
  LibraryService: {
    listTracks: vi.fn(),
    folderStatus: vi.fn(),
    onChanged: vi.fn(),
    onScanProgress: vi.fn(),
    onScanFinished: vi.fn(),
    onFolderStatus: vi.fn(),
    onNewTracks: vi.fn(),
  },
}));

import { LibraryService } from "../../services/LibraryService";
import { useLibraryStore } from "../../state/useLibraryStore";
import { AppShell } from "../AppShell";

const service = vi.mocked(LibraryService);

describe("AppShell", () => {
  beforeEach(() => {
    vi.resetAllMocks();
    useLibraryStore.setState({ folder: null, loadError: null });
  });
  afterEach(cleanup);

  it("renders the sidebar, main and player bar regions", () => {
    render(<AppShell />);

    expect(screen.getByRole("navigation")).toBeTruthy();
    expect(screen.getByRole("main")).toBeTruthy();
    expect(screen.getByRole("contentinfo")).toBeTruthy();
  });

  it("shows the app version in the sidebar", async () => {
    render(<AppShell />);

    expect(await screen.findByText("Dropify 9.9.9")).toBeTruthy();
  });

  it("shows why the library could not be loaded when the database failed", async () => {
    const unsubscribe = () => undefined;
    service.onChanged.mockResolvedValue(unsubscribe);
    service.onScanProgress.mockResolvedValue(unsubscribe);
    service.onScanFinished.mockResolvedValue(unsubscribe);
    service.onFolderStatus.mockResolvedValue(unsubscribe);
    service.onNewTracks.mockResolvedValue(unsubscribe);
    service.folderStatus.mockRejectedValue({ code: "database", message: "disk is read-only" });
    service.listTracks.mockRejectedValue({ code: "database", message: "disk is read-only" });
    render(<AppShell />);

    await expect(useLibraryStore.getState().start()).rejects.toBeDefined();

    const alert = await screen.findByRole("alert");
    expect(alert.textContent).toContain("Dropify couldn't open your library");
    expect(alert.textContent).toContain("disk is read-only");
  });
});
