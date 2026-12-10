import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../../services/TagService", () => ({
  TagService: { details: vi.fn(), save: vi.fn(), reset: vi.fn() },
}));

import { TagService } from "../../services/TagService";
import { useLibraryStore } from "../../state/useLibraryStore";
import type { NameSource } from "../../types/generated/NameSource";
import type { Track } from "../../types/generated/Track";
import type { TrackDetails } from "../../types/generated/TrackDetails";
import { TagEditorDialog } from "../TagEditorDialog";

const track = (id: number, artist: string | null, titleSource: NameSource = "Tags"): Track => ({
  id,
  rel_path: "a/song.mp3",
  file_name: "Artist - Song.mp3",
  format: "Mp3",
  duration_ms: 1000,
  title: "Song",
  title_source: titleSource,
  artist,
  artist_source: artist === null ? "FileName" : "Tags",
  album: null,
  cover_path: null,
  first_seen_at: 1,
  is_new: false,
  needs_tags: false,
  liked: false,
  liked_at: null,
  play_count: 0,
  last_error: null,
});

const details = (titleSource: NameSource = "Tags"): TrackDetails => ({
  track: track(7, "Mehdi", titleSource),
  abs_path: "/music/a/song.mp3",
  size: 10,
  bitrate: null,
  tag_title: null,
  tag_artist: null,
  guessed_title: null,
  guessed_artist: null,
  override_title: null,
  override_artist: null,
});

const open = async (onClose = vi.fn()) => {
  render(<TagEditorDialog trackId={7} onClose={onClose} />);
  await screen.findByRole("dialog");
  await screen.findByDisplayValue("Song");
  return onClose;
};

