// @vitest-environment happy-dom
import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";

vi.mock("../../services/AppService", () => ({
  AppService: { version: () => Promise.resolve("9.9.9") },
}));

import { AppShell } from "../AppShell";

describe("AppShell", () => {
  afterEach(cleanup);

  it("renders the sidebar, main and player bar regions", () => {
    render(<AppShell />);

    expect(screen.getByRole("navigation")).toBeTruthy();
    expect(screen.getByRole("main")).toBeTruthy();
    expect(screen.getByRole("contentinfo")).toBeTruthy();
  });

  it("shows the app version in the sidebar", async () => {
    render(<AppShell />);

    expect(await screen.findByText("Dropify 9.9.9")).toBeTruthy();
  });
});
