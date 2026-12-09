import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";

import { TRACK_ROW_LABELS } from "../../constants/labels";
import { makeTrack } from "../../services/library/__tests__/trackFixture";
import type { Track } from "../../types/generated/Track";
import { TrackRow } from "../TrackRow";

function renderRow(track: Track, patch: { current?: boolean; playing?: boolean } = {}) {
  const onPlay = vi.fn();
  const onOpenArtist = vi.fn();
  render(
    <TrackRow
      track={track}
      index={0}
      current={patch.current ?? false}
      playing={patch.playing ?? false}
      onPlay={onPlay}
      onOpenArtist={onOpenArtist}
    />,
  );
  return { onPlay, onOpenArtist };
}

describe("TrackRow", () => {
  afterEach(cleanup);

  it("lets the title, artist and file name pick their own direction", () => {
    renderRow(makeTrack(1, { title: "بهالا", artist: "پیشرو", file_name: "x.mp3" }));

    expect(screen.getByText("بهالا").getAttribute("dir")).toBe("auto");
    expect(screen.getByText("پیشرو").getAttribute("dir")).toBe("auto");
    expect(screen.getByText("x.mp3").getAttribute("dir")).toBe("auto");
  });

  it("shows the New, Needs tags and error badges from the track flags", () => {
    renderRow(makeTrack(1, { is_new: true, needs_tags: true, last_error: "Cannot decode" }));

    expect(screen.getByText(TRACK_ROW_LABELS.new)).toBeTruthy();
    expect(screen.getByText(TRACK_ROW_LABELS.needsTags)).toBeTruthy();
    expect(screen.getByText(TRACK_ROW_LABELS.error).getAttribute("title")).toBe("Cannot decode");
  });

  it("shows no badges for a plain track", () => {
    renderRow(makeTrack(1));

    expect(document.querySelector(".badge")).toBeNull();
  });

  it("falls back to the file name when the track has no title", () => {
    renderRow(makeTrack(1, { title: null, file_name: "9876.mp3" }));

    expect(screen.getAllByText("9876.mp3").length).toBeGreaterThan(0);
  });

  it("plays the track when the row is clicked", () => {
    const { onPlay } = renderRow(makeTrack(7));

    fireEvent.click(screen.getByText("Title 7"));

    expect(onPlay).toHaveBeenCalledWith(expect.objectContaining({ id: 7 }));
  });

  it("opens the artist without playing the row", () => {
    const { onPlay, onOpenArtist } = renderRow(makeTrack(7, { artist: "Example" }));

    fireEvent.click(screen.getByRole("button", { name: "Example" }));

    expect(onOpenArtist).toHaveBeenCalledWith("Example");
    expect(onPlay).not.toHaveBeenCalled();
  });

  it("shows an unknown artist as plain text, not a link", () => {
    renderRow(makeTrack(7, { artist: null }));

    expect(screen.getByText(TRACK_ROW_LABELS.unknownArtist)).toBeTruthy();
    expect(screen.queryByRole("button", { name: TRACK_ROW_LABELS.unknownArtist })).toBeNull();
  });

  it("disables the heart with the playlists tooltip and keeps the more button", () => {
    renderRow(makeTrack(7));

    const heart = screen.getByRole("button", { name: TRACK_ROW_LABELS.like });
    expect((heart as HTMLButtonElement).disabled).toBe(true);
    expect(heart.getAttribute("title")).toBe(TRACK_ROW_LABELS.arrivesWithPlaylists);
    expect(screen.getByRole("button", { name: TRACK_ROW_LABELS.more })).toBeTruthy();
  });

  it("marks the playing row and animates its bars only while playing", () => {
    renderRow(makeTrack(7), { current: true, playing: true });

    expect(document.querySelector(".row.is-current")).not.toBeNull();
    expect(document.querySelector(".eq.paused")).toBeNull();
  });

  it("pauses the bars of the current row while paused", () => {
    renderRow(makeTrack(7), { current: true, playing: false });

    expect(document.querySelector(".eq.paused")).not.toBeNull();
  });

  it("formats the duration as a clock", () => {
    renderRow(makeTrack(7, { duration_ms: 185_000 }));

    expect(screen.getByText("3:05")).toBeTruthy();
  });
});