describe("TagEditorDialog", () => {
  beforeEach(() => {
    vi.resetAllMocks();
    vi.mocked(TagService.details).mockResolvedValue(details());
    useLibraryStore.setState({
      tracksById: {
        1: track(1, "Mehdi"),
        2: track(2, "Mehdi"),
        3: track(3, "Sara"),
        4: track(4, null),
      },
      order: [1, 2, 3, 4],
    });
  });
  afterEach(cleanup);

  it("is a modal dialog showing the raw file name read-only", async () => {
    await open();

    expect(screen.getByRole("dialog").getAttribute("aria-modal")).toBe("true");
    const raw = screen.getByDisplayValue("Artist - Song.mp3") as HTMLInputElement;
    expect(raw.readOnly).toBe(true);
  });

  it("starts with 'Also save into the file' unchecked and saves write_to_file false", async () => {
    vi.mocked(TagService.save).mockResolvedValue(track(7, "Mehdi"));
    const onClose = await open();

    expect((screen.getByLabelText("Also save into the file") as HTMLInputElement).checked).toBe(
      false,
    );
    fireEvent.change(screen.getByLabelText("Title"), { target: { value: "New" } });
    fireEvent.click(screen.getByRole("button", { name: "Save" }));

    await waitFor(() => expect(onClose).toHaveBeenCalled());
    expect(TagService.save).toHaveBeenCalledWith({
      track_id: 7,
      title: "New",
      artist: null,
      write_to_file: false,
      file_title: null,
      file_artist: null,
    });
  });

  it("sends write_to_file true when ticked, and null for a blank field", async () => {
    vi.mocked(TagService.save).mockResolvedValue(track(7, null));
    await open();

    fireEvent.click(screen.getByLabelText("Also save into the file"));
    fireEvent.change(screen.getByLabelText("Title"), { target: { value: "New" } });
    fireEvent.change(screen.getByLabelText("Artist"), { target: { value: "  " } });
    fireEvent.click(screen.getByRole("button", { name: "Save" }));

    await waitFor(() => expect(TagService.save).toHaveBeenCalled());
    expect(vi.mocked(TagService.save).mock.calls[0][0]).toMatchObject({
      artist: null,
      write_to_file: true,
    });
  });

  it("shows a guessed hint only for fields whose source is Guess", async () => {
    vi.mocked(TagService.details).mockResolvedValue(details("Guess"));
    await open();

    expect(screen.getAllByText("guessed")).toHaveLength(1);
  });

  it("shows no guessed hint when nothing is guessed", async () => {
    await open();

    expect(screen.queryByText("guessed")).toBeNull();
  });

  it("offers each library artist once as a suggestion", async () => {
    await open();

    const options = Array.from(document.querySelectorAll("datalist option")).map((o) =>
      o.getAttribute("value"),
    );
    expect(options.sort()).toEqual(["Mehdi", "Sara"]);
  });

  it("closes on Escape without saving", async () => {
    const onClose = await open();

    fireEvent.keyDown(screen.getByRole("dialog"), { key: "Escape" });

    expect(onClose).toHaveBeenCalled();
    expect(TagService.save).not.toHaveBeenCalled();
  });

  it("shows a TagWrite error verbatim and stays open", async () => {
    const message =
      "Couldn't save into the file: it is read-only. Your change is saved in Dropify.";
    vi.mocked(TagService.save).mockRejectedValue({ code: "tag_write", message });
    const onClose = await open();

    fireEvent.click(screen.getByLabelText("Also save into the file"));
    fireEvent.change(screen.getByLabelText("Title"), { target: { value: "New" } });
    fireEvent.click(screen.getByRole("button", { name: "Save" }));

    expect((await screen.findByRole("alert")).textContent).toBe(message);
    expect(onClose).not.toHaveBeenCalled();
  });

  it("resets to the file's values and closes", async () => {
    vi.mocked(TagService.reset).mockResolvedValue(track(7, "Mehdi"));
    const onClose = await open();

    fireEvent.click(screen.getByRole("button", { name: "Reset to file" }));

    await waitFor(() => expect(onClose).toHaveBeenCalled());
    expect(TagService.reset).toHaveBeenCalledWith(7);
  });

  it("wraps Tab from the last control to the first, and Shift+Tab back", async () => {
    await open();
    const dialog = screen.getByRole("dialog");
    const first = screen.getByDisplayValue("Artist - Song.mp3");
    const save = screen.getByRole("button", { name: "Save" });

    save.focus();
    fireEvent.keyDown(save, { key: "Tab" });
    expect(document.activeElement).toBe(first);

    fireEvent.keyDown(first, { key: "Tab", shiftKey: true });
    expect(document.activeElement).toBe(save);
    expect(dialog.contains(document.activeElement)).toBe(true);
  });

  it("returns focus to the opener on unmount", async () => {
    const opener = document.createElement("button");
    document.body.append(opener);
    opener.focus();
    const { unmount } = render(<TagEditorDialog trackId={7} onClose={vi.fn()} />);
    await screen.findByDisplayValue("Song");

    unmount();

    expect(document.activeElement).toBe(opener);
    opener.remove();
  });

  it("focuses Title once the details load", async () => {
    await open();

    expect(document.activeElement).toBe(screen.getByLabelText("Title"));
  });

  it("closes without calling the service when nothing changed and the box is unticked", async () => {
    const onClose = await open();

    fireEvent.click(screen.getByRole("button", { name: "Save" }));

    expect(onClose).toHaveBeenCalled();
    expect(TagService.save).not.toHaveBeenCalled();
  });

  it("creates no override for an untouched field, so editing Title leaves Artist alone", async () => {
    vi.mocked(TagService.save).mockResolvedValue(track(7, "Mehdi"));
    await open();

    fireEvent.change(screen.getByLabelText("Title"), { target: { value: "New" } });
    fireEvent.click(screen.getByRole("button", { name: "Save" }));

    await waitFor(() => expect(TagService.save).toHaveBeenCalled());
    expect(vi.mocked(TagService.save).mock.calls[0][0].artist).toBeNull();
  });

  it("keeps an existing override for an untouched field", async () => {
    vi.mocked(TagService.details).mockResolvedValue({
      ...details(),
      override_artist: "Mehdi",
    });
    vi.mocked(TagService.save).mockResolvedValue(track(7, "Mehdi"));
    await open();

    fireEvent.change(screen.getByLabelText("Title"), { target: { value: "New" } });
    fireEvent.click(screen.getByRole("button", { name: "Save" }));

    await waitFor(() => expect(TagService.save).toHaveBeenCalled());
    expect(vi.mocked(TagService.save).mock.calls[0][0].artist).toBe("Mehdi");
  });

  it("writes the displayed values into the file, guesses included, but overrides only the changed field", async () => {
    vi.mocked(TagService.details).mockResolvedValue({
      ...details("Tags"),
      track: { ...track(7, "Guessed Singer"), artist_source: "Guess" },
    });
    vi.mocked(TagService.save).mockResolvedValue(track(7, "Guessed Singer"));
    const onClose = await open();

    fireEvent.click(screen.getByLabelText("Also save into the file"));
    fireEvent.change(screen.getByLabelText("Title"), { target: { value: "New" } });
    fireEvent.click(screen.getByRole("button", { name: "Save" }));

    await waitFor(() => expect(onClose).toHaveBeenCalled());
    expect(TagService.save).toHaveBeenCalledWith({
      track_id: 7,
      title: "New",
      artist: null,
      write_to_file: true,
      file_title: "New",
      file_artist: "Guessed Singer",
    });
  });

  it("writes the displayed values when the box is ticked and nothing changed", async () => {
    vi.mocked(TagService.save).mockResolvedValue(track(7, "Mehdi"));
    const onClose = await open();

    fireEvent.click(screen.getByLabelText("Also save into the file"));
    fireEvent.click(screen.getByRole("button", { name: "Save" }));

    await waitFor(() => expect(onClose).toHaveBeenCalled());
    expect(TagService.save).toHaveBeenCalledWith({
      track_id: 7,
      title: null,
      artist: null,
      write_to_file: true,
      file_title: "Song",
      file_artist: "Mehdi",
    });
  });

  it("stays open with a notice when the box is ticked and both fields are blank", async () => {
    const onClose = await open();

    fireEvent.click(screen.getByLabelText("Also save into the file"));
    fireEvent.change(screen.getByLabelText("Title"), { target: { value: " " } });
    fireEvent.change(screen.getByLabelText("Artist"), { target: { value: "" } });
    fireEvent.click(screen.getByRole("button", { name: "Save" }));

    expect((await screen.findByRole("alert")).textContent).toBe(
      "There is nothing to save into the file. Type a title or artist first.",
    );
    expect(onClose).not.toHaveBeenCalled();
    expect(TagService.save).not.toHaveBeenCalled();
  });

  it("does not treat added surrounding spaces as a change", async () => {
    const onClose = await open();

    fireEvent.change(screen.getByLabelText("Title"), { target: { value: "Song " } });
    fireEvent.click(screen.getByRole("button", { name: "Save" }));

    expect(onClose).toHaveBeenCalled();
    expect(TagService.save).not.toHaveBeenCalled();
  });

  it("ignores Escape and Cancel while a save is in flight", async () => {
    vi.mocked(TagService.save).mockReturnValue(new Promise(() => {}));
    const onClose = await open();

    fireEvent.change(screen.getByLabelText("Title"), { target: { value: "New" } });
    fireEvent.click(screen.getByRole("button", { name: "Save" }));
    fireEvent.keyDown(screen.getByRole("dialog"), { key: "Escape" });

    expect(onClose).not.toHaveBeenCalled();
  });
});
