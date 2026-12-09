import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../../services/PlayerService", () => ({
  PlayerService: { setVolume: vi.fn(), toggleMute: vi.fn() },
}));

import { IDLE_PLAYER_STATE, WHEEL_NOTCH_PX } from "../../constants/player";
import { PlayerService } from "../../services/PlayerService";
import { usePlayerStore } from "../../state/usePlayerStore";
import { VolumeSlider } from "../VolumeSlider";

const service = vi.mocked(PlayerService);

describe("VolumeSlider", () => {
  beforeEach(() => {
    vi.resetAllMocks();
    // A command answers with the new state; the unchanged one is enough here.
    service.setVolume.mockResolvedValue({ ...IDLE_PLAYER_STATE, volume: 50 });
    service.toggleMute.mockResolvedValue({ ...IDLE_PLAYER_STATE, volume: 50 });
    usePlayerStore.setState({ player: { ...IDLE_PLAYER_STATE, volume: 50 }, pendingVolume: null });
  });
  afterEach(cleanup);

  it("is a slider named Volume at the current level", () => {
    render(<VolumeSlider />);
    expect((screen.getByRole("slider", { name: "Volume" }) as HTMLInputElement).value).toBe("50");
  });

  it("changes the volume by 5 per wheel notch and stops the page scrolling", async () => {
    render(<VolumeSlider />);
    const slider = screen.getByRole("slider", { name: "Volume" });
    const up = new WheelEvent("wheel", { deltaY: -100, cancelable: true, bubbles: true });
    slider.dispatchEvent(up);
    expect(service.setVolume).toHaveBeenLastCalledWith(55);
    expect(up.defaultPrevented).toBe(true);
    slider.dispatchEvent(new WheelEvent("wheel", { deltaY: 100, cancelable: true, bubbles: true }));
    await vi.waitFor(() => expect(service.setVolume).toHaveBeenLastCalledWith(50));
  });

  it("ignores a wheel event with no vertical movement", () => {
    render(<VolumeSlider />);
    screen
      .getByRole("slider", { name: "Volume" })
      .dispatchEvent(new WheelEvent("wheel", { deltaX: 40, deltaY: 0, cancelable: true }));
    expect(service.setVolume).not.toHaveBeenCalled();
  });

  it("sends one command at a time when notches come quicker than the core answers", async () => {
    const answers: Array<(state: typeof IDLE_PLAYER_STATE) => void> = [];
    service.setVolume.mockImplementation(() => new Promise((resolve) => answers.push(resolve)));
    render(<VolumeSlider />);
    const slider = screen.getByRole("slider", { name: "Volume" });
    for (let notch = 0; notch < 3; notch += 1) {
      slider.dispatchEvent(new WheelEvent("wheel", { deltaY: -100, cancelable: true }));
    }
    expect(service.setVolume.mock.calls).toEqual([[55]]);

    answers[0]({ ...IDLE_PLAYER_STATE, volume: 55 });
    await vi.waitFor(() => expect(service.setVolume).toHaveBeenCalledTimes(2));
    expect(service.setVolume).toHaveBeenLastCalledWith(65);
    answers[1]({ ...IDLE_PLAYER_STATE, volume: 65 });
  });

  it("adds up small touchpad deltas and steps once per notch of travel", () => {
    render(<VolumeSlider />);
    const slider = screen.getByRole("slider", { name: "Volume" });
    const swipe = (deltaY: number) =>
      slider.dispatchEvent(new WheelEvent("wheel", { deltaY, cancelable: true }));
    for (let event = 0; event < 4; event += 1) {
      swipe(-WHEEL_NOTCH_PX / 5);
    }
    expect(service.setVolume).not.toHaveBeenCalled();
    swipe(-WHEEL_NOTCH_PX / 5);
    expect(service.setVolume).toHaveBeenCalledTimes(1);
    expect(service.setVolume).toHaveBeenLastCalledWith(55);
  });

  it("clamps the wheel at 0 and 100", () => {
    usePlayerStore.setState({ player: { ...IDLE_PLAYER_STATE, volume: 98 } });
    render(<VolumeSlider />);
    screen
      .getByRole("slider", { name: "Volume" })
      .dispatchEvent(new WheelEvent("wheel", { deltaY: -100, cancelable: true }));
    expect(service.setVolume).toHaveBeenLastCalledWith(100);
  });

  it("sends the dragged value", () => {
    render(<VolumeSlider />);
    fireEvent.change(screen.getByRole("slider", { name: "Volume" }), { target: { value: "20" } });
    expect(service.setVolume).toHaveBeenCalledWith(20);
  });

  it("toggles mute and names the button after the muted state", () => {
    const { rerender } = render(<VolumeSlider />);
    fireEvent.click(screen.getByRole("button", { name: "Mute" }));
    expect(service.toggleMute).toHaveBeenCalledTimes(1);

    usePlayerStore.setState({ player: { ...IDLE_PLAYER_STATE, muted: true } });
    rerender(<VolumeSlider />);
    const button = screen.getByRole("button", { name: "Unmute" });
    expect(button.getAttribute("aria-pressed")).toBe("true");
    expect(button.className).toContain("is-muted");
  });
});
