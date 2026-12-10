import { act, cleanup, fireEvent, render, screen, within } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../../services/AppService", () => ({
  AppService: { version: () => Promise.resolve("9.9.9") },
}));

import { useUiStore } from "../../state/useUiStore";
import { AppShell } from "../AppShell";

describe("AppShell layout", () => {
  beforeEach(() => useUiStore.setState({ queueOpen: false }));
  afterEach(cleanup);

  it("renders the sidebar, main view and player bar", () => {
    render(<AppShell />);

    expect(screen.getByRole("navigation")).toBeTruthy();
    expect(screen.getByRole("main")).toBeTruthy();
    expect(screen.getByRole("contentinfo")).toBeTruthy();
  });

  it("shows the brand mark and the word Dropify", () => {
    render(<AppShell />);

    expect(screen.getByTestId("brand-mark").className).toContain("brand-mark");
    expect(screen.getByText("Dropify").className).toContain("brand-name");
  });

  it("hides the queue drawer unless queueOpen", () => {
    render(<AppShell />);
    expect(screen.queryByRole("dialog", { name: "Play queue" })).toBeNull();

    act(() => useUiStore.setState({ queueOpen: true }));
    expect(screen.getByRole("dialog", { name: "Play queue" })).toBeTruthy();
  });

  it("toggles the queue drawer from the player bar and closes it from the drawer", () => {
    render(<AppShell />);

    fireEvent.click(screen.getByRole("button", { name: "Show queue" }));
    expect(useUiStore.getState().queueOpen).toBe(true);

    fireEvent.click(screen.getByRole("button", { name: "Close queue" }));
    expect(useUiStore.getState().queueOpen).toBe(false);
  });

  it("exposes the queue toggle state and the drawer it controls", () => {
    render(<AppShell />);
    const toggle = screen.getByRole("button", { name: "Show queue" });
    expect(toggle.getAttribute("aria-expanded")).toBe("false");
    expect(toggle.getAttribute("aria-controls")).toBe("queue-drawer");

    fireEvent.click(toggle);
    expect(toggle.getAttribute("aria-expanded")).toBe("true");
    const drawer = screen.getByRole("dialog", { name: "Play queue" });
    expect(drawer.id).toBe(toggle.getAttribute("aria-controls"));
  });

  it("gives every icon-only button an accessible name", () => {
    render(<AppShell />);

    for (const button of screen.getAllByRole("button")) {
      expect(button.textContent || button.getAttribute("aria-label")).toBeTruthy();
    }
    const playerBar = within(screen.getByRole("contentinfo"));
    for (const name of ["Previous", "Play", "Next", "Shuffle", "Repeat: off", "Show queue"]) {
      expect(playerBar.getByRole("button", { name })).toBeTruthy();
    }
    expect(screen.getByRole("slider", { name: "Volume" })).toBeTruthy();
    expect(screen.getByRole("searchbox", { name: "Search" })).toBeTruthy();
  });

  it("lists the library sections and the Playlists heading", () => {
    render(<AppShell />);

    for (const label of ["All tracks", "Recently added", "Artists", "Liked", "Needs tags"]) {
      // Each item also shows its count after the label.
      expect(screen.getByRole("button", { name: new RegExp(`^${label}\\s*\\d`) })).toBeTruthy();
    }
    expect(screen.getByText("Playlists")).toBeTruthy();
  });
});
