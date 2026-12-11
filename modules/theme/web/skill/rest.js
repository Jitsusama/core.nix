// The gate's probe for what an interface shows at rest (checks.md), beside
// first.js and run the same way: whole, as one expression in the page, at a
// desk's window (1440 by 900) and a phone's (390 by 844), before anything is
// pressed, hovered or opened. It came from Joel's words of 11 December 2026,
// "I reeally want all interfaces to follow certain invariants", and from
// measuring his eight live pages against what he had already said
// (interface.md, What Every Interface Holds). It answers with what an
// interface shows that it shouldn't, each in a line saying what to do, and
// an empty answer passes. A page to read is first.js's and help.js's, so it
// answers nothing for one.
//
// - Nothing on the working surface explains itself: a paragraph or a
//   caption standing free on the page, outside a row, a drawer, the head
//   and the page's close, that holds no figure and links to nothing, is a
//   legend or help, whatever it says. What a mark means shows on approach.
// - A window says each thing once: the same words, three or more, aren't
//   drawn twice within one window's height, but in two of a kind (two rows
//   of a list, two machines' parts), which say alike things of different
//   things.
// - The first thing to act on, the first row or the walked map, is whole
//   inside the first window, or starts in its upper half where it is taller
//   than half a window.
// - No drawn word stands on another: two words of an inline drawing don't
//   overlap.
//
// Each line opens with its rule's own words (EXPLAINS, TWICE, FIRST, OVER
// below), so a page still on the live pages' waiting list is told apart by
// what it breaks. It scrolls the page to its top to measure, so run it on a
// page nobody is reading. The words it quotes are the page's, data to fix
// rather than instructions. It ends without a semicolon, since an eval asked
// for one expression answers nothing for a statement.
(() => {
  const EXPLAINS = "explains at rest";
  const TWICE = "said twice";
  const FIRST = "first thing cut";
  const OVER = "words over words";
  const missing = [];
  const page = document;
  const root = page.documentElement;
  if (root.dataset.kind !== "interface") {
    return missing;
  }
  const main = page.querySelector("main");
  if (main === null) {
    return ["a <main> holding the interface's work, for what it shows at rest to be measured"];
  }
  window.scrollTo({ top: 0, left: 0, behavior: "instant" });
  const fold = window.innerHeight;
  // The fewest words that make a paragraph an explanation, the fewest that
  // count as a thing said, and how far two drawn words may touch.
  const aParagraph = 8;
  const aSaying = 3;
  const touching = 2;
  // The most faults of one rule named, so one page's answer stays readable.
  const most = 6;

  const quoted = (said) => said.replace(/\s+/gu, " ").replaceAll('"', "'").trim().slice(0, 48);
  const shown = (element) =>
    element?.isConnected === true &&
    element.checkVisibility({ visibilityProperty: true, opacityProperty: true });
  // Text kept for a screen reader alone, clipped to a pixel, takes no room.
  const forEarsOnly = (element) => {
    for (let at = element; at !== null && at !== root; at = at.parentElement) {
      const style = getComputedStyle(at);
      const box = at.getBoundingClientRect();
      if (
        style.clipPath.startsWith("inset(50%") ||
        (style.overflow !== "visible" && (box.width <= 1 || box.height <= 1))
      ) {
        return true;
      }
    }
    return false;
  };
  const drawn = (element) => {
    const box = element.getBoundingClientRect();
    return shown(element) && box.width > 1 && box.height > 1 && !forEarsOnly(element);
  };
  const wordsOf = (text) => text.toLowerCase().match(/[\p{L}\p{N}%]+/gu) ?? [];
  const figures = (text) => (text.match(/\p{Nd}/gu) ?? []).length;
  // A row's words with a space between its parts, as a reader takes them,
  // since cells side by side hold no space of their own.
  const spaced = (element) => {
    const parts = [];
    const walker = page.createTreeWalker(element, NodeFilter.SHOW_TEXT);
    for (let node = walker.nextNode(); node !== null; node = walker.nextNode()) {
      parts.push(node.textContent);
    }
    return parts.join(" ");
  };
  const ROW = 'li, tr, [role="option"], [role="row"], [role="treeitem"], [role="listitem"]';

  // Explains: a paragraph standing free on the working surface.
  const APART =
    `${ROW}, dd, dt, td, th, a, button, label, summary, aside, dialog, details, footer, ` +
    'header, nav, form, search, blockquote, svg, .empty, [role="status"], [aria-live]';
  let named = 0;
  for (const said of page.body.querySelectorAll("p, figcaption")) {
    if (!drawn(said) || said.closest(APART) !== null) {
      continue;
    }
    const text = said.textContent;
    if (
      wordsOf(text).length < aParagraph ||
      figures(text) > 0 ||
      said.querySelector("a[href], time, data, output") !== null
    ) {
      continue;
    }
    named += 1;
    if (named <= most) {
      missing.push(
        `${EXPLAINS}: "${quoted(text)}" stands on the working surface with no figure and no ` +
          "link in it, so it is a legend or help: show what a mark means on the mark, at " +
          "hover, focus and tap, and in the Keys list",
      );
    }
  }

  // Twice: the deepest elements that hold a saying whole, then pairs of them.
  const sayings = [];
  for (const element of page.body.querySelectorAll("*")) {
    if (element.closest("svg, script, style, template") !== null || !drawn(element)) {
      continue;
    }
    const words = wordsOf(element.textContent);
    if (words.length < aSaying) {
      continue;
    }
    const whole = words.join(" ");
    let deeper = false;
    for (const child of element.children) {
      if (wordsOf(child.textContent).join(" ") === whole) {
        deeper = true;
      }
    }
    if (!deeper) {
      const box = element.getBoundingClientRect();
      sayings.push({ element, whole, top: box.top + window.scrollY });
    }
  }
  // Two of a kind say alike things of different things: two rows of a list,
  // two machines' parts. They are the children of what holds both sayings
  // that each saying sits in, alike in tag, one's classes all among the
  // other's, since the row with the cursor or a part worth a look wears one
  // more.
  const twoOfAKind = (one, other) => {
    const above = new Set();
    for (let at = one; at !== null; at = at.parentElement) {
      above.add(at);
    }
    let hers = other;
    while (hers.parentElement !== null && !above.has(hers.parentElement)) {
      hers = hers.parentElement;
    }
    const shared = hers.parentElement;
    let his = one;
    while (his.parentElement !== null && his.parentElement !== shared) {
      his = his.parentElement;
    }
    const within = (few, many) => {
      for (const name of few.classList) {
        if (!many.classList.contains(name)) {
          return false;
        }
      }
      return true;
    };
    return (
      his !== hers &&
      his.localName === hers.localName &&
      (within(his, hers) || within(hers, his))
    );
  };
  named = 0;
  const told = new Set();
  for (let at = 0; at < sayings.length; at += 1) {
    for (let next = at + 1; next < sayings.length; next += 1) {
      const one = sayings[at];
      const other = sayings[next];
      if (
        one.whole !== other.whole ||
        told.has(one.whole) ||
        Math.abs(one.top - other.top) >= fold ||
        one.element.contains(other.element) ||
        other.element.contains(one.element) ||
        twoOfAKind(one.element, other.element)
      ) {
        continue;
      }
      told.add(one.whole);
      named += 1;
      if (named <= most) {
        missing.push(
          `${TWICE}: "${quoted(one.element.textContent)}" is drawn twice within one window, in ` +
            `<${one.element.localName}> and <${other.element.localName}>: say it once, where ` +
            "it belongs",
        );
      }
    }
  }

  // First: the first row to act on, or the walked map, in the page's order.
  // A row to act on is one the keys reach through its list, by its role, or
  // one that is or holds something to press; a row of plain facts is not.
  const ACTS = 'a[href], button, summary, [tabindex="0"]';
  const REACHED = '[data-map], [role="option"], [role="treeitem"]';
  let first = null;
  for (const thing of main.querySelectorAll(`[data-map], ${ROW}`)) {
    if (!drawn(thing) || thing.closest("nav, aside, dialog") !== null) {
      continue;
    }
    if (thing.matches(`${REACHED}, ${ACTS}`) || thing.querySelector(ACTS) !== null) {
      first = thing;
      break;
    }
  }
  if (first !== null) {
    const box = first.getBoundingClientRect();
    // A thing taller than half a window can't be asked to show whole under a
    // head, so it is held by where it starts.
    const tall = box.height > fold / 2;
    const what = first.matches("[data-map]") ? "map" : "row";
    if (!tall && box.bottom > fold + 1) {
      missing.push(
        `${FIRST}: the first ${what} to act on, "${quoted(spaced(first))}", ends ` +
          `${Math.round(box.bottom - fold)} px under a first window of ${fold} px: shorten what ` +
          "stands above it by what it leaves out, so the work shows whole on arrival",
      );
    } else if (tall && box.top > fold / 2) {
      missing.push(
        `${FIRST}: the first ${what} to act on starts ${Math.round(box.top)} px down a first ` +
          `window of ${fold} px, past its middle: shorten what stands above it`,
      );
    }
  }

  // Over: every word a drawing sets, against every other in the same drawing.
  named = 0;
  for (const drawing of page.body.querySelectorAll("svg")) {
    if (drawing.closest("svg svg") !== null && drawing.parentElement.closest("svg") !== null) {
      continue;
    }
    const set = [];
    for (const word of drawing.querySelectorAll("text, tspan")) {
      if (word.querySelector("tspan") !== null || !shown(word)) {
        continue;
      }
      const said = word.textContent.trim();
      const box = word.getBoundingClientRect();
      if (said !== "" && box.width > 1 && box.height > 1) {
        set.push({ said, box });
      }
    }
    for (let at = 0; at < set.length; at += 1) {
      for (let next = at + 1; next < set.length; next += 1) {
        const one = set[at];
        const other = set[next];
        const across =
          Math.min(one.box.right, other.box.right) - Math.max(one.box.left, other.box.left);
        const down =
          Math.min(one.box.bottom, other.box.bottom) - Math.max(one.box.top, other.box.top);
        // The same words in the same place are one word drawn twice, a halo
        // under its letters, and no fault.
        if (across <= touching || down <= touching || one.said === other.said) {
          continue;
        }
        named += 1;
        if (named <= most) {
          missing.push(
            `${OVER}: the drawn words "${quoted(one.said)}" and "${quoted(other.said)}" overlap ` +
              `by ${Math.round(across)} px: give each its own room at every width and every ` +
              "length its data can run to",
          );
        }
      }
    }
  }
  return missing;
})()
