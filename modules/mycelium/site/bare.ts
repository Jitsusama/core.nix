// The map as its marks alone: every name hidden at one key, and back at the
// same key, so the web is its marks, its rings and its lines. The choice is
// kept between visits where the browser keeps anything, as the theme's is
// (the kit's theme.ts), and worn on the page's root as `data-bare`, which
// is where the page reads it. No word on the page stands for it but the
// list of keys': the foot says each change, which a screen reader hears.

/** What the choice is kept under while names are hidden, and what the root wears then. */
const KEPT = "mycelium-bare";
const WORN = "data-bare";

/** Whether the map's names are hidden. */
function bare(): boolean {
  return document.documentElement.hasAttribute(WORN);
}

/** Hides the names, or brings them back, keeps the choice, and answers what to say of it. */
function turnNames(): string {
  const hidden = document.documentElement.toggleAttribute(WORN);
  try {
    if (hidden) {
      localStorage.setItem(KEPT, "");
    } else {
      localStorage.removeItem(KEPT);
    }
  } catch {
    // A browser that keeps nothing still hides them for this visit.
  }
  return hidden ? "Names hidden." : "Names shown.";
}

// The choice kept at the last visit is worn as the page loads, before a reading is drawn.
try {
  document.documentElement.toggleAttribute(WORN, localStorage.getItem(KEPT) !== null);
} catch {
  // A browser that keeps nothing shows the names, as a first visit does.
}

export { bare, turnNames };
