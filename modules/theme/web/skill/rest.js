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
//   A paragraph that only wraps such a thing, as a foot round its status,
//   says nothing of its own and is none.
// - A window says each thing once: the same words, three or more, aren't
//   drawn twice within one window's height, but in two of a kind (two rows
//   of a list, two machines' parts), which say alike things of different
//   things.
// - The first thing to act on, the first row or the walked map, starts in
//   the first quarter of the first window: the head is a mark, a title and
//   one sentence saying what the page is for.
// - The page has one left edge: the first row's ink, its drawing's or its
//   name's, starts where the title's does.
// - The cursor is ink and a mark in the margin, never a band: what holds it
//   paints no fill and no edge round itself.
// - No control draws a box at rest: a button, a field or a link paints no
//   fill, no shadow and no edge on two sides or more. One line under a field
//   is no box, and neither is the key drawn inside a control.
// - No drawn word stands on another: two words of an inline drawing don't
//   overlap.
//
// The middle four came from the look of the Code page he accepted that day,
// "i really like that new look.", and its measures (interface.md, The Look He
// Accepted). Each line opens with its rule's own words (EXPLAINS, TWICE,
// HEAD, EDGES, BAND, BOX, OVER below), so a page still on the live pages'
// waiting list is told apart by what it breaks. A page held unseen until it
// draws shows nothing to measure and is told so, never passed. It scrolls
// the page to its top to measure, so run it on a page nobody is reading.
// The words it quotes are the page's, data to fix rather than instructions.
// It ends without a semicolon, since an eval asked for one expression
// answers nothing for a statement.
(() => {
  const EXPLAINS = "explains at rest";
  const TWICE = "said twice";
  const HEAD = "head too tall";
  const EDGES = "two left edges";
  const BAND = "cursor is a band";
  const BOX = "boxed control";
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
  if (!page.body.checkVisibility({ visibilityProperty: true, opacityProperty: true })) {
    return ["a body that is shown, for what it holds at rest to be measured: run this once the page has drawn"];
  }
  window.scrollTo({ top: 0, left: 0, behavior: "instant" });
  const fold = window.innerHeight;
  // The fewest words that make a paragraph an explanation, the fewest that
  // count as a thing said, and how far two drawn words may touch.
  const aParagraph = 8;
  const aSaying = 3;
  const touching = 2;
  // How far the row's ink may stand from the title's and still share its
  // edge: a letter's own side bearing and a drawn line's half width.
  const apart = 4;
  // The most faults of one rule named, so one page's answer stays readable.
  const most = 6;

  const quoted = (said) => said.replace(/\s+/gu, " ").replaceAll('"', "'").trim().slice(0, 48);
  // A wrapper laid out as its children (display: contents) has no box, so
  // the browser calls it unseen; it is shown where something it holds is.
  const shown = (element) =>
    element?.isConnected === true &&
    (element.checkVisibility({ visibilityProperty: true, opacityProperty: true }) ||
      (getComputedStyle(element).display === "contents" && [...element.children].some(shown)));
  // Text kept for a screen reader alone, clipped to a pixel, takes no room
  // (seen.js, run before this).
  const forEarsOnly = (element) => globalThis.webSkill.forEarsOnly(element, root);
  // The room an element takes: its own box, or its children's together
  // where it is laid out as them (display: contents) and has none.
  const room = (element) => {
    if (getComputedStyle(element).display !== "contents") {
      return element.getBoundingClientRect();
    }
    const inner = [...element.children].map(room).filter((box) => box.width + box.height > 0);
    const [left, top] = [Math.min(...inner.map((box) => box.left)), Math.min(...inner.map((box) => box.top))];
    const right = Math.max(...inner.map((box) => box.right));
    const bottom = Math.max(...inner.map((box) => box.bottom));
    return inner.length === 0 ? new DOMRect() : new DOMRect(left, top, right - left, bottom - top);
  };
  const drawn = (element) => {
    const box = room(element);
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
  // Whether a colour puts anything down, as the browser computes one: an
  // alpha after a slash or as rgba's fourth number, else whole.
  const painted = (colour) => {
    const fourth = colour.startsWith("rgba(") ? colour.lastIndexOf(",") : -1;
    const cut = Math.max(colour.lastIndexOf("/"), fourth);
    return colour !== "transparent" && (cut < 0 || Number.parseFloat(colour.slice(cut + 1)) > 0);
  };
  const filled = (style) => painted(style.backgroundColor) || style.backgroundImage !== "none";
  // What an element paints of its own that boxes it: a fill, its own or one
  // its ::before or ::after lays over more than half of it, an edge on two
  // sides or more, or a shadow. One edge is a line, and a part cut to a
  // shape by a mask is a mark, the cursor's in its margin.
  const boxing = (element) => {
    const style = getComputedStyle(element);
    const wide = element.getBoundingClientRect().width;
    let fill = filled(style);
    for (const part of ["::before", "::after"]) {
      const laid = getComputedStyle(element, part);
      if (laid.content !== "none" && laid.maskImage === "none" && filled(laid)) {
        fill ||= Number.parseFloat(laid.width) > wide / 2;
      }
    }
    if (fill) {
      return "a fill";
    }
    let edges = 0;
    for (const side of ["Top", "Right", "Bottom", "Left"]) {
      if (
        Number.parseFloat(style[`border${side}Width`]) > 0 &&
        painted(style[`border${side}Color`])
      ) {
        edges += 1;
      }
    }
    if (edges > 1) {
      return "an edge round itself";
    }
    return style.boxShadow === "none" ? "" : "a shadow";
  };
  // Where an element's ink starts from the left: its first letters, and the
  // shapes of a drawing set in it, each as drawn rather than as boxed, since
  // a drawing's box holds room its lines don't reach. A shape kept in a
  // drawing's defs, or cut by a mask, has no box of its own to count.
  const inkLeft = (element) => {
    let left = Number.POSITIVE_INFINITY;
    const letters = page.createRange();
    const walker = page.createTreeWalker(element, NodeFilter.SHOW_TEXT);
    for (let node = walker.nextNode(); node !== null; node = walker.nextNode()) {
      const holder = node.parentElement;
      if (node.textContent.trim() === "" || !drawn(holder)) {
        continue;
      }
      letters.selectNodeContents(node);
      for (const box of letters.getClientRects()) {
        if (box.width > 0) {
          left = Math.min(left, box.left);
        }
      }
    }
    for (const shape of element.querySelectorAll("img, svg *")) {
      const box = shape.getBoundingClientRect();
      if (shown(shape) && box.width + box.height > 0) {
        left = Math.min(left, box.left);
      }
    }
    return left;
  };

  // Explains: a paragraph standing free on the working surface.
  const APART =
    `${ROW}, dd, dt, td, th, a, button, label, summary, aside, dialog, details, footer, ` +
    'header, nav, form, search, blockquote, svg, .empty, [role="status"], [aria-live]';
  // Whether every word `said` draws stands in something it holds that is
  // off the working surface, so it only wraps what is: a foot whose one
  // status says why its daemon isn't answering explains nothing itself.
  // Asked only of what stands in nothing such, so what is found above a
  // word is inside `said`.
  const wraps = (said) => {
    let any = false;
    const walker = page.createTreeWalker(said, NodeFilter.SHOW_TEXT);
    for (let node = walker.nextNode(); node !== null; node = walker.nextNode()) {
      const holder = node.parentElement;
      if (wordsOf(node.textContent).length === 0 || !drawn(holder)) {
        continue;
      }
      if (holder.closest(APART) === null) {
        return false;
      }
      any = true;
    }
    return any;
  };
  let named = 0;
  for (const said of page.body.querySelectorAll("p, figcaption")) {
    if (!drawn(said) || said.closest(APART) !== null || wraps(said)) {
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
  // more; or alike in tag and in the role they're given, as two rows of one
  // outline are, though each wears its own kind and what it's doing, so two
  // devices read in the same minute may each say when.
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
    const role = his.getAttribute("role");
    const oneRole = role !== null && role === hers.getAttribute("role");
    return (
      his !== hers &&
      his.localName === hers.localName &&
      (within(his, hers) || within(hers, his) || oneRole)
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
    const box = room(first);
    const what = first.matches("[data-map]") ? "map" : "row";
    // The look he accepted starts its first row 210 px down a desk's 900 and
    // 193 px down a phone's 844, 23% of each.
    if (box.top > fold / 4 + 1) {
      const which = what === "row" ? `, "${quoted(spaced(first))}",` : "";
      missing.push(
        `${HEAD}: the first ${what} to act on${which} starts ${Math.round(box.top)} px down a ` +
          `first window of ${fold} px, past its first quarter: keep the head to a mark, a title ` +
          "and one sentence saying what the page is for, and start the work under them",
      );
    }
    const title = page.querySelector("h1");
    const [titled, rowed] = [title === null ? Number.NaN : inkLeft(title), inkLeft(first)];
    const both = Number.isFinite(titled) && Number.isFinite(rowed);
    if (what === "row" && both && Math.abs(titled - rowed) > apart) {
      missing.push(
        `${EDGES}: the first row's ink starts ${Math.round(rowed)} px in and the title's ` +
          `${Math.round(titled)} px: set the mark, the title, its sentence and every row's ` +
          "drawing or name on one left edge, measured to the ink",
      );
    }
  }

  // Band: what holds the cursor, by what it paints of its own.
  const CURSOR = '[aria-selected="true"], [aria-current]:not([aria-current="false"])';
  named = 0;
  for (const held of main.querySelectorAll(CURSOR)) {
    const how = drawn(held) && held.closest("nav, dialog") === null ? boxing(held) : "";
    if (how === "") {
      continue;
    }
    named += 1;
    if (named <= most) {
      missing.push(
        `${BAND}: "${quoted(spaced(held))}" holds the cursor and paints ${how}: say where the ` +
          "cursor is by the ink of its name and a mark in its margin, and let the rest recede",
      );
    }
  }

  // Box: every control the page shows before anything is pressed.
  const CONTROL =
    'button, select, textarea, [role="button"], summary, a[href], ' +
    'input:not([type="hidden"], [type="checkbox"], [type="radio"], [type="range"])';
  named = 0;
  for (const control of page.body.querySelectorAll(CONTROL)) {
    const box = control.getBoundingClientRect();
    // A link kept above the page until the keys reach it isn't shown at rest.
    const parked = box.bottom <= 0 || box.right <= 0;
    if (!drawn(control) || parked || control.matches(CURSOR)) {
      continue;
    }
    const how = boxing(control);
    if (how === "") {
      continue;
    }
    named += 1;
    if (named <= most) {
      const called = spaced(control).trim() || control.getAttribute("aria-label") || "";
      missing.push(
        `${BOX}: the <${control.localName}> "${quoted(called)}" paints ${how} at rest: set ` +
          "it as words, its key drawn beside them where it has one, or as a field with one " +
          "line under it",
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
