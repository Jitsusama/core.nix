// What the page's script reads of the page itself: each part it is written
// with, found once and held to its kind, and the window as the web is laid
// out in it.

import type { Frame } from "./layout.ts";

/** A window narrower than this is a phone's: its marks smaller, its names fewer. */
const PHONE_UNDER = 640;

/** The element matching `selector`, of the kind the page is written with. */
function element<T extends Element>(selector: string, kind: new () => T): T {
  const found = document.querySelector(selector);
  if (!(found instanceof kind)) {
    throw new Error(`the page has no ${selector}, which the map is drawn in`);
  }
  return found;
}

/**
 * The window as the web is laid out in it: the page's own width, which a
 * scrollbar's kept gutter makes narrower than the window's, its height, and
 * where the head's words start and end.
 */
function frameOf(): Frame {
  const title = element("#title", HTMLHeadingElement).getBoundingClientRect();
  const purpose = element(".purpose", HTMLParagraphElement).getBoundingClientRect();
  const width = element(".page", HTMLDivElement).clientWidth;
  return {
    width,
    height: document.documentElement.clientHeight,
    phone: width < PHONE_UNDER,
    words: {
      left: title.left,
      right: Math.max(title.right, purpose.right),
      bottom: purpose.bottom,
    },
  };
}

/** Whether the reader asks for less motion, so nothing glides. */
function still(): boolean {
  return globalThis.matchMedia("(prefers-reduced-motion: reduce)").matches;
}

export { element, frameOf, still };
