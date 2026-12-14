// The gate's probe for a page's keys (checks.md), beside gate.js and run the
// same way: whole, as one expression in the page as published. It holds a
// page of either kind to keys that take no room. The skill once asked every page
// for a line of key help and the switch in its head, and a page that carried
// both was turned down on 11 December 2026: "navigation, controls key help,
// take way too much space and feel out of place" (rulings.md, The First
// Screen). It answers with each of these the page breaks, in a line saying
// what to do, and an empty answer passes:
//
// - The Keys list waits for ?, and isn't drawn on the page at rest.
// - No line of key help is on the page. Among what frames it, a head, a
//   nav, a foot and all outside its main part, that is any keycap and any
//   of the kit's .keys lines, whatever class it wears. Among the page's own
//   words it is a line of two keycaps or more that each name a key the
//   Keys list names, so a page says a tool's keys where it explains them,
//   "?" among them. A keycap drawn on a control is that control's own key.
// - One quiet control shows "?", alone or as a key drawn beside one word
//   ("Keys"), and pressing it opens the Keys list, so a reader with no
//   keyboard reaches it too.
// - The switch between the looks is in that list, and not on the page.
// - The list closes when asked, so the page is left as a reader found it.
//
// An interface is asked for the same, the live sites' among them, whose
// shared head shows the one "?" (sites.md). The probe opens the list and
// closes it, so run it on a page nobody is reading. It ends without a
// semicolon, since an eval asked for one expression answers nothing for a
// statement.
(async () => {
  const missing = [];
  const page = document;
  const shown = (element) =>
    element?.isConnected === true &&
    element.checkVisibility({ visibilityProperty: true, opacityProperty: true });
  // A heading's name as gate.js reads it, so the two agree on which list is
  // open: its text nodes each trimmed and joined, leaving out what's
  // aria-hidden, since a heading drawn once for the eye and once for the
  // ear is "Keys" and not "Keys Keys".
  const named = (element) => {
    const walker = page.createTreeWalker(element, NodeFilter.SHOW_TEXT);
    const words = [];
    while (walker.nextNode()) {
      if (walker.currentNode.parentElement.closest('[aria-hidden="true"]') === null) {
        words.push(walker.currentNode.textContent.trim());
      }
    }
    return words
      .filter((word) => word !== "")
      .join(" ")
      .replace(/\s+/gu, " ");
  };
  // A page may keep a shut fold with a Keys group of its own mounted, so
  // the heading shown wins over the first in the page, as gate.js has it.
  const keysHeading = () => {
    const headings = [...page.querySelectorAll("h2, h3")].filter(
      (heading) => named(heading) === "Keys",
    );
    return headings.find(shown) ?? headings[0] ?? null;
  };
  const switches = () =>
    [...page.querySelectorAll('[role="radiogroup"][aria-label="Theme"]')].filter(shown);
  // What a page draws after a press may come a frame or two later, and is
  // given as long as gate.js gives the key. A tab that isn't drawn is given
  // no frames, so the clock is read on a timer too and the wait always ends.
  const wait = 2000;
  const beat = 50;
  const within = async (met) => {
    const until = performance.now() + wait;
    while (!met() && performance.now() < until) {
      await new Promise((resolve) => {
        requestAnimationFrame(resolve);
        setTimeout(resolve, beat);
      });
    }
    return met();
  };

  if (shown(keysHeading())) {
    // A list at rest is key help by another name, and what it holds isn't
    // counted a second time.
    missing.push("a Keys list that waits for ?: it's drawn on the page, where it only takes room");
    return missing;
  }
  const acting = "button, a[href], [role='button']";
  // As first.js has it: "?" and nothing more, or its key beside one word.
  const besideKey = (control) =>
    control.querySelector("kbd")?.textContent.trim() === "?"
      ? control.textContent.split(/\s+/gu).filter((word) => word !== "" && word !== "?").length
      : Number.NaN;
  const controls = [...page.querySelectorAll(acting)].filter(
    (control) => shown(control) && (control.textContent.trim() === "?" || besideKey(control) <= 1),
  );
  // The page's own words start at its main part, past any head inside it,
  // as first.js has it: a head, a nav and a foot hold what frames the page.
  const main = page.querySelector("main");
  const frames = (element) =>
    element.closest("header, nav, footer") !== null || main === null || !main.contains(element);
  // Read at rest, before the list is open and its own keycaps are drawn.
  const caps = [...page.querySelectorAll("kbd")].filter(
    (cap) => shown(cap) && cap.closest(acting) === null,
  );
  const framing =
    caps.some(frames) || [...page.querySelectorAll(".keys")].some((line) => shown(line) && frames(line));
  const lineOf = (cap) => cap.closest("p, li, dd, dt, div") ?? cap.parentElement;
  const worded = new Map();
  for (const cap of caps.filter((one) => !frames(one))) {
    const line = lineOf(cap);
    worded.set(line, [...(worded.get(line) ?? []), cap.textContent.trim()]);
  }
  const keyHelp =
    'no line of key help on the page: the keys work unannounced, and one quiet "?" ' +
    "control opens the Keys list";
  if (framing) {
    missing.push(keyHelp);
  }
  const held =
    'the switch inside the Keys list, not drawn on the page: role="radiogroup" ' +
    'aria-label="Theme", so the look follows the system until a reader asks';
  const onThePage = switches().length > 0;
  if (onThePage) {
    missing.push(held);
  }
  if (controls.length !== 1) {
    missing.push(
      `one quiet control showing "?", which opens the Keys list: it has ${controls.length}`,
    );
    return missing;
  }

  const start = page.activeElement;
  controls[0].click();
  if (await within(() => shown(keysHeading()))) {
    const heading = keysHeading();
    const list = heading.closest("dialog, [role='dialog']") ?? heading.parentElement;
    if (!(onThePage || switches().some((group) => list.contains(group)))) {
      missing.push(held);
    }
    const listed = new Set([...list.querySelectorAll("kbd")].map((cap) => cap.textContent.trim()));
    const inWords = [...worded.values()].some(
      (line) => line.length > 1 && line.every((key) => listed.has(key)),
    );
    if (inWords && !framing) {
      missing.push(keyHelp);
    }
    // A modal <dialog> closes on a real Escape by the browser's own hand,
    // which a made-up key never triggers, so it's asked to close the way
    // that Escape asks it. A popover the browser dismisses is put away
    // the same way, once the page has heard the key and not refused it;
    // a page that hides its own on the key has done so by then.
    const dialog = heading.closest("dialog");
    const card = heading.closest("[popover]");
    if (dialog?.matches(":modal") && typeof dialog.requestClose === "function") {
      dialog.requestClose();
    } else {
      const pressed = { key: "Escape", code: "Escape", bubbles: true, cancelable: true };
      const heard = (page.activeElement ?? page.body).dispatchEvent(
        new KeyboardEvent("keydown", pressed),
      );
      if (heard && card?.popover === "auto" && card.matches(":popover-open")) {
        card.hidePopover();
      }
    }
    if (!(await within(() => !shown(heading)))) {
      missing.push(
        "a Keys list that closes when asked: it stayed open, and is over the page for " +
          "every probe after this one",
      );
    }
  } else {
    missing.push('the "?" control opening the Keys list when pressed, as the ? key does');
  }
  if (start === page.body) {
    page.activeElement?.blur();
  }
  return missing;
})()
