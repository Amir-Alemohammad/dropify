import { fireEvent, render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";

vi.mock("../../services/TauriBridge", () => ({
  TauriBridge: { assetUrl: (path: string) => `asset://localhost/${encodeURIComponent(path)}` },
}));

import { Cover } from "../Cover";

describe("Cover", () => {
  it("shows the image through the asset url when a path is given", () => {
    const { container } = render(<Cover coverPath="/c/a.jpg" label="Sara Vahdat" size="md" />);
    const img = container.querySelector("img");
    expect(img).not.toBeNull();
    expect(img?.getAttribute("src")).toBe("asset://localhost/%2Fc%2Fa.jpg");
    expect(img?.getAttribute("alt")).toBe("");
    expect(screen.queryByText("SV")).toBeNull();
  });

  it("shows the gradient with initials when there is no path", () => {
    const { container } = render(<Cover label="Sara Vahdat" size="md" />);
    expect(container.querySelector("img")).toBeNull();
    expect(screen.getByText("SV")).toBeTruthy();
    const root = container.firstElementChild as HTMLElement;
    expect(root.style.background).toContain("linear-gradient(135deg");
    expect(root.getAttribute("aria-hidden")).toBe("true");
  });

  it("marks the initials as auto direction text", () => {
    render(<Cover label="سارا وحدت" size="md" />);
    expect(screen.getByText("سو").getAttribute("dir")).toBe("auto");
  });

  it("falls back to the gradient when the image fails to load", () => {
    const { container } = render(<Cover coverPath="/c/missing.jpg" label="Daft Punk" size="lg" />);
    fireEvent.error(container.querySelector("img") as HTMLImageElement);
    expect(container.querySelector("img")).toBeNull();
    expect(screen.getByText("DP")).toBeTruthy();
  });

  it("tries the image again when the path changes", () => {
    const { container, rerender } = render(<Cover coverPath="/a.jpg" label="X Y" size="sm" />);
    fireEvent.error(container.querySelector("img") as HTMLImageElement);
    expect(container.querySelector("img")).toBeNull();
    rerender(<Cover coverPath="/b.jpg" label="X Y" size="sm" />);
    expect(container.querySelector("img")).not.toBeNull();
  });

  it("puts the size on a modifier class", () => {
    const { container } = render(<Cover label="X" size="artist" />);
    expect(container.firstElementChild?.className).toContain("cover--artist");
  });
});
