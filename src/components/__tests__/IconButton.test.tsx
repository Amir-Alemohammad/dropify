import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";

import { IconButton } from "../IconButton";

describe("IconButton", () => {
  afterEach(cleanup);

  it("is a button named by its label and renders the icon", () => {
    const { container } = render(<IconButton icon="queue" label="Show queue" />);
    const button = screen.getByRole("button", { name: "Show queue" });
    expect(button.getAttribute("type")).toBe("button");
    expect(button.className).toContain("icon-btn");
    expect(container.querySelector("svg.icon")).not.toBeNull();
  });

  it("calls onClick and passes extra button attributes through", () => {
    const onClick = vi.fn();
    render(<IconButton icon="close" label="Close" onClick={onClick} aria-expanded={true} />);
    const button = screen.getByRole("button", { name: "Close" });
    fireEvent.click(button);
    expect(onClick).toHaveBeenCalledOnce();
    expect(button.getAttribute("aria-expanded")).toBe("true");
  });
});
