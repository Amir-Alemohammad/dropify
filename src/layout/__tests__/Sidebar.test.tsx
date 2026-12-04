import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it } from "vitest";

import { useLibraryStore } from "../../state/useLibraryStore";
import type { Track } from "../../types/generated/Track";
import { Sidebar } from "../Sidebar";

const track = (id: number, needsTags: boolean) => ({ id, needs_tags: needsTags }) as Track;

describe("Sidebar needs-tags count", () => {
  beforeEach(() => useLibraryStore.setState({ tracksById: {}, order: [] }));
  afterEach(cleanup);

  it("shows the count of tracks needing tags", () => {
    useLibraryStore.setState({
      tracksById: { 1: track(1, true), 2: track(2, true), 3: track(3, false) },
    });
    render(<Sidebar />);

    expect(screen.getByText("2").className).toContain("nav-count-warn");
  });

  it("shows no count when every track has tags", () => {
    useLibraryStore.setState({ tracksById: { 1: track(1, false) } });
    render(<Sidebar />);

    expect(document.querySelector(".nav-count")).toBeNull();
  });
});
