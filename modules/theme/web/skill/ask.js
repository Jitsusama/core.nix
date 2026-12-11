// The gate's probe for a page's keys (checks.md), beside gate.js and run the
// same way: whole, as one expression in the page as published. It holds a
// page to read to keys that take no room. The skill once asked every page
// for a line of key help and the switch in its head, and a page that carried
// both was turned down on 11 December 2026: "navigation, controls key help,
// take way too much space and feel out of place" (rulings.md, The First
// Screen). It answers with each of these the page breaks, in a line saying
// what to do, and an empty answer passes:
//
// - The Keys list waits for ?, and isn't drawn on the page at rest.
// - No line of key help is on the page: no keycap naming ?, and none of the
//   kit's .keys lines. A keycap in the page's own words, naming a key of
//   what the page is about, is no key help.
// - One quiet control shows "?", and pressing it opens the Keys list, so a
//   reader with no keyboard reaches it too.
// - The switch between the looks is in that list, and not on the page.
//
// An interface on the live sites' head still draws a key line and the
// switch in its quiet row until the kit moves them (sites.md), so it is
// asked for none of this. The probe opens the list and closes it, so run it
// on a page nobody is reading. It ends without a semicolon, since an eval
// asked for one expression answers nothing for a statement.
(async () => {
  const missing = [];
  const page = document;
  if (page.documentElement.dataset.kind === "interface") {
    return missing;
  }
  const shown = (element) =>
    element?.isConnected === true &&
    element.checkVisibility({ visibilityProperty: true, opacityProperty: true });
  // A page may keep a shut fold with a Keys group of its own mounted, so
  // the heading shown wins over the first in the page, as gate.js reads it.
  const keysHeading = () => {
    const headings = [...page.querySelectorAll("h1, h2, h3, h4")].filter(
      (heading) => heading.textContent.trim() === "Keys",
    );
    return headings.find(shown) ?? headings[0] ?? null;
  };
  const switches = () =>
    [...page.querySelectorAll('[role="radiogroup"][aria-label="Theme"]')].filter(shown);
  // What a page draws after a press may come a frame or two later.
  const wait = 1500;
  const within = async (met) => {
    const until = performance.now() + wait;
    while (!met() && performance.now() < until) {
      await new Promise((resolve) => requestAnimationFrame(resolve));
    }
    return met();
  };

  if (shown(keysHeading())) {
    // A list at rest is key help by another name, and what it holds isn't
    // counted a second time.
    missing.push("a Keys list that waits for ?: it's drawn on the page, where it only takes room");
    return missing;
  }
  const asks = [...page.querySelectorAll("button, a[href], [role='button']")].filter(
    (control) => shown(control) && control.textContent.trim() === "?",
  );
  const helps = [...page.querySelectorAll("kbd, .keys")].filter(
    (key) =>
      shown(key) &&
      (key.matches(".keys") || key.textContent.trim() === "?") &&
      !asks.some((ask) => ask.contains(key)),
  );
  if (helps.length > 0) {
    missing.push(
      'no line of key help on the page: the keys work unannounced, and one quiet "?" ' +
        "control opens the Keys list",
    );
  }
  const held =
    'the switch inside the Keys list, not drawn on the page: role="radiogroup" ' +
    'aria-label="Theme", so the look follows the system until a reader asks';
  const onThePage = switches().length > 0;
  if (onThePage) {
    missing.push(held);
  }
  if (asks.length !== 1) {
    missing.push(`one quiet control showing "?", which opens the Keys list: it has ${asks.length}`);
    return missing;
  }

  const start = page.activeElement;
  asks[0].click();
  if (await within(() => shown(keysHeading()))) {
    const heading = keysHeading();
    const list = heading.closest("dialog, [role='dialog']") ?? heading.parentElement;
    if (!(onThePage || switches().some((group) => list.contains(group)))) {
      missing.push(held);
    }
    // A modal <dialog> closes on a real Escape by the browser's own hand,
    // which a made-up key never triggers, so it's asked to close the way
    // that Escape asks it.
    const dialog = heading.closest("dialog");
    if (dialog?.matches(":modal") && typeof dialog.requestClose === "function") {
      dialog.requestClose();
    } else {
      const pressed = { key: "Escape", code: "Escape", bubbles: true, cancelable: true };
      (page.activeElement ?? page.body).dispatchEvent(new KeyboardEvent("keydown", pressed));
    }
    await within(() => !shown(heading));
  } else {
    missing.push('the "?" control opening the Keys list when pressed, as the ? key does');
  }
  if (start === page.body) {
    page.activeElement?.blur();
  }
  return missing;
})()
