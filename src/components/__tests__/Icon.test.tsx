import { render } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { ICON_NAMES } from "../../constants/icons";
import { Icon } from "../Icon";

describe("Icon", () => {
  it.each(ICON_NAMES)("renders a path for %s", (name) => {
    const { container } = render(<Icon name={name} />);
    expect(container.querySelector("svg path")?.getAttribute("d")).toBeTruthy();
  });

  it("covers the 22 icons of FR-001-6 plus Rescan's refresh arrow and the settings gear", () => {
    expect(ICON_NAMES).toHaveLength(24);
  });

  it("is decorative without a label", () => {
    const { container } = render(<Icon name="play" />);
    const svg = container.querySelector("svg")!;
    expect(svg.getAttribute("aria-hidden")).toBe("true");
    expect(svg.hasAttribute("role")).toBe(false);
  });

  it("exposes role and name with a label", () => {
    const { getByRole } = render(<Icon name="play" label="Play" />);
    const svg = getByRole("img");
    expect(svg.getAttribute("aria-label")).toBe("Play");
    expect(svg.hasAttribute("aria-hidden")).toBe(false);
  });

  it("does not shrink in flex rows and is not focusable", () => {
    const { container } = render(<Icon name="play" />);
    const svg = container.querySelector("svg")!;
    expect(svg.getAttribute("class")).toBe("icon");
    expect(svg.getAttribute("focusable")).toBe("false");
    expect(svg.getAttribute("width")).toBe("18");
  });

  it("uses the 1.8 line style and size prop", () => {
    const { container } = render(<Icon name="plus" size={24} />);
    const svg = container.querySelector("svg")!;
    expect(svg.getAttribute("stroke-width")).toBe("1.8");
    expect(svg.getAttribute("stroke")).toBe("currentColor");
    expect(svg.getAttribute("fill")).toBe("none");
    expect(svg.getAttribute("width")).toBe("24");
  });
});
