import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";

import { VIEW_HEADER_LABELS } from "../../constants/labels";
import { ViewHeader } from "../ViewHeader";

describe("ViewHeader search box", () => {
  afterEach(cleanup);

  it("takes its direction from what is typed, so Persian queries run right to left (P6)", () => {
    render(<ViewHeader route="all" subtitle="0 tracks" />);

    const search = screen.getByRole("searchbox", { name: VIEW_HEADER_LABELS.search });
    expect(search.getAttribute("dir")).toBe("auto");
  });
});
