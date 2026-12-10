import { beforeEach, describe, expect, it, vi } from "vitest";

const invokeMock = vi.hoisted(() => vi.fn());
vi.mock("@tauri-apps/api/core", () => ({ invoke: invokeMock, convertFileSrc: vi.fn() }));
vi.mock("@tauri-apps/api/event", () => ({ listen: vi.fn() }));

import { SettingsService } from "../SettingsService";

describe("SettingsService.update", () => {
  beforeEach(() => {
    invokeMock.mockReset();
    invokeMock.mockResolvedValue({});
  });

  it("sends only the patch, so the core merges it into the latest settings", async () => {
    await SettingsService.update({ show_tray_icon: false });

    expect(invokeMock).toHaveBeenCalledTimes(1);
    expect(invokeMock).toHaveBeenCalledWith("update_settings_patch", {
      patch: { show_tray_icon: false },
    });
  });

  it("two quick changes both arrive, each as its own patch", async () => {
    await Promise.all([
      SettingsService.update({ show_tray_icon: false }),
      SettingsService.update({ notify_now_playing: true }),
    ]);

    expect(invokeMock.mock.calls.map(([, args]) => args)).toEqual([
      { patch: { show_tray_icon: false } },
      { patch: { notify_now_playing: true } },
    ]);
  });
});
