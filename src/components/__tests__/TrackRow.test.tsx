import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";

vi.mock("../../services/PlaylistService", () => ({
  PlaylistService: { toggleLike: vi.fn().mockResolvedValue(undefined) },
}));

import { TRACK_ROW_LABELS } from "../../constants/labels";
import { PlaylistService } from "../../services/PlaylistService";
import { makeTrack } from "../../services/library/__tests__/trackFixture";
import type { Track } from "../../types/generated/Track";
import { TrackRow } from "../TrackRow";

interface RowPatch {
  current?: boolean;
  playing?: boolean;
  selected?: boolean;
  tabbable?: boolean;
  menuOpen?: boolean;
}

function renderRow(track: Track, patch: RowPatch = {}) {
  const onPlay = vi.fn();
  const onOpenArtist = vi.fn();
  const onSelect = vi.fn();
  const onOpenMenu = vi.fn();
  const onFocusRow = vi.fn();
  render(
    <TrackRow
      track={track}
      index={0}
      setSize={5}
      current={patch.current ?? false}
      playing={patch.playing ?? false}
      selected={patch.selected ?? false}
      tabbable={patch.tabbable ?? true}
      menuOpen={patch.menuOpen ?? false}
      onPlay={onPlay}
      onOpenArtist={onOpenArtist}
      onSelect={onSelect}
      onOpenMenu={onOpenMenu}
      onFocusRow={onFocusRow}
    />,
  );
  return { onPlay, onOpenArtist, onSelect, onOpenMenu, onFocusRow };
}

