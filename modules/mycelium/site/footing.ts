// The foot's line as it is written into the page: its words, with what
// leads somewhere set as a link among them, each wearing its key where it
// has one, and the foot's one word for how near the map is seen. The line
// is the page's one live region, so it is written only when its words move
// (the kit's status.ts), and a screen reader hears a change and never a
// repeat.

import { type Shown, tell } from "../../local-sites/kit/status.ts";
import { type Foot, footWords, needsWords, troubleWords } from "./foot.ts";
import { escaped } from "./rows.ts";
import { NUMBER } from "./words.ts";

/** Where a machine's or a builder's row is home on this page, by its row's key. */
function troubleAddress(key: string): string {
  const [kind, name] = [key.slice(0, 1), key.slice(2)];
  return `#${kind === "b" ? "builder" : "machine"}=${encodeURIComponent(name)}`;
}

/**
 * One part of the foot after its first, a dot before it; `wide` where a
 * phone leaves it out. A line may break before a part's dot and never
 * after it: the space that follows the dot is one no line breaks at, and
 * the sheet keeps a part that is pressed whole, so a line starts on a part
 * and none ends on a dot.
 */
function part(inside: string, wide = false): string {
  const dot = '<span aria-hidden="true"> ·&nbsp;</span>';
  return `<wbr><span class="part${wide ? " wide" : ""}">${dot}${inside}</span>`;
}

/**
 * The foot's parts as markup, a dot between each, all in one run of words,
 * which a narrow window cuts at the end of its third line.
 */
function markup(foot: Foot): string {
  const parts = [escaped(foot.lead)];
  if (foot.pairs !== "") {
    parts.push(part(escaped(foot.pairs), true));
  }
  if (foot.needs > 0) {
    const words = escaped(needsWords(foot.needs));
    parts.push(
      part(`<button type="button" class="needs" data-act="needs">${words} <kbd>n</kbd></button>`),
    );
  }
  if (foot.read !== "") {
    parts.push(part(escaped(foot.read), true));
  }
  for (const each of troubleWords(foot.troubles)) {
    const words = escaped(each.words);
    parts.push(part(`<a class="trouble" href="${escaped(troubleAddress(each.key))}">${words}</a>`));
  }
  if (foot.unbalanced) {
    parts.push(part('<a class="trouble" href="#balance">unbalanced</a>'));
  }
  if (foot.note !== "") {
    parts.push(part(escaped(foot.note)));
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

/**
 * Writes the foot's word for how near the map is seen: that it goes closer,
 * with the key that does, or, once it is `closer` than the whole web, the
 * way back to the whole, with its key.
 */
function writeNear(word: HTMLElement, closer: boolean): void {
  const [says, key] = closer ? ["Whole ", "0"] : ["Closer ", "+"];
  if (word.lastElementChild?.textContent !== key) {
    const cap = document.createElement("kbd");
    cap.textContent = key;
    word.replaceChildren(says, cap);
  }
}

export { writeFoot, writeNear };
