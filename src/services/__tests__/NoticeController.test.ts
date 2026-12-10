import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../AppService", () => ({ AppService: { takePendingNotice: vi.fn() } }));
vi.mock("../TauriBridge", () => ({ TauriBridge: { listen: vi.fn() } }));

import { NOTICE_PENDING } from "../../constants/events";
import { AppService } from "../AppService";
import { NoticeController } from "../NoticeController";
import { TauriBridge } from "../TauriBridge";

const take = vi.mocked(AppService.takePendingNotice);
const listen = vi.mocked(TauriBridge.listen);

describe("NoticeController", () => {
  beforeEach(() => vi.resetAllMocks());

  it("shows a notice that was waiting when the window loaded", async () => {
    listen.mockResolvedValue(vi.fn());
    take.mockResolvedValue("This file is not there any more");
    const show = vi.fn();

    await new NoticeController(show).start();

    expect(show).toHaveBeenCalledWith("This file is not there any more");
  });

  it("shows nothing when no notice waits, and a notice that arrives later", async () => {
    let onPending: () => void = () => undefined;
    listen.mockImplementation(async (name, handler) => {
      expect(name).toBe(NOTICE_PENDING);
      onPending = handler as () => void;
      return () => undefined;
    });
    take.mockResolvedValueOnce(null).mockResolvedValueOnce("Couldn't open the file: x");
    const show = vi.fn();

    await new NoticeController(show).start();
    expect(show).not.toHaveBeenCalled();

    onPending();
    await vi.waitFor(() => expect(show).toHaveBeenCalledWith("Couldn't open the file: x"));
  });
});
