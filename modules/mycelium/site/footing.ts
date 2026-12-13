// The foot's line as it is written into the page: its words, with what
// leads somewhere set as a link among them, each wearing its key where it
// has one, and the foot's one word for how near the map is seen. The line
// is the page's one live region, so it is written only when its words move
// (the kit's status.ts), and a screen reader hears a change and never a
// repeat.

import { type Shown, tell } from "../../local-sites/kit/status.ts";
import { type Foot, footWords, needsWords, troubleWords } from "./foot.ts";
import { escaped, part } from "./rows.ts";
import { NUMBER } from "./words.ts";

/** Where a machine's or a builder's row is home on this page, by its row's key. */
function troubleAddress(key: string): string {
  const [kind, name] = [key.slice(0, 1), key.slice(2)];
  return `#${kind === "b" ? "builder" : "machine"}=${encodeURIComponent(name)}`;
}

/**
 * The words of one in trouble: its name, with its colon, set apart from
 * why where they open with it, so the sheet can cut a name too long for a
 * phone's line at its end, with an ellipsis, and still say why. The space
 * between the two is drawn by the sheet, so a cut name keeps it, and is
 * written here too, for whoever reads or copies the words.
 */
function troubled(words: string, name: string | undefined): string {
  const who = `${name}: `;
  return name === undefined || !words.startsWith(who)
    ? escaped(words)
    : `<span class="who">${escaped(who.trimEnd())}</span> <span>${escaped(words.slice(who.length))}</span>`;
}

/**
 * The foot's parts as markup, a dot before each but the first (rows.ts's
 * part), which a narrow window cuts at the end of its third line; `wide`
 * is on a part a phone leaves out.
 */
function markup(foot: Foot): string {
  const parts = [part(escaped(foot.lead), false)];
  if (foot.pairs !== "") {
    parts.push(part(escaped(foot.pairs), true, " wide"));
  }
  if (foot.needs > 0) {
    const words = escaped(needsWords(foot.needs));
    const press = `<button type="button" class="needs" data-act="needs">${words} <kbd>n</kbd></button>`;
    parts.push(part(press, true));
  }
  if (foot.read !== "") {
    parts.push(part(escaped(foot.read), true, " wide"));
  }
  for (const { key, words, name } of troubleWords(foot.troubles)) {
    const said = troubled(words, name);
    parts.push(part(`<a class="trouble" href="${escaped(troubleAddress(key))}">${said}</a>`, true));
  }
  if (foot.unbalanced) {
    parts.push(part('<a class="trouble" href="#balance">unbalanced</a>', true));
  }
  if (foot.note !== "") {
    parts.push(part(escaped(foot.note), true));
  }
  return `<span class="words">${parts.join("")}</span>`;
}

/**
 * Writes `foot` into `line`, the page's status, through the kit's `tell`,
 * which writes only when the words differ: what it compares is the line's
 * words as one sentence, and what it writes is their markup. The tab's
 * title says how many need him, so a tab out of sight still does.
 */
function writeFoot(line: HTMLElement, foot: Foot): void {
  const shown: Shown = {
    get textContent() {
      return line.dataset["said"] ?? null;
    },
    set textContent(words: string | null) {
      line.dataset["said"] = words ?? "";
      line.innerHTML = markup(foot);
    },
    dataset: line.dataset,
  };
  tell(shown, footWords(foot), foot.state);
  const needs = `${NUMBER.format(foot.needs)} ${foot.needs === 1 ? "needs" : "need"} you`;
  document.title = foot.needs > 0 ? `Your Mycelium: ${needs}` : "Your Mycelium, Now";
}

/** How the map is seen, as the foot's words for it say: a cell open, closer than the whole web, as close as it goes. */
interface Nearness {
  readonly open: boolean;
  readonly closer: boolean;
  readonly last: boolean;
}

/**
 * Writes the foot's words for how near the map is seen. `near` says that
 * it goes closer, with the key that does, until the view is the `last`,
 * as close as it goes; `far`, beside it, says the step back out with its
 * key once the view is `closer` than the whole web. With a cell `open`
 * the view is in on that cell, and the one word is the way back to the
 * whole web, with its key.
 */
function writeNear([near, far]: readonly [HTMLElement, HTMLElement], view: Nearness): void {
  const [says, key] = view.open ? ["Whole ", "0"] : ["Closer ", "+"];
  if (near.lastElementChild?.textContent !== key) {
    const cap = document.createElement("kbd");
    cap.textContent = key;
    near.replaceChildren(says, cap);
  }
  near.hidden = view.last && !view.open;
  far.hidden = view.open || !view.closer;
}

export { writeFoot, writeNear };
