import { cleanup, render, waitFor } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";

const version = vi.fn();
vi.mock("../../services/AppService", () => ({ AppService: { version: () => version() } }));

import { AboutLine } from "../AboutLine";

describe("AboutLine", () => {
  afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
  });

  it("shows the version", async () => {
    version.mockResolvedValue("1.2.3");
    const { findByText } = render(<AboutLine />);
    expect(await findByText("Dropify 1.2.3")).toBeTruthy();
  });

  it("logs the error and renders nothing when the fetch fails", async () => {
    const error = vi.spyOn(console, "error").mockImplementation(() => {});
    version.mockRejectedValue(new Error("boom"));
    const { container } = render(<AboutLine />);
    await waitFor(() => expect(error).toHaveBeenCalled());
    expect(container.textContent).toBe("");
  });
});