describe("TrackRow", () => {
  afterEach(cleanup);

  it("lets the title, artist and file name pick their own direction", () => {
    renderRow(makeTrack(1, { title: "بهالا", artist: "پیشرو", file_name: "x.mp3" }));

    expect(screen.getByText("بهالا").getAttribute("dir")).toBe("auto");
    expect(screen.getByText("پیشرو").getAttribute("dir")).toBe("auto");
    expect(screen.getByText("x.mp3").getAttribute("dir")).toBe("auto");
  });

  it("hides the New badge on the track that is playing now", () => {
    renderRow(makeTrack(1, { is_new: true }), { current: true });

    expect(screen.queryByText(TRACK_ROW_LABELS.new)).toBeNull();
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

  it("likes the track from the heart without playing it", () => {
    const { onPlay } = renderRow(makeTrack(7));

    const heart = screen.getByRole("button", { name: TRACK_ROW_LABELS.like });
    fireEvent.click(heart);

    expect(PlaylistService.toggleLike).toHaveBeenCalledWith(7);
    expect(onPlay).not.toHaveBeenCalled();
  });

  it("reflects the like in aria-pressed and keeps the heart out of the tab order", () => {
    renderRow(makeTrack(7, { liked: true, liked_at: 5 }));

    const heart = screen.getByRole("button", { name: TRACK_ROW_LABELS.like });
    expect(heart.getAttribute("aria-pressed")).toBe("true");
    expect(heart.getAttribute("tabindex")).toBe("-1");
    expect((heart as HTMLButtonElement).disabled).toBe(false);
    expect(heart.getAttribute("title")).toBeNull();
    expect(screen.getByRole("button", { name: TRACK_ROW_LABELS.more })).toBeTruthy();
  });

  it("shows an unliked track as not pressed", () => {
    renderRow(makeTrack(7));

    expect(
      screen.getByRole("button", { name: TRACK_ROW_LABELS.like }).getAttribute("aria-pressed"),
    ).toBe("false");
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

  describe("semantics and selection", () => {
    const row = () => screen.getByRole("option");

    it("is an option that reports its position and selection", () => {
      renderRow(makeTrack(7), { selected: true });

      expect(row().getAttribute("aria-selected")).toBe("true");
      expect(row().getAttribute("aria-posinset")).toBe("1");
      expect(row().getAttribute("aria-setsize")).toBe("5");
    });

    it("marks only the playing row with aria-current", () => {
      renderRow(makeTrack(7), { current: true });

      expect(row().getAttribute("aria-current")).toBe("true");
    });

    it("has no aria-current when it is not the loaded track", () => {
      renderRow(makeTrack(7));

      expect(row().hasAttribute("aria-current")).toBe(false);
      expect(row().getAttribute("aria-selected")).toBe("false");
    });

    it("is tabbable only when it is the roving row", () => {
      renderRow(makeTrack(7), { tabbable: false });

      expect(row().getAttribute("tabindex")).toBe("-1");
    });

    it("selects and plays on a plain click", () => {
      const { onSelect, onPlay } = renderRow(makeTrack(7));

      fireEvent.click(row());

      expect(onSelect).toHaveBeenCalledWith(expect.objectContaining({ id: 7 }), {
        toggle: false,
        range: false,
      });
      expect(onPlay).toHaveBeenCalledTimes(1);
    });

    it("only selects on Ctrl+click and Shift+click", () => {
      const { onSelect, onPlay } = renderRow(makeTrack(7));

      fireEvent.click(row(), { ctrlKey: true });
      fireEvent.click(row(), { shiftKey: true });

      expect(onSelect).toHaveBeenNthCalledWith(1, expect.anything(), {
        toggle: true,
        range: false,
      });
      expect(onSelect).toHaveBeenNthCalledWith(2, expect.anything(), {
        toggle: false,
        range: true,
      });
      expect(onPlay).not.toHaveBeenCalled();
    });

    it("opens the menu at the pointer on right-click", () => {
      const { onOpenMenu } = renderRow(makeTrack(7));

      fireEvent.contextMenu(row(), { clientX: 30, clientY: 40 });

      expect(onOpenMenu).toHaveBeenCalledWith(
        expect.objectContaining({ id: 7 }),
        expect.objectContaining({ x: 30, y: 40, opener: row() }),
        0,
      );
    });

    it("opens the menu from the more button without playing", () => {
      const { onOpenMenu, onPlay } = renderRow(makeTrack(7));
      const more = screen.getByRole("button", { name: TRACK_ROW_LABELS.more });

      fireEvent.click(more);

      expect(onOpenMenu).toHaveBeenCalledWith(
        expect.objectContaining({ id: 7 }),
        expect.objectContaining({ opener: more }),
        0,
      );
      expect(onPlay).not.toHaveBeenCalled();
    });

    it("shows a grip and the reorder data attributes only when the list can be reordered", () => {
      const handleProps = {
        onPointerDown: vi.fn(),
        onPointerMove: vi.fn(),
        onPointerUp: vi.fn(),
        onPointerCancel: vi.fn(),
        onLostPointerCapture: vi.fn(),
      };
      const onKeyDown = vi.fn();
      const { container } = render(
        <TrackRow
          track={makeTrack(7)}
          index={3}
          setSize={5}
          current={false}
          playing={false}
          selected={false}
          tabbable
          menuOpen={false}
          reorder={{
            rowProps: {
              "data-row-index": 3,
              "data-dragging": false,
              "data-drop-edge": undefined,
              onKeyDown,
            },
            handleProps,
          }}
          onPlay={vi.fn()}
          onOpenArtist={vi.fn()}
          onSelect={vi.fn()}
          onOpenMenu={vi.fn()}
          onFocusRow={vi.fn()}
        />,
      );

      expect(container.querySelector(".row-grip")).not.toBeNull();
      expect(row().getAttribute("data-row-index")).toBe("3");
      fireEvent.keyDown(row(), { key: "ArrowUp", altKey: true });
      expect(onKeyDown).toHaveBeenCalled();
    });

    it("has no grip in a plain list", () => {
      renderRow(makeTrack(7));

      expect(document.querySelector(".row-grip")).toBeNull();
      expect(row().hasAttribute("data-row-index")).toBe(false);
    });

    it("keeps the artist and more buttons out of the Tab order", () => {
      renderRow(makeTrack(7, { artist: "Example" }));

      expect(screen.getByRole("button", { name: "Example" }).getAttribute("tabindex")).toBe("-1");
      expect(
        screen.getByRole("button", { name: TRACK_ROW_LABELS.more }).getAttribute("tabindex"),
      ).toBe("-1");
    });

    it("tells screen readers whether its menu is open", () => {
      renderRow(makeTrack(7), { menuOpen: true });

      expect(
        screen.getByRole("button", { name: TRACK_ROW_LABELS.more }).getAttribute("aria-expanded"),
      ).toBe("true");
    });

    it("reports focus so the roving row follows it", () => {
      const { onFocusRow } = renderRow(makeTrack(7));

      fireEvent.focus(row());

      expect(onFocusRow).toHaveBeenCalledWith(0);
    });
  });
});
