// What the home of the local sites answers: j and k, or the arrows, move
// the cursor from site to site, Return opens the one it's on, g twice and G
// go to the first and the last, ? and F1 list the keys, the keys that list
// names can be pressed as well as typed, and the theme switch in it keeps
// its look. A reader come up from a site, as minus on its page brings them,
// finds the cursor on the site they left. The home loads it as
// /local-sites/kit/home.js; its sites are the links in `.sites`, and its
// list of keys is the dialog `#keys`.

import { listen } from "./keys.ts";
import { answersAt, closing, onTwice, pressable, stepped } from "./steps.ts";
import { themeSwitch } from "./theme.ts";

/** Wires the home this runs in: its cursor, its keys and its theme switch. */
function wire(): void {
  const links = [...document.querySelectorAll<HTMLAnchorElement>(".sites a")];
  const help = document.getElementById("keys");
  let at = 0;
  const show = (place: number): void => {
    at = stepped(place, 0, links.length);
    for (const [n, link] of links.entries()) {
      link.setAttribute("aria-current", String(n === at));
    }
    links[at]?.focus();
  };
  // Focus reaching a site by Tab or a click moves the cursor with it.
  addEventListener("focusin", (event) => {
    const reached = event.target instanceof Element ? event.target.closest(".sites a") : null;
    const n = links.findIndex((link) => link === reached);
    if (n >= 0 && n !== at) {
      show(n);
    }
  });
  const top = onTwice(() => show(0));
  const next = (): void => show(at + 1);
  const back = (): void => show(at - 1);
  const last = (): void => show(links.length - 1);
  // The switch's radios are in the list of keys, and no key of the page's
  // answers while that's open, so their arrows are theirs with nothing said.
  const actions = { j: next, k: back, ArrowDown: next, ArrowUp: back, g: top, G: last };
  if (help instanceof HTMLDialogElement) {
    listen({ help, actions, answersAt });
    pressable("#keys dt kbd", closing(help, { j: next, k: back, G: last }));
  } else {
    listen({ actions, answersAt });
  }
  // Come up from a site, the cursor is on the site left, as an editor's view of a folder
  // puts it on the folder come out of; come from anywhere else, on the first, focus let be.
  const left = links.findIndex((link) => document.referrer.startsWith(link.href));
  if (left >= 0) {
    show(left);
  } else {
    links[0]?.setAttribute("aria-current", "true");
  }
  themeSwitch();
}

// Imported where there is no page, as a test might, it wires nothing.
if (typeof document !== "undefined") {
  wire();
}
