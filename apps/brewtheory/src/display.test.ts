import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { followDisplay } from "./display";

/** jsdom has no visual viewport. */
class FakeViewport extends EventTarget {
  height = 640;
  offsetTop = 0;
  scale = 1;
  change(type: "resize" | "scroll", to: Partial<Pick<FakeViewport, "height" | "offsetTop" | "scale">>) {
    Object.assign(this, to);
    this.dispatchEvent(new Event(type));
  }
}

const property = (name: string) => document.documentElement.style.getPropertyValue(name);
let viewport: FakeViewport;
let stop: () => void = () => undefined;

beforeEach(() => {
  viewport = new FakeViewport();
  vi.stubGlobal("visualViewport", viewport);
  vi.spyOn(document.documentElement, "clientHeight", "get").mockReturnValue(640);
});

afterEach(() => {
  stop();
  vi.unstubAllGlobals();
  vi.restoreAllMocks();
  document.documentElement.removeAttribute("style");
  document.body.replaceChildren();
});

describe("the screen area", () => {
  it("follows the visual viewport while the keyboard is open", () => {
    stop = followDisplay();
    expect(property("--viewport-height")).toBe("");

    viewport.change("resize", { height: 385 });
    expect(property("--viewport-height")).toBe("385px");
    expect(property("--viewport-top")).toBe("0px");
    viewport.change("scroll", { offsetTop: 120 });
    expect(property("--viewport-top")).toBe("120px");

    viewport.change("resize", { height: 640, offsetTop: 0 });
    expect(property("--viewport-height")).toBe("");
    expect(property("--viewport-top")).toBe("");
  });

  it("brings the focused field back into view", () => {
    const field = document.createElement("input");
    const scrollIntoView = vi.fn();
    field.scrollIntoView = scrollIntoView;
    document.body.append(field);
    stop = followDisplay();
    viewport.change("resize", { height: 385 });
    expect(scrollIntoView).not.toHaveBeenCalled();
    // When it gets focus, and when the area gets smaller.
    field.focus();
    expect(scrollIntoView).toHaveBeenCalledExactlyOnceWith({ block: "nearest" });
    viewport.change("resize", { height: 344 });
    expect(scrollIntoView).toHaveBeenCalledTimes(2);
  });

  it("stays as it is when the brewer zooms in", () => {
    stop = followDisplay();
    viewport.change("resize", { height: 320, scale: 2 });
    expect(property("--viewport-height")).toBe("");
  });

  it("stops when asked", () => {
    followDisplay()();
    viewport.change("resize", { height: 385 });
    expect(property("--viewport-height")).toBe("");
  });
});

describe("the text scale", () => {
  it("is 1 where the webview leaves font sizes alone", () => {
    stop = followDisplay();
    expect(property("--text-scale")).toBe("1");
    expect(document.body).toBeEmptyDOMElement();
  });

  it("is how much Android enlarges every font size", () => {
    vi.spyOn(window, "getComputedStyle").mockReturnValue({ fontSize: "200px" } as CSSStyleDeclaration);
    stop = followDisplay();
    expect(property("--text-scale")).toBe("2");
  });
});
