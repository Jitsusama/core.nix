// What a cell's drawer offers Joel, in the order he reaches for it, and what
// it asks him, said whole. A cell that needs him is one he must get to, so
// Go to It comes first: the link the desktop hands the launcher, which raises
// the cell's own window, or opens one where it has none, as a notice's Go To
// does (modules/quickshell/mycelium-link). Then talking to it, carrying its
// quest home where it runs on a machine borrowed from a basin, starting new
// work from it, and reading what it is for. The map carries nothing: Carry It
// Home is a link the launcher opens on the cell's own row, its Carry Home
// selected, and only his Return there carries. What it asks is the whole text its
// session ended on where the session says it, never only its last line, which
// cut a question to its closing words ("2. The signing pause: yes, no or
// partly?") and left him nothing to answer by.

import { cellLink } from "../../local-sites/kit/cell.ts";
import { isAddress } from "./sprout.ts";

/** One thing the drawer offers, by what it does, the words it is said in and where it goes. */
export type Act =
  | { readonly act: "go"; readonly words: string; readonly href: string }
  | { readonly act: "talk"; readonly words: string; readonly href: string }
  | { readonly act: "carry"; readonly words: string; readonly href: string }
  | { readonly act: "sprout"; readonly words: string; readonly from: string }
  | { readonly act: "forage"; readonly words: string; readonly href: string };

/** A cell as its drawer's acts read it. */
export interface Acting {
  readonly address: string;
  /** The machine it runs on, never the basin it is drawn from. */
  readonly host?: string | null | undefined;
  /** Whether it is a receptor, which only senses and is never talked to. */
  readonly receptor: boolean;
  /** Whether it has a forage, which the forage page lists. */
  readonly foraged: boolean;
  /**
   * Whether the machine it runs on is one borrowed from a basin, which
   * home never is: the one machine the map knows a cell to be away on.
   */
  readonly lent?: boolean | undefined;
  /** The quest it is on, as the node says it, where it says one. */
  readonly quest?: string | null | undefined;
  /**
   * Whether its holder counts no terminal joined to it (windows.ts), so
   * going to it opens a window rather than raising one. Not known reads
   * as false, never as none.
   */
  readonly windowless?: boolean | undefined;
}

/**
 * A quest's id, whole or by its six characters: what the launcher's row
 * offers Carry Home of, and nothing else (modules/agents/src/row.rs).
 */
const QUEST = /^(?:QEST-\d{8}-)?[0-9A-Z]{6}$/u;

/** The words of each act, said the same in every drawer. */
export const ACT_WORDS = {
  go: "Go to It",
  talk: "Talk to It in the Launcher",
  carry: "Carry It Home",
  sprout: "Start New Work From It",
  forage: "See What It Is For, and Its Plans",
} as const;

/**
 * What going to a cell reads as where its holder counts no terminal
 * joined: the same act and link as Go to It, worded for what the
 * launcher then does, so it is no act of its own.
 */
export const GO_OPENS_WORDS = "Open a Window on It";

/**
 * The link that goes to the cell at `address`: its window raised, or one
 * opened, saying the machine it runs on where a link may carry it. None
 * where the address isn't one the launcher could reach.
 */
export const goLink = (address: string, host?: string | null): string | null => {
  const link = cellLink(address, host);
  return link === null ? null : `${link}/go`;
};

/**
 * The link that opens the launcher on the cell at `address`, its Carry Home
 * selected for his Return, saying the machine it runs on where a link may
 * carry it. None where the address isn't one the launcher could reach.
 */
export const carryLink = (address: string, host?: string | null): string | null => {
  const link = cellLink(address, host);
  return link === null ? null : `${link}/carry`;
};

/**
 * What the drawer offers, first to last: Go to It, Talk to It, Carry It Home
 * where its machine is a basin's and it is on a quest, since a quest is what
 * is carried, and Start New Work for a session whose
 * address a link may carry, and What It Is For where it has a forage. A
 * receptor offers only its forage, since there is no window to go to and
 * nothing to talk with. A cell away on a machine of no basin is offered no
 * carry here, since the map can't tell that machine from home; its row in
 * the launcher offers it. Go to It reads Open a Window on It where the
 * cell's holder counts no terminal joined, the link the same, since the
 * launcher opens a window where the cell has none.
 */
export const cellActs = (s: Acting): readonly Act[] => {
  const acts: Act[] = [];
  const talk = cellLink(s.address, s.host);
  const go = goLink(s.address, s.host);
  if (!s.receptor && go !== null && talk !== null) {
    const words = s.windowless === true ? GO_OPENS_WORDS : ACT_WORDS.go;
    acts.push({ act: "go", words, href: go });
    acts.push({ act: "talk", words: ACT_WORDS.talk, href: talk });
    const away = s.lent === true && QUEST.test(s.quest ?? "");
    const carry = away ? carryLink(s.address, s.host) : null;
    if (carry !== null) {
      acts.push({ act: "carry", words: ACT_WORDS.carry, href: carry });
    }
  }
  if (!s.receptor && isAddress(s.address)) {
    acts.push({ act: "sprout", words: ACT_WORDS.sprout, from: s.address });
  }
  if (s.foraged) {
    acts.push({
      act: "forage",
      words: ACT_WORDS.forage,
      href: `../forage/#cell=${encodeURIComponent(s.address)}`,
    });
  }
  return acts;
};

/** What a cell asks, as the node says it. */
export interface Asking {
  /** Its one short line, as every one-line reader shows it. */
  readonly wants?: string | null | undefined;
  /** The whole text it asked in, where its session says it. */
  readonly asked?: string | null | undefined;
}

// One or more blank lines, which part one paragraph from the next; the
// next paragraph's own indentation is kept.
const PARAGRAPHS = /\n(?:[^\S\n]*\n)+/u;

// The blank lines a text opens with, cut so its first line's own
// indentation stands.
const OPENING_BLANKS = /^(?:[^\S\n]*\n)+/u;

/**
 * What the cell asks, whole: its paragraphs in order, each its lines, so a
 * list it asked in reads as the list it is, and a line's indentation, for
 * a nested list or code, is kept. The whole text where its session says it,
 * else its short line, and none where it asks nothing.
 */
export const askedOf = (s: Asking): readonly (readonly string[])[] => {
  const whole = typeof s.asked === "string" ? s.asked.replace(/\r\n?/gu, "\n") : "";
  const wants = typeof s.wants === "string" ? s.wants : "";
  // The end is trimmed rather than matched, since a trailing \s+$ tries
  // every start in a long run of spaces.
  const said = (whole.trim() === "" ? wants : whole).replace(OPENING_BLANKS, "").trimEnd();
  return said
    .split(PARAGRAPHS)
    .map((paragraph) =>
      paragraph
        .split("\n")
        .map((line) => line.trimEnd())
        .filter((line) => line !== ""),
    )
    .filter((lines) => lines.length > 0);
};
