/**
 * The layout problems on the page as it is now (SPEC-0002 AC-19 to AC-23, AC-28). The browser tests and the native smoke test
 * (tools/native-smoke) send this function to the page, so it can't use anything outside it.
 */
export function layoutProblems(): string[] {
  const MIN_TARGET = 48;
  const MIN_GAP = 8;
  const MIN_CONTROL_TEXT = 16;
  const MIN_TEXT = 14;
  /** Layout works in fractions of a pixel. */
  const ROUNDING = 0.1;
  // A region takes focus only so that the keyboard can scroll it. Pressing it does nothing.
  const CONTROLS =
    "a[href], button, input:not([type=hidden]), select, summary, textarea, [role=button], [role=link], [tabindex]:not([tabindex^='-'], [role=region])";

  interface Box {
    left: number;
    top: number;
    right: number;
    bottom: number;
  }

  const problems: string[] = [];
  const px = (value: number) => `${String(Math.round(value * 10) / 10)} px`;
  const quote = (text: string) => `"${text.trim().replace(/\s+/g, " ").slice(0, 40)}"`;
  const describe = (element: Element) =>
    `${element.tagName.toLowerCase()} ${quote(element.getAttribute("aria-label") ?? (element.textContent || element.id))}`;

  // Nothing outside an open modal sheet can be used.
  const area = [...document.querySelectorAll("dialog:modal")].at(-1) ?? document.body;
  // Further down, text passes under a plate that sticks to the top. Here nothing may cover anything.
  // The same goes for a sheet's body and its header.
  for (const element of [area, ...area.querySelectorAll("*")]) element.scrollTop = 0;
  // Text for screen readers only is clipped to nothing on purpose.
  const clipped = (element: Element | null): boolean =>
    element !== null && (getComputedStyle(element).clipPath === "inset(50%)" || clipped(element.parentElement));
  const visible = (element: Element) =>
    element.checkVisibility({ visibilityProperty: true }) && element.getClientRects().length > 0 && !clipped(element);

  // Targets. Pressing a label presses the control inside it.
  const targets = new Set(
    [...area.querySelectorAll(CONTROLS)].filter(visible).map((control) => control.closest("label") ?? control),
  );
  const boxes = [...targets].map((element) => ({ element, box: element.getBoundingClientRect() }));
  boxes.forEach(({ element, box }, index) => {
    if (Math.min(box.width, box.height) < MIN_TARGET - ROUNDING) {
      problems.push(`target too small: ${describe(element)} is ${px(box.width)} × ${px(box.height)}`);
    }
    for (const other of boxes.slice(index + 1)) {
      const across = Math.max(other.box.left - box.right, box.left - other.box.right, 0);
      const down = Math.max(other.box.top - box.bottom, box.top - other.box.bottom, 0);
      const gap = Math.hypot(across, down);
      if (gap < MIN_GAP - ROUNDING) {
        problems.push(`targets too close: ${describe(element)} and ${describe(other.element)} are ${px(gap)} apart`);
      }
    }
  });

  // Sideways scrolling, of the page or of a part of it.
  for (const element of [document.documentElement, area, ...area.querySelectorAll("*")]) {
    const scrolls = element === document.documentElement || /auto|scroll/.test(getComputedStyle(element).overflowX);
    if (scrolls && element.scrollWidth > element.clientWidth) {
      problems.push(
        `scrolls sideways: ${element.tagName.toLowerCase()} by ${px(element.scrollWidth - element.clientWidth)}`,
      );
    }
  }

  // Text sizes.
  const fontSize = (element: Element) => parseFloat(getComputedStyle(element).fontSize);
  if (fontSize(document.body) < MIN_CONTROL_TEXT) {
    problems.push(`text too small: the page's default is ${px(fontSize(document.body))}`);
  }
  for (const control of area.querySelectorAll("input, select, textarea")) {
    if (visible(control) && fontSize(control) < MIN_CONTROL_TEXT) {
      problems.push(`text too small: ${describe(control)} has ${px(fontSize(control))}`);
    }
  }

  // Text on the page, line by line.
  const lines: { node: Node; text: string; box: Box }[] = [];
  const walker = document.createTreeWalker(area, NodeFilter.SHOW_TEXT);
  for (let node = walker.nextNode(); node !== null; node = walker.nextNode()) {
    const text = node.textContent ?? "";
    const parent = node.parentElement;
    if (parent === null || text.trim() === "" || !visible(parent)) continue;
    const size = fontSize(parent);
    const least = parent.closest("button") === null ? MIN_TEXT : MIN_CONTROL_TEXT;
    if (size < least) problems.push(`text too small: ${quote(text)} has ${px(size)}`);

    const range = document.createRange();
    range.selectNodeContents(node);
    for (const { left, right, top, bottom, width } of range.getClientRects()) {
      if (width === 0) continue;
      // A line's box includes space above and below the letters, which may overlap another line's. Keep the letters.
      const middle = (top + bottom) / 2;
      lines.push({ node, text, box: { left, right, top: middle - size * 0.35, bottom: middle + size * 0.35 } });
    }
  }

  // Text that is cut off, or that sticks out of its control.
  const cutOff = new Set<string>();
  for (const { node, text, box } of lines) {
    // What can be scrolled into view isn't cut off by anything further out.
    let [checkAcross, checkDown] = [true, true];
    for (let element = node.parentElement; element !== null && element !== area; element = element.parentElement) {
      const { overflowX, overflowY } = getComputedStyle(element);
      if (/auto|scroll/.test(overflowX)) checkAcross = false;
      if (/auto|scroll/.test(overflowY)) checkDown = false;
      const isTarget = targets.has(element);
      const outer = element.getBoundingClientRect();
      const across =
        (isTarget || overflowX !== "visible") && (box.left < outer.left - 1 || box.right > outer.right + 1);
      const down = (isTarget || overflowY !== "visible") && (box.top < outer.top - 1 || box.bottom > outer.bottom + 1);
      if ((checkAcross && across) || (checkDown && down))
        cutOff.add(`text cut off: ${quote(text)} by ${describe(element)}`);
    }
    if (checkAcross && (box.left < -1 || box.right > document.documentElement.clientWidth + 1)) {
      cutOff.add(`text cut off: ${quote(text)} by the edge of the screen`);
    }
  }
  for (const input of area.querySelectorAll("input:not([type=radio], [type=checkbox])")) {
    const { paddingTop, paddingBottom } = getComputedStyle(input);
    const room = input.clientHeight - parseFloat(paddingTop) - parseFloat(paddingBottom);
    if (visible(input) && room < fontSize(input)) cutOff.add(`text cut off: in ${describe(input)}`);
  }
  problems.push(...cutOff);

  // Text on top of other text.
  const overlaps = new Set<string>();
  lines.forEach(({ node, text, box }, index) => {
    for (const other of lines.slice(index + 1)) {
      const across = Math.min(box.right, other.box.right) - Math.max(box.left, other.box.left);
      const down = Math.min(box.bottom, other.box.bottom) - Math.max(box.top, other.box.top);
      if (other.node !== node && across > 1 && down > 1) {
        overlaps.add(`text overlaps: ${quote(text)} and ${quote(other.text)}`);
      }
    }
  });
  problems.push(...overlaps);

  // Controls that no scrolling brings out from under something else, or into view at all.
  const canPress = (element: Element) => {
    // Script can scroll what the brewer can't.
    for (let outer = element.parentElement; outer !== null; outer = outer.parentElement) {
      if (/hidden|clip/.test(getComputedStyle(outer).overflowY)) outer.scrollTop = 0;
    }
    const { left, top, width, height } = element.getBoundingClientRect();
    return element.contains(document.elementFromPoint(left + width / 2, top + height / 2));
  };
  for (const element of targets) {
    const isReachable = (["end", "center", "start"] as const).some((block) => {
      element.scrollIntoView({ block, behavior: "instant" });
      return canPress(element);
    });
    if (!isReachable) problems.push(`can't be reached: ${describe(element)}`);
  }
  return problems;
}
