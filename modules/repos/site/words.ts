// How the outline's words are put into markup: every word the record says made safe, an age
// that the page can tell again, a folder as Joel types it, and the two lines a thing open
// ends on, its facts and the ways out of it. Nothing here knows what a row is (draw.ts).

import { plural } from "./model.ts";

/** `words` made safe to put in markup. */
function escaped(words: string): string {
  return words
    .replaceAll("&", "&amp;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;")
    .replaceAll('"', "&quot;");
}

const MINUTE = 60 * 1000;
const HOUR = 60 * MINUTE;
const DAY = 24 * HOUR;

/** How long ago `at` was: shortly, as a row's age says it, or in words a sentence takes. */
function ago(at: number | undefined, now: number, inWords = false): string {
  if (at === undefined) {
    return "";
  }
  const gap = Math.max(0, now - at);
  const [count, short, word] =
    gap < HOUR
      ? [Math.max(1, Math.round(gap / MINUTE)), "m", "minute"]
      : gap < DAY
        ? [Math.round(gap / HOUR), "h", "hour"]
        : [Math.round(gap / DAY), "d", "day"];
  return inWords ? plural(count, word) : `${count}${short}`;
}

/**
 * An age, holding the moment it's told from, so the page can tell it again each minute without
 * drawing anything else.
 */
function when(at: number | undefined, now: number, inWords = false): string {
  const from = at === undefined ? "" : ` data-at="${at}"${inWords ? " data-words" : ""}`;
  return `<span class="when"${from}>${escaped(ago(at, now, inWords))}</span>`;
}

/** A path with the home folder said as ~, as Joel types it. */
function tilde(path: string, home: string | undefined): string {
  return home !== undefined && (path === home || path.startsWith(`${home}/`))
    ? `~${path.slice(home.length)}`
    : path;
}

/**
 * `words` with each number held to the word after it, so a line wraps "6.0 MB" whole. Each part
 * of a line goes alone, so a part ending in a digit isn't held to the separator after it.
 */
function counted(words: string): string {
  return words.replace(/(\d) /gu, "$1\u00a0");
}

/** Words set as code: a folder, a branch, a cell's name. */
function code(words: string): string {
  return `<span class="code" translate="no">${escaped(words)}</span>`;
}

/** The facts of a thing open, each part alone, parted by a dot; nothing where it has none. */
function fact(parts: readonly string[]): string {
  const said = parts.filter(Boolean);
  return said.length === 0 ? "" : `<p class="fact">${said.join(" · ")}</p>`;
}

/** A way out of a thing: where it goes, the words for it and the key that follows it. */
interface Way {
  readonly href: string;
  readonly words: string;
  readonly key: string;
}

/** The ways out of the thing open deepest, each a link wearing its own key. */
function ways(found: readonly (Way | undefined)[]): string {
  const links = found
    .filter((each): each is Way => each !== undefined)
    .map(
      (each) =>
        `<a href="${escaped(each.href)}" data-way="${each.key}">${escaped(each.words)} <kbd>${each.key}</kbd></a>`,
    );
  return links.length === 0 ? "" : `<p class="ways"><i>open in</i> ${links.join(" ")}</p>`;
}

export { ago, code, counted, escaped, fact, tilde, type Way, ways, when };
