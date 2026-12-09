import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../../services/TagService", () => ({ TagService: { details: vi.fn() } }));

import { TRACK_PROPERTIES_LABELS as LABELS } from "../../constants/labels";
import { makeTrack } from "../../services/library/__tests__/trackFixture";
import { TagService } from "../../services/TagService";
import type { TrackDetails } from "../../types/generated/TrackDetails";
import { TrackPropertiesDialog } from "../TrackPropertiesDialog";

const details: TrackDetails = {
  track: makeTrack(5, { file_name: "بهالا.mp3", title_source: "Guess", artist_source: "Tags" }),
  abs_path: "/home/u/Music/بهالا.mp3",
  size: 5_242_880,
  bitrate: 320,
  tag_title: null,
  tag_artist: "Example",
  guessed_title: "Example",
  guessed_artist: null,
  override_title: null,
  override_artist: null,
};

describe("TrackPropertiesDialog", () => {
  beforeEach(() => {
    vi.mocked(TagService.details).mockResolvedValue(details);
  });
  afterEach(cleanup);

  async function open(onClose = vi.fn()) {
    render(<TrackPropertiesDialog trackId={5} onClose={onClose} />);
    await screen.findByText("/home/u/Music/بهالا.mp3");
    return onClose;
  }

  function valueOf(label: string): string {
    return screen.getByText(label).parentElement?.querySelector("dd")?.textContent ?? "";
  }

  it("is a modal dialog and asks the core for the track's details", async () => {
    await open();

    expect(screen.getByRole("dialog").getAttribute("aria-modal")).toBe("true");
    expect(screen.getByRole("dialog").classList.contains("dialog-wide")).toBe(true);
    expect(TagService.details).toHaveBeenCalledWith(5);
  });

  it("shows the file facts", async () => {
    await open();

    expect(valueOf(LABELS.path)).toBe("/home/u/Music/بهالا.mp3");
    expect(valueOf(LABELS.size)).toBe("5.0 MB");
    expect(valueOf(LABELS.bitrate)).toBe("320 kbps");
    expect(valueOf(LABELS.format)).toBe("MP3");
  });

  it("shows the tag, guessed and edited values, and where the shown names come from", async () => {
    await open();

    expect(valueOf(LABELS.tagTitle)).toBe("—");
    expect(valueOf(LABELS.overrideArtist)).toBe(LABELS.missing);
    expect(valueOf(LABELS.tagArtist)).toBe("Example");
    expect(valueOf(LABELS.guessedTitle)).toBe("Example");
    expect(valueOf(LABELS.titleSource)).toBe("A guess from the file name");
    expect(valueOf(LABELS.artistSource)).toBe("The file's tags");
  });

  it("is read-only: it has no inputs", async () => {
    await open();

    expect(document.querySelectorAll("input")).toHaveLength(0);
  });

  it("closes with the button and with Escape", async () => {
    const onClose = await open();

    fireEvent.click(screen.getByRole("button", { name: LABELS.close }));
    fireEvent.keyDown(screen.getByRole("dialog"), { key: "Escape" });

    expect(onClose).toHaveBeenCalledTimes(2);
  });

  it("shows an error when the details cannot be read", async () => {
    vi.mocked(TagService.details).mockRejectedValue({ message: "gone" });
    render(<TrackPropertiesDialog trackId={5} onClose={vi.fn()} />);

    await waitFor(() => expect(screen.getByRole("alert").textContent).toBe("gone"));
  });

  it("shows a loading note until the details arrive", async () => {
    vi.mocked(TagService.details).mockReturnValue(new Promise(() => undefined));
    render(<TrackPropertiesDialog trackId={5} onClose={vi.fn()} />);

    expect(screen.getByRole("status").textContent).toBe(LABELS.loading);
  });
});
