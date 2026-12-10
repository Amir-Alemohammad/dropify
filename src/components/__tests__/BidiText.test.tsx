import { render } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { BidiText } from "../BidiText";

describe("BidiText", () => {
  it("sets dir=auto on English and Persian rows (AC-001-4)", () => {
    const { getByText } = render(
      <>
        <BidiText text="Sara Vahdat - Nightfall" />
        <BidiText text="سارا وحدت - شبانه" />
      </>,
    );
    expect(getByText("Sara Vahdat - Nightfall").getAttribute("dir")).toBe("auto");
    expect(getByText("سارا وحدت - شبانه").getAttribute("dir")).toBe("auto");
  });

  it("renders a span by default and honours `as`", () => {
    const { getByText } = render(
      <>
        <BidiText text="a" />
        <BidiText text="b" as="h2" />
      </>,
    );
    expect(getByText("a").tagName).toBe("SPAN");
    expect(getByText("b").tagName).toBe("H2");
  });

  it("uses a CSS class, not inline styles, and keeps extra classes", () => {
    const { getByText } = render(<BidiText text="x" className="t-body" />);
    const el = getByText("x");
    expect(el.className).toBe("bidi-text t-body");
    expect(el.getAttribute("style")).toBeNull();
  });
});
