import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";

import { BrandMark } from "../BrandMark";

describe("BrandMark", () => {
  afterEach(cleanup);

  it("renders a decorative tile with the glyph drawn as inline svg", () => {
    render(<BrandMark />);

    const mark = screen.getByTestId("brand-mark");
    expect(mark.getAttribute("aria-hidden")).toBe("true");
    expect(mark.querySelectorAll("svg path").length).toBe(2);
    expect(mark.querySelectorAll("svg rect").length).toBe(1);
  });
});
