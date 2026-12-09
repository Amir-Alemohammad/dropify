import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

// Mocked at the Tauri boundary, so TagService, TagEditBuilder and TauriBridge all run for real.
vi.mock("@tauri-apps/api/core", () => ({
  invoke: vi.fn(),
  convertFileSrc: (path: string) => path,
}));
vi.mock("@tauri-apps/api/event", () => ({ listen: vi.fn() }));

import { invoke } from "@tauri-apps/api/core";

import { IDLE_PLAYER_STATE } from "../../constants/player";
import { CONTEXT_MENU_LABELS, TAG_EDITOR_LABELS, TRACK_ROW_LABELS } from "../../constants/labels";
import { makeTrack } from "../../services/library/__tests__/trackFixture";
import { Selection } from "../../services/library/Selection";
import { usePlayerStore } from "../../state/usePlayerStore";
import { useTrackDialogStore } from "../../state/useTrackDialogStore";
import { useSelectionStore } from "../../state/useSelectionStore";
import type { TrackDetails } from "../../types/generated/TrackDetails";
import { useLibraryStore } from "../../state/useLibraryStore";
import { useUiStore } from "../../state/useUiStore";
import { TracksView } from "../../views/TracksView";
import { TrackDialogHost } from "../TrackDialogHost";
import { TrackList } from "../TrackList";

const READ_ONLY_MESSAGE =
  "Couldn't save into the file: it is read-only. Your change is saved in Dropify.";

const tracks = [makeTrack(1), makeTrack(2), makeTrack(3)];

const detailsOf = (id: number): TrackDetails => ({
  track: makeTrack(id),
  abs_path: `/music/t${id}.mp3`,
  size: 10,
  bitrate: null,
  tag_title: `Title ${id}`,
  tag_artist: `Artist ${id}`,
  guessed_title: null,
  guessed_artist: null,
  override_title: null,
  override_artist: null,
});

/** Answers the core commands the editor uses; `save` decides how save_tag_edit ends. */
function stubCore(save: () => Promise<unknown>) {
  vi.mocked(invoke).mockImplementation((command, args) => {
    if (command === "get_track_details") {
      return Promise.resolve(detailsOf((args as { id: number }).id));
    }
    if (command === "save_tag_edit") {
      return save();
    }
    return Promise.reject(new Error(`unexpected command ${command}`));
  });
}

/** Opens Edit tags for the second row the way the owner does, then types a new title and artist. */
async function editSecondTrack(openWith: "more" | "rightClick") {
  render(
    <>
      <TrackList tracks={tracks} onPlay={vi.fn()} onOpenArtist={vi.fn()} />
      <TrackDialogHost />
    </>,
  );
  if (openWith === "more") {
    fireEvent.click(screen.getAllByRole("button", { name: TRACK_ROW_LABELS.more })[1]);
  } else {
    fireEvent.contextMenu(screen.getAllByRole("option")[1]);
  }
  fireEvent.click(screen.getByRole("menuitem", { name: CONTEXT_MENU_LABELS.editTags }));
  const title = await screen.findByDisplayValue("Title 2");
  fireEvent.change(title, { target: { value: "New title" } });
  fireEvent.change(screen.getByDisplayValue("Artist 2"), { target: { value: "New artist" } });
}

const save = () => fireEvent.click(screen.getByRole("button", { name: TAG_EDITOR_LABELS.save }));

const saveCalls = () =>
  vi.mocked(invoke).mock.calls.filter(([command]) => command === "save_tag_edit");

