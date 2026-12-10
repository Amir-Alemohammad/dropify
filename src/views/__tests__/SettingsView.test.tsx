import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../../services/SettingsService", () => ({
  SettingsService: { get: vi.fn(), update: vi.fn() },
}));
vi.mock("../../services/AppService", () => ({
  AppService: { version: vi.fn(), paths: vi.fn() },
}));
vi.mock("../../services/LibraryService", () => ({
  LibraryService: { chooseFolder: vi.fn() },
}));
vi.mock("../../services/TauriBridge", () => ({ TauriBridge: { listen: vi.fn() } }));

import { SETTINGS_LABELS } from "../../constants/labels";
import { THIRD_PARTY_LIBRARY_COUNT } from "../../constants/thirdParty";
import { AppService } from "../../services/AppService";
import { LibraryService } from "../../services/LibraryService";
import { SettingsService } from "../../services/SettingsService";
import { TauriBridge } from "../../services/TauriBridge";
import { useLibraryStore } from "../../state/useLibraryStore";
import { useUiStore } from "../../state/useUiStore";
import type { FolderStatus } from "../../types/generated/FolderStatus";
import type { Settings } from "../../types/generated/Settings";
import type { FolderPicker } from "../../types/library";
import { SettingsView } from "../SettingsView";

const settings: Settings = {
  watched_folder: "/home/user/Downloads/موسیقی",
  theme: "System",
  keep_playing_when_closed: true,
  notify_new_downloads: true,
  notify_now_playing: false,
  show_tray_icon: true,
  inhibit_suspend: true,
  ui: { last_view: "", sort_by_view: {}, scroll_by_view: {} },
};

const folder: FolderStatus = {
  path: settings.watched_folder,
  exists: true,
  watching: true,
  watch_error: null,
  counts_by_format: [],
  last_scan_at: null,
};

function pickerReturning(path: string | null): FolderPicker {
  return { pick: vi.fn().mockResolvedValue(path) };
}

describe("SettingsView", () => {
  beforeEach(() => {
    vi.resetAllMocks();
    vi.mocked(SettingsService.get).mockResolvedValue(settings);
    vi.mocked(SettingsService.update).mockResolvedValue(settings);
    vi.mocked(AppService.version).mockResolvedValue("1.2.3");
    vi.mocked(AppService.paths).mockResolvedValue({
      config: "/home/u/.config/dropify",
      data: "/home/u/.local/share/dropify",
      cache: "/home/u/.cache/dropify",
    });
    vi.mocked(TauriBridge.listen).mockResolvedValue(() => {});
    useLibraryStore.setState({ folder, progress: null });
    useUiStore.setState({ toast: null });
  });
  afterEach(cleanup);

  it("turning off Show tray icon saves show_tray_icon false", async () => {
    render(<SettingsView picker={pickerReturning(null)} />);

    const tray = await screen.findByRole("switch", { name: SETTINGS_LABELS.showTray });
    expect((tray as HTMLInputElement).checked).toBe(true);
    fireEvent.click(tray);

    await waitFor(() =>
      expect(SettingsService.update).toHaveBeenCalledWith({ show_tray_icon: false }),
    );
  });

  it("each switch saves its own setting", async () => {
    render(<SettingsView picker={pickerReturning(null)} />);

    fireEvent.click(await screen.findByRole("switch", { name: SETTINGS_LABELS.keepPlaying }));
    fireEvent.click(screen.getByRole("switch", { name: SETTINGS_LABELS.inhibitSuspend }));
    fireEvent.click(screen.getByRole("switch", { name: SETTINGS_LABELS.notifyNewDownloads }));
    fireEvent.click(screen.getByRole("switch", { name: SETTINGS_LABELS.notifyNowPlaying }));

    await waitFor(() => expect(SettingsService.update).toHaveBeenCalledTimes(4));
    expect(SettingsService.update).toHaveBeenCalledWith({ keep_playing_when_closed: false });
    expect(SettingsService.update).toHaveBeenCalledWith({ inhibit_suspend: false });
    expect(SettingsService.update).toHaveBeenCalledWith({ notify_new_downloads: false });
    expect(SettingsService.update).toHaveBeenCalledWith({ notify_now_playing: true });
  });

  it("choosing a theme saves it", async () => {
    render(<SettingsView picker={pickerReturning(null)} />);

    fireEvent.click(await screen.findByRole("radio", { name: SETTINGS_LABELS.themes.Dark }));

    await waitFor(() => expect(SettingsService.update).toHaveBeenCalledWith({ theme: "Dark" }));
  });

  it("follows settings:changed", async () => {
    render(<SettingsView picker={pickerReturning(null)} />);
    const tray = await screen.findByRole("switch", { name: SETTINGS_LABELS.showTray });
    const handler = vi.mocked(TauriBridge.listen).mock.calls[0][1] as (value: Settings) => void;

    handler({ ...settings, show_tray_icon: false });

    await waitFor(() => expect((tray as HTMLInputElement).checked).toBe(false));
  });

  it("shows a toast when saving fails", async () => {
    vi.mocked(SettingsService.update).mockRejectedValue({ code: "Internal", message: "disk full" });
    render(<SettingsView picker={pickerReturning(null)} />);

    fireEvent.click(await screen.findByRole("switch", { name: SETTINGS_LABELS.showTray }));

    await waitFor(() => expect(useUiStore.getState().toast?.text).toContain("disk full"));
  });

  it("Choose folder opens the picker and switches the folder", async () => {
    vi.mocked(LibraryService.chooseFolder).mockResolvedValue({ ...folder, path: "/music" });
    render(<SettingsView picker={pickerReturning("/music")} />);

    expect(screen.getByText(folder.path)).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: SETTINGS_LABELS.chooseFolder }));

    await waitFor(() => expect(LibraryService.chooseFolder).toHaveBeenCalledWith("/music"));
  });

  it("About shows the version and the data folders", async () => {
    render(<SettingsView picker={pickerReturning(null)} />);

    expect(await screen.findByText("Dropify 1.2.3")).toBeTruthy();
    expect(await screen.findByText("/home/u/.config/dropify")).toBeTruthy();
    expect(screen.getByText("/home/u/.local/share/dropify")).toBeTruthy();
    expect(screen.getByText("/home/u/.cache/dropify")).toBeTruthy();
    expect(screen.getByText(SETTINGS_LABELS.licenseSummary)).toBeTruthy();
    expect(screen.getByText(SETTINGS_LABELS.fontsLicense)).toBeTruthy();
    expect(screen.getByText(SETTINGS_LABELS.librariesNote(THIRD_PARTY_LIBRARY_COUNT))).toBeTruthy();
    expect(screen.getByText(SETTINGS_LABELS.licensesFolder)).toBeTruthy();
  });
});
