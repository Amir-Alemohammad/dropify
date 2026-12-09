import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { VIRTUALIZE_ABOVE } from "../../constants/views";
import { makeTrack } from "../../services/library/__tests__/trackFixture";
import { IDLE_PLAYER_STATE } from "../../constants/player";
import { usePlayerStore } from "../../state/usePlayerStore";
import { TrackList } from "../TrackList";

const tracksOf = (count: number) => Array.from({ length: count }, (_, i) => makeTrack(i + 1));

function renderList(count: number) {
  const onPlay = vi.fn();
  render(<TrackList tracks={tracksOf(count)} onPlay={onPlay} onOpenArtist={vi.fn()} />);
  return { onPlay };
}

describe("TrackList", () => {
  beforeEach(() => usePlayerStore.setState({ player: IDLE_PLAYER_STATE }));
  afterEach(cleanup);

  it("renders every row up to the virtualization limit", () => {
    renderList(VIRTUALIZE_ABOVE);

    expect(document.querySelectorAll(".row.track")).toHaveLength(VIRTUALIZE_ABOVE);
  });

  it("renders only a window of rows above the limit", () => {
    renderList(VIRTUALIZE_ABOVE + 1);

    const rendered = document.querySelectorAll(".row.track").length;
    expect(rendered).toBeGreaterThan(0);
    expect(rendered).toBeLessThan(VIRTUALIZE_ABOVE + 1);
  });

  it("numbers rows from 1", () => {
    renderList(3);

    expect(screen.getAllByText(/^[123]$/).map((cell) => cell.textContent)).toEqual(["1", "2", "3"]);
  });

  it("marks only the current track and reports clicks", () => {
    usePlayerStore.setState({ player: { ...IDLE_PLAYER_STATE, current: 2, playing: true } });
    const { onPlay } = renderList(3);

    expect(document.querySelectorAll(".row.is-current")).toHaveLength(1);
    fireEvent.click(screen.getByText("Title 3"));
    expect(onPlay).toHaveBeenCalledWith(expect.objectContaining({ id: 3 }));
  });
});
