import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../../services/AppService", () => ({
  AppService: {
    version: () => Promise.resolve("9.9.9"),
    paths: () => Promise.resolve({ config: "/c", data: "/d", cache: "/k" }),
  },
}));

vi.mock("../../services/SettingsService", () => ({
  SettingsService: { get: vi.fn(), update: vi.fn() },
}));

vi.mock("../../services/TauriBridge", async (importOriginal) => {
  const original = await importOriginal<typeof import("../../services/TauriBridge")>();
  original.TauriBridge.listen = () => Promise.resolve(() => undefined);
  return original;
});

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

import { SettingsService } from "../../services/SettingsService";
import { LibraryService } from "../../services/LibraryService";
import { useLibraryStore } from "../../state/useLibraryStore";
import { useUiStore } from "../../state/useUiStore";
import { AppShell } from "../AppShell";

const service = vi.mocked(LibraryService);

describe("AppShell", () => {
  beforeEach(() => {
    vi.resetAllMocks();
    vi.mocked(SettingsService.get).mockResolvedValue({} as never);
    useLibraryStore.setState({ folder: null, loadError: null });
    useUiStore.setState({ view: "all" });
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

  it("shows Settings instead of the missing-folder screen when Settings is open", async () => {
    useLibraryStore.setState({
      folder: { path: "/gone", exists: false } as never,
    });
    useUiStore.setState({ view: "settings" });
    render(<AppShell />);

    expect(await screen.findByRole("heading", { name: "Settings", level: 1 })).toBeTruthy();
    expect(screen.getByRole("button", { name: "Choose folder…" })).toBeTruthy();
    expect(screen.queryByText("Your music folder is missing")).toBeNull();
  });

  it("shows Settings instead of the load error when Settings is open", async () => {
    useLibraryStore.setState({ loadError: { code: "database", message: "read-only" } });
    useUiStore.setState({ view: "settings" });
    render(<AppShell />);

    expect(await screen.findByRole("heading", { name: "Settings", level: 1 })).toBeTruthy();
    expect(screen.queryByRole("alert")).toBeNull();
  });
});
