import { cleanup, render } from "@testing-library/react";
import { useRef } from "react";
import { afterEach, describe, expect, it } from "vitest";

import { useModalFocus } from "../useModalFocus";

function Dialog() {
  const ref = useRef<HTMLDivElement>(null);
  useModalFocus(ref);
  return (
    <div ref={ref}>
      <button type="button">Inside</button>
    </div>
  );
}

function Page({ open }: { open: boolean }) {
  return (
    <>
      <div role="option" tabIndex={0} aria-selected="false">
        Row
      </div>
      <input type="search" />
      {open && <Dialog />}
    </>
  );
}

describe("useModalFocus: where focus goes when the dialog closes", () => {
  afterEach(cleanup);

  function openFrom(opener: HTMLElement) {
    document.body.append(opener);
    opener.focus();
    const view = render(<Page open />);
    return view;
  }

  it("returns to the opener when it is still on the page", () => {
    const opener = document.createElement("button");
    const view = openFrom(opener);

    view.rerender(<Page open={false} />);

    expect(document.activeElement).toBe(opener);
    opener.remove();
  });

  it("falls back to the list's tabbable row when the opener is gone", () => {
    const opener = document.createElement("button");
    const view = openFrom(opener);
    opener.remove();

    view.rerender(<Page open={false} />);

    expect((document.activeElement as HTMLElement).getAttribute("role")).toBe("option");
  });

  it("falls back to the search box when the list is gone too", () => {
    const opener = document.createElement("button");
    const view = openFrom(opener);
    opener.remove();
    view.rerender(
      <>
        <input type="search" />
        <Dialog />
      </>,
    );

    view.rerender(<input type="search" />);

    expect((document.activeElement as HTMLInputElement).type).toBe("search");
  });
});
