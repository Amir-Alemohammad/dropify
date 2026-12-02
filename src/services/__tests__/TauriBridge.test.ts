import { beforeEach, describe, expect, it, vi } from "vitest";

const invokeMock = vi.hoisted(() => vi.fn());
const convertFileSrcMock = vi.hoisted(() => vi.fn());
const listenMock = vi.hoisted(() => vi.fn());

vi.mock("@tauri-apps/api/core", () => ({ invoke: invokeMock, convertFileSrc: convertFileSrcMock }));
vi.mock("@tauri-apps/api/event", () => ({ listen: listenMock }));

import { TauriBridge } from "../TauriBridge";

describe("TauriBridge.invoke", () => {
  beforeEach(() => {
    invokeMock.mockReset();
    listenMock.mockReset();
  });

  it("resolves with the command result", async () => {
    invokeMock.mockResolvedValue("0.1.0");
    await expect(TauriBridge.invoke<string>("app_version")).resolves.toBe("0.1.0");
    expect(invokeMock).toHaveBeenCalledWith("app_version", undefined);
  });

  it("rejects with the AppErrorPayload the core sent", async () => {
    invokeMock.mockRejectedValue({ code: "folder", message: "missing" });
    await expect(TauriBridge.invoke("choose_folder", { path: "/x" })).rejects.toEqual({
      code: "folder",
      message: "missing",
    });
  });

  it("turns a non-object rejection into an internal error", async () => {
    invokeMock.mockRejectedValue("boom");
    await expect(TauriBridge.invoke("app_version")).rejects.toEqual({
      code: "internal",
      message: "boom",
    });
  });

  it("turns an Error rejection into an internal error with its message", async () => {
    invokeMock.mockRejectedValue(new Error("bridge down"));
    await expect(TauriBridge.invoke("app_version")).rejects.toEqual({
      code: "internal",
      message: "bridge down",
    });
  });
});

describe("TauriBridge.listen", () => {
  it("passes the payload to the handler and returns the unsubscribe function", async () => {
    const unlisten = vi.fn();
    listenMock.mockImplementation(async (_event, callback) => {
      callback({ payload: 42 });
      return unlisten;
    });
    const handler = vi.fn();

    const stop = await TauriBridge.listen<number>("tick", handler);

    expect(handler).toHaveBeenCalledWith(42);
    stop();
    expect(unlisten).toHaveBeenCalledOnce();
  });
});

describe("TauriBridge.assetUrl", () => {
  it("converts a file path with convertFileSrc", () => {
    convertFileSrcMock.mockReturnValue("asset://localhost/x");
    expect(TauriBridge.assetUrl("/home/u/.cache/dropify/covers/a.jpg")).toBe("asset://localhost/x");
    expect(convertFileSrcMock).toHaveBeenCalledWith("/home/u/.cache/dropify/covers/a.jpg");
  });
});
