// The hold, large: what the hold's row opens on. The hull's inside is the
// whole disk to one scale: each class a crate in it, the largest along the
// keel and the rest in a tier over them, each tier as tall as what it holds
// and each crate as wide as its share of its tier, so every crate's area is
// its share of the disk; what a crate holds past its own line is gold at
// its top; the open water is over the cargo, and Joel's line is dashed
// across the hull. The crates are as the guard last counted them and the
// water as the disk reads now, so once more has gone since the count than
// the classes held then, every crate is drawn that much smaller and the
// cargo stands at the water, never over it.
//
// A crate is named only where its name fits whole, by a reckoning of its
// letters against the room the hull has, which the page then holds to the
// letters as drawn (page.ts), and the rows under the hull name the rest. No word stands over the hull's rail: the line's own words are
// written over it only where the open water gives them room under the
// rail, and nowhere else, since the row under the hull says the line too.
// The whole of it is hidden from a screen reader, as those rows say it.

import type { Account, Cargo } from "./model.ts";
import { setPoint } from "./words.ts";

const ESCAPES: { readonly [character: string]: string } = {
  "&": "&amp;",
  "<": "&lt;",
  ">": "&gt;",
  '"': "&quot;",
  "'": "&#39;",
};

/** How many crates stand along the keel; the rest are the tier over them. */
const KEEL = 5;
/** As a share of a hundred, the unit a crate's place is written in. */
const WHOLE = 100;

/** The hull's measures in the page's root size, as rows.css sets them. */
const HULL = {
  /** How tall the hull is. */
  tall: 9.5,
  /** The room a crate's name keeps from its sides, both together. */
  inset: 0.8,
  /** The size a crate's name and the line's words are set at, and the least it is in pixels. */
  letters: 0.8,
  lettersLeast: 12,
  /** The least height, in pixels, of a crate that is named. */
  named: 18,
  /** The room, in pixels, the line's words take over the line. */
  label: 18,
} as const;

/** How wide a letter is taken to be, in its size: one drawn narrow, one wide, and the rest. */
const NARROW = { letters: "iljtfr',. I", wide: 0.28 } as const;
const WIDE = { letters: "mwMW", wide: 0.74 } as const;
const LETTER = 0.5;
const CAPITAL = 0.66;
const UPPER = /\p{Lu}/u;

/** The room the hull has: how wide it is drawn, and the page's root size, both in pixels. */
interface Room {
  readonly wide: number;
  readonly rem: number;
}

/** One crate in the hull, placed in shares of a hundred of its width and its height. */
interface Crate {
  readonly key: string;
  readonly name: string;
  /** From the hull's left, and up from its keel. */
  readonly x: number;
  readonly y: number;
  readonly wide: number;
  readonly tall: number;
  /** The share of it past what it may hold, from nothing to all of it, of a hundred. */
  readonly past: number;
}

/** `text` safe to put in markup, as text or an attribute's value. */
function escaped(text: string): string {
  return text.replace(/[&<>"']/gu, (character) => ESCAPES[character] ?? character);
}

/** A share as a place is written, to a hundredth. */
function part(value: number): string {
  return value.toFixed(2);
}

/**
 * How much smaller than counted the classes' crates are drawn: the share of what they
 * held then that the disk stores now, once that is less, and whole otherwise.
 */
function shrunk(account: Account): number {
  const counted = account.divided + account.cleared;
  return account.cleared > 0 && counted > 0 ? account.divided / counted : 1;
}

/**
 * `account`'s cargo stowed in the hull, the largest first: five along the keel and the
 * rest in the tier over them. A tier is as tall as its share of the whole disk and a
 * crate as wide as its share of its tier. All but the filesystem's own are drawn as
 * `shrunk` has them. A row that holds nothing is no crate, and a disk that says no size
 * stows none.
 */
function stowed(account: Account): readonly Crate[] {
  const less = shrunk(account);
  const sized = account.cargo
    .map((row) => ({ row, holds: row.kind === "own" ? row.holds : row.holds * less }))
    .filter((each) => each.holds > 0);
  if (!(account.size > 0)) {
    return [];
  }
  const crates: Crate[] = [];
  let floor = 0;
  for (const tier of [sized.slice(0, KEEL), sized.slice(KEEL)]) {
    const sum = tier.reduce((bytes, each) => bytes + each.holds, 0);
    const tall = (sum / account.size) * WHOLE;
    let x = 0;
    for (const { row, holds } of tier) {
      const wide = (holds / sum) * WHOLE;
      crates.push({ key: row.key, name: row.name, x, y: floor, wide, tall, past: pastOf(row) });
      x += wide;
    }
    floor += tall;
  }
  return crates;
}

/** The share of a row past what it may hold, of a hundred. */
function pastOf(row: Cargo): number {
  return row.holds === 0 ? 0 : Math.min(1, row.over / row.holds) * WHOLE;
}

/** How wide `name` is taken to be drawn, in pixels, at letters `size` pixels tall. */
function nameWide(name: string, size: number): number {
  let wide = 0;
  for (const letter of name) {
    if (NARROW.letters.includes(letter)) {
      wide += NARROW.wide;
    } else if (WIDE.letters.includes(letter)) {
      wide += WIDE.wide;
    } else {
      wide += UPPER.test(letter) ? CAPITAL : LETTER;
    }
  }
  return wide * size;
}

/** Whether `crate`'s name fits whole in it, in a hull with `room`. */
function named(crate: Crate, room: Room): boolean {
  const letters = Math.max(HULL.lettersLeast, HULL.letters * room.rem);
  const across = (crate.wide / WHOLE) * room.wide - HULL.inset * room.rem;
  const down = (crate.tall / WHOLE) * HULL.tall * room.rem;
  return down >= HULL.named && nameWide(crate.name, letters) <= across;
}

/** One crate as markup: its place, the gold at its top, and its name where that fits. */
function crateOf(crate: Crate, room: Room): string {
  const place = `--x: ${part(crate.x)}%; --y: ${part(crate.y)}%; --across: ${part(crate.wide)}%; --up: ${part(crate.tall)}%`;
  const past = crate.past > 0 ? `<i style="--past: ${part(crate.past)}%"></i>` : "";
  const name = named(crate, room) ? `<b translate="no">${escaped(crate.name)}</b>` : "";
  return `<span class="crate" data-key="${escaped(crate.key)}" style="${place}">${past}${name}</span>`;
}

/**
 * Joel's line across the hull, with its words over it where they stand in open water under
 * the rail: the disk's use under the line, and the line far enough under the rail.
 */
function lineOf(account: Account, room: Room): string {
  const { line } = account;
  if (line === null) {
    return "";
  }
  const share = Math.min(1, line.may / account.size);
  const open = (1 - share) * HULL.tall * room.rem;
  const clear = line.over === 0 && account.used <= line.may && open >= HULL.label;
  const words = clear ? `<em>your line, ${setPoint(line.may, account.size)}</em>` : "";
  return `<span class="load-line" style="--y: ${part(share * WHOLE)}%">${words}</span>`;
}

/** The hold drawn for `account` in a hull with `room`: its crates, then Joel's line over them. */
function holdOf(account: Account, room: Room): string {
  const crates = stowed(account)
    .map((crate) => crateOf(crate, room))
    .join("");
  return `<div class="plate"><div class="hull" aria-hidden="true">${crates}${lineOf(account, room)}</div></div>`;
}

export type { Crate, Room };
export { escaped, holdOf, KEEL, named, stowed };
