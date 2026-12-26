/**
 * What CSS can't find out about the display by itself. Both go into custom properties, so stylesheets do the rest
 * (docs/design/README.md).
 */

/** The least height a keyboard takes. A smaller difference is rounding. */
const KEYBOARD_MIN_PX = 50;

/**
 * How much the webview enlarges every font size after CSS has worked it out: 2 on Android at 200 % text, whose `min()` and
 * `vw` can't cap a size on their own. It is 1 everywhere else, because iOS enlarges `rem` instead (PLAN-0004, T3 results).
 */
function textScale(): number {
  const probe = document.createElement("span");
  probe.style.fontSize = "100px";
  document.body.append(probe);
  const scale = parseFloat(getComputedStyle(probe).fontSize) / 100;
  probe.remove();
  return scale > 0 ? scale : 1;
}

/** Keeps the screen area (`body` in base.css) above the on-screen keyboard, which shrinks only the visual viewport. */
function followKeyboard(viewport: VisualViewport): () => void {
  const root = document.documentElement;

  function place() {
    // Zooming in makes the visual viewport smaller too, but isn't a keyboard.
    const keyboard = root.clientHeight - viewport.height * viewport.scale;
    if (keyboard < KEYBOARD_MIN_PX || viewport.scale > 1.01) {
      root.style.removeProperty("--viewport-top");
      root.style.removeProperty("--viewport-height");
      return;
    }
    root.style.setProperty("--viewport-top", `${String(viewport.offsetTop)}px`);
    root.style.setProperty("--viewport-height", `${String(viewport.height)}px`);
  }

  function resize() {
    place();
    // The browser brought the field into view before the area got smaller.
    if (document.activeElement instanceof HTMLInputElement) document.activeElement.scrollIntoView({ block: "nearest" });
  }

  place();
  viewport.addEventListener("resize", resize);
  viewport.addEventListener("scroll", place);
  return () => {
    viewport.removeEventListener("resize", resize);
    viewport.removeEventListener("scroll", place);
  };
}

/** Starts both. Android reloads the page when its text size changes, so the scale is read once. Returns how to stop. */
export function followDisplay(): () => void {
  document.documentElement.style.setProperty("--text-scale", String(textScale()));
  return window.visualViewport === null ? () => undefined : followKeyboard(window.visualViewport);
}