describe("Edit tags from the track menu, through to the core command", () => {
  beforeEach(() => {
    vi.resetAllMocks();
    usePlayerStore.setState({ player: IDLE_PLAYER_STATE });
    useSelectionStore.setState({ selection: Selection.empty() });
    useTrackDialogStore.setState({ dialog: null });
  });
  afterEach(() => cleanup());

  it("sends save_tag_edit with the snake_case TagEdit the Rust command reads, then closes", async () => {
    stubCore(() => Promise.resolve(makeTrack(2, { title: "New title" })));
    await editSecondTrack("more");

    save();

    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
    expect(invoke).toHaveBeenCalledWith("get_track_details", { id: 2 });
    expect(saveCalls()).toEqual([
      [
        "save_tag_edit",
        {
          edit: {
            track_id: 2,
            title: "New title",
            artist: "New artist",
            write_to_file: false,
            file_title: null,
            file_artist: null,
          },
        },
      ],
    ]);
  });

  it("sends the displayed values for the file write when the box is ticked", async () => {
    stubCore(() => Promise.resolve(makeTrack(2, { title: "New title" })));
    await editSecondTrack("rightClick");

    fireEvent.click(screen.getByRole("checkbox", { name: TAG_EDITOR_LABELS.writeToFile }));
    save();

    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
    expect(saveCalls()[0][1]).toEqual({
      edit: {
        track_id: 2,
        title: "New title",
        artist: "New artist",
        write_to_file: true,
        file_title: "New title",
        file_artist: "New artist",
      },
    });
  });

  it("shows the core's read-only error and stays open", async () => {
    stubCore(() => Promise.reject({ code: "tag_write", message: READ_ONLY_MESSAGE }));
    await editSecondTrack("more");

    fireEvent.click(screen.getByRole("checkbox", { name: TAG_EDITOR_LABELS.writeToFile }));
    save();

    expect((await screen.findByRole("alert")).textContent).toBe(READ_ONLY_MESSAGE);
    expect(screen.getByRole("dialog")).toBeTruthy();
  });

  it("shows a rejected invoke (such as bad command arguments) instead of swallowing it", async () => {
    const tauriArgError =
      "invalid args `edit` for command `save_tag_edit`: missing field `track_id`";
    stubCore(() => Promise.reject(tauriArgError));
    await editSecondTrack("more");

    save();

    expect((await screen.findByRole("alert")).textContent).toBe(tauriArgError);
    expect(screen.getByRole("dialog")).toBeTruthy();
  });
});

describe("Edit tags in a view that the edit empties (I1)", () => {
  beforeEach(() => {
    vi.resetAllMocks();
    usePlayerStore.setState({ player: IDLE_PLAYER_STATE });
    useSelectionStore.setState({ selection: Selection.empty() });
    useTrackDialogStore.setState({ dialog: null });
    const lastNeedingTags = makeTrack(2, { needs_tags: true });
    useLibraryStore.setState({ tracksById: { 2: lastNeedingTags }, order: [2] });
    useUiStore.setState({ view: "needsTags", artist: null, query: "", sorts: {} });
  });
  afterEach(() => cleanup());

  it("keeps the dialog open with the error when the file write fails after the view emptied", async () => {
    stubCore(() => {
      // The core publishes library:changed first, then returns the write error.
      useLibraryStore
        .getState()
        .applyChange({ changed: [makeTrack(2, { needs_tags: false })], removed: [] });
      return Promise.reject({ code: "tag_write", message: READ_ONLY_MESSAGE });
    });
    render(<TracksView view="needsTags" />);
    fireEvent.click(screen.getAllByRole("button", { name: TRACK_ROW_LABELS.more })[0]);
    fireEvent.click(screen.getByRole("menuitem", { name: CONTEXT_MENU_LABELS.editTags }));
    fireEvent.change(await screen.findByDisplayValue("Title 2"), { target: { value: "Fixed" } });
    fireEvent.click(screen.getByRole("checkbox", { name: TAG_EDITOR_LABELS.writeToFile }));

    save();

    expect((await screen.findByRole("alert")).textContent).toBe(READ_ONLY_MESSAGE);
    expect(screen.queryByRole("listbox")).toBeNull();
    expect(screen.getByRole("dialog")).toBeTruthy();
  });
});
