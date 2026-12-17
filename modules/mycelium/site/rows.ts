// How an opened cell and the outline's rows are put into markup: every word
// the node says made safe, and an opened cell's parts in the order the eye
// should meet them: under its name what it asks, then its ways out, each a
// word wearing its key; then what it is for, a row for each plan with its
// steps as a strip of bars, and last what is said aside, a line each with
// a small mark for what it is of, the folder a cell works in under its
// place, and one line of facts. The same markup
// hangs from a cell on the map and opens under its row in the outline, so
// a cell reads alike in both. What a quest wrote, a purpose and a plan's
// title, is marked as its own words (the web-design skill's data-said-by),
// so it is drawn as written and never judged as the page's.

import { loadsDrawn } from "./loads.ts";
import type { Act } from "./acts.ts";
import { type Aside, cellAddress, type Opened, type Row, type Way } from "./opened.ts";
import type { Line } from "./outline.ts";
import { type Drawn, RING_LENGTH } from "./web.ts";

/** `words` made safe to put in markup. */
function escaped(words: string): string {
  return words
    .replaceAll("&", "&amp;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;")
    .replaceAll('"', "&quot;");
}

/** A small drawing, 16 px across. */
function sketch(shapes: string): string {
  return `<svg class="mk" viewBox="0 0 16 16" aria-hidden="true">${shapes}</svg>`;
}

/**
 * The mark of each kind of row inside a cell but a cell's, which wears its own: what he
 * last said to it, a look that waits on him, a document, more of them.
 */
const ROW_MARKS: Readonly<Record<Exclude<Row["kind"], "cell">, string>> = {
  talk: sketch('<path d="M2.5 3.5h11v7h-6l-3 2.5v-2.5h-2z"/>'),
  look: sketch(
    '<path d="M1.5 8c2-3 4.1-4.5 6.5-4.5S12.5 5 14.5 8c-2 3-4.1 4.5-6.5 4.5S3.5 11 1.5 8z"/><circle class="dot" cx="8" cy="8" r="1.7"/>',
  ),
  document: sketch('<path d="M4 2h6l3 3v9H4zM6.5 7h4M6.5 10h4"/>'),
  more: sketch('<circle class="dot" cx="8" cy="8" r="4.2"/>'),
};

/** The mark of each line said aside: a making, talk, who listens to a receptor, a place. */
const ASIDE_MARKS: Readonly<Record<Aside["kind"], string>> = {
  made: sketch('<path class="m" d="M2 13c1-7 5-10 12-10"/>'),
  talk: sketch('<path class="v" d="M2 8h12"/>'),
  wait: sketch('<path class="v" d="M2 8h6"/><circle class="w" cx="11.5" cy="8" r="2.5"/>'),
  heard: sketch('<path class="v" d="M2 8h12" stroke-dasharray="1.5 2"/>'),
  place: sketch('<path d="M3 13C3 7 7 3 13 3c0 6-4 10-10 10zM3 13 9 7"/>'),
};

/**
 * A cell's mark as the map draws it, small: filled at work, hollow waiting, square a
 * receptor, and for one out of reach a ring the sheet cuts in two, by shares of its length.
 */
function cellMark(drawn: Drawn, tone: Line["tone"]): string {
  const ring = tone === "" ? "" : `<circle class="ring ${tone}" cx="8" cy="8" r="6.6"/>`;
  const cut = drawn === "unreached" ? ` pathLength="${RING_LENGTH}"` : "";
  const shape =
    drawn === "receptor"
      ? '<rect class="cell receptor" x="4.5" y="4.5" width="7" height="7" rx="1.2"/>'
      : `<circle class="cell ${drawn}" cx="8" cy="8" r="4"${cut}/>`;
  return sketch(`${shape}${ring}`);
}

/** The mark of each kind of row the outline holds besides a cell's. */
const LINE_MARKS: Readonly<Record<Exclude<Line["kind"], "cell">, string>> = {
  fold: "",
  machine: sketch('<rect x="2.5" y="3.5" width="11" height="7.5" rx="1"/><path d="M5.5 13.5h5"/>'),
  builder: sketch('<path d="M3 13V6l5-3 5 3v7M6.5 13V9.5h3V13"/>'),
  balance: sketch('<path d="M8 3v10M3 6h10M3 6l-1.5 4h3zM13 6l-1.5 4h3z"/>'),
  spend: sketch('<circle cx="8" cy="8" r="5.5"/><path d="M8 5v6"/>'),
};

/**
 * One part of a run of parts with a dot between each, as the facts' line
 * and the foot's are: `words`, as markup, with `more` classes, and before
 * it, where it is `led` by another part, the dot between the two. The dot
 * is drawn by a space of its own (rows.css's .sep), the one place a line
 * may break between two parts, and a space at a line's break is gone: so
 * the browser wraps the parts as it does words, and no line starts or
 * ends on a dot. The part still says the dot, in letters of no size, to
 * whoever copies the line or hears it read: neither the space nor the dot
 * is hidden from a screen reader, which would else run two parts together
 * as one word.
 */
function part(words: string, led: boolean, more = ""): string {
  const between = `<span class="sep${more}"> </span>`;
  const said = '<span class="sep-said">· </span>';
  return `${led ? between : ""}<span class="part${more}">${led ? said : ""}${words}</span>`;
}

/**
 * The facts of a thing open, parted by a dot; nothing where it has none.
 * `more` marks the line as more than a line of facts: how a cell stands.
 */
function fact(parts: readonly string[], more = ""): string {
  const said = parts.filter(Boolean).map(escaped);
  const each = said.map((words, at) => part(words, at > 0));
  return said.length === 0 ? "" : `<p class="fact${more}">${each.join("")}</p>`;
}

/**
 * What an opened cell asks of him, or what is wrong with it, whole, and
 * after it since when: the line under its name. One that asks nothing has
 * no such line.
 */
function ask({ says, tone, since }: Opened): string {
  if (tone === "") {
    return "";
  }
  const from = since === "" ? "" : ` <span class="since">${escaped(since)}</span>`;
  return `<p class="ask ${tone}">${escaped(says)}${from}</p>`;
}

/** What parts two words: a space, or the line's break a quest wrote between them. */
const BETWEEN = /\s+/u;

/**
 * How many of its words a text is given a part each for: more than two
 * lines of the widest thing the page cuts hold. A peer or a model writes
 * these words and no field of theirs is capped, so the words past these
 * are one part more, which no line a reader sees ever reaches.
 */
const WORDS_MOST = 48;

/** A stop a word ends in, which leads into what follows it: never what a cut ends on. */
const STOP = /[,;:]$/u;

/**
 * The words of `text`, each a part of its own the sheet can hide, the
 * space before it inside it. Where a stop is `led` on, one that ends a
 * word stands in the next word's part, before its space, so a line cut
 * after that word ends on the word and not on a comma before the stops.
 */
function boxed(text: string, led: boolean): string {
  const all = text.split(BETWEEN).filter(Boolean);
  const words = [...all.slice(0, WORDS_MOST), ...[all.slice(WORDS_MOST).join(" ")].filter(Boolean)];
  const held = words.map((word, at) =>
    led && at < words.length - 1 ? word.replace(STOP, "") : word,
  );
  return held
    .map((word, at) => {
      const before = at === 0 ? "" : `${(words[at - 1] ?? "").slice(held[at - 1]?.length)} `;
      return `<span class="w">${escaped(`${before}${word}`)}</span>`;
    })
    .join("");
}

/**
 * Words the sheet can hide one at a time, on one line: each word a part
 * of its own, so what is too long for its line is cut at a word's end and
 * the ellipsis stands where the first word hidden began, a stop that
 * ended the last one shown hidden with it. The one way the page cuts what
 * it says at rest: a name said aside, a plan's title, what a cell is for,
 * and a row's name and what it says. The words read, and are copied, as
 * they were written, a line's break between two as the space a browser
 * draws one as.
 */
function worded(name: string): string {
  return boxed(name, true);
}

/**
 * Words kept to two lines and cut at a word's end: parts as `worded`
 * makes, in a part of their own inside what says them, each stop with the
 * word it ends, since a second line may start at any part. Where words so
 * cut take a second line the box that starts it starts it a space in, so
 * the sheet leads the first by a space's room too and sets the lines that
 * far back, inside the thing that says them, which stays where it stood.
 */
function lined(words: string): string {
  return words === "" ? "" : `<span class="wrap">${boxed(words, false)}</span>`;
}

/**
 * The folder a place is in, the line under it: what resting on the place
 * says, said as text too, since a phone and the keys rest on nothing. It
 * is longer than its line and its last parts say where the cell works, so
 * the sheet cuts it at its start, by setting its line from the right; the
 * folder itself is set apart from that direction (bdi), so its own letters
 * and slashes keep their order.
 */
function folder(named: Aside["named"]): string {
  const title = named[0]?.title;
  return title === undefined
    ? ""
    : `<span class="folder code" translate="no"><bdi>${escaped(title)}</bdi></span>`;
}

/** The dot between two names of a line said aside, said as a letter, as its note's is. */
const DOT = '<span class="sep-said">· </span>';

/**
 * A line said aside: its mark; the words that lead it and each thing it
 * names, a link, the page's quiet dot between two, so they read as a list;
 * then, apart, how many more or how long ago, and its note as a part after
 * a dot. What it names and what follows are two parts of the line, so a
 * phone can set the second under the first. A name is as wide as the words
 * it shows (opened.ts cuts it), and its words are parts of their own
 * inside its link (`worded`), so where a line is still too short the sheet
 * cuts the last at a word's end and leaves the link its press. A place is
 * named by identifiers, so it is set as code and left as written: its
 * repository and its tree are two parts with the dot between them
 * (`part`), each set apart from its line's direction so the sheet can cut
 * one at its start, and its folder the line under it.
 */
function aside({ kind, lead, named, rest, note }: Aside): string {
  const quiet = (words: string): string => (words === "" ? "" : `<i>${escaped(words)}</i>`);
  const place = kind === "place";
  const links = named.map(({ name, href, title, tree }) => {
    const rested = title === undefined ? "" : ` title="${escaped(title)}"`;
    const parts = [name, ...(tree === undefined ? [] : [tree])];
    const words = place
      ? parts.map((each, at) => part(`<bdi>${escaped(each)}</bdi>`, at > 0)).join("")
      : worded(parts.join(" "));
    return `<a href="${escaped(href)}"${rested}><span class="cut">${words}</span></a>`;
  });
  const names = [quiet(lead), links.join(` ${DOT}`)].filter(Boolean).join(" ");
  const after = `${quiet(rest)}${note === "" ? "" : part(`<i>${escaped(note)}</i>`, true)}`;
  const more = after === "" ? "" : ` <span class="rest">${after}</span>`;
  const open = place ? '<span class="said code" translate="no">' : '<span class="said">';
  return (
    `<p class="aside ${kind}"><span class="g">${ASIDE_MARKS[kind]}</span>` +
    `${open}<span class="named">${names}</span>${more}</span>${place ? folder(named) : ""}</p>`
  );
}

/**
 * The ways out of a thing open, each a link wearing its own key, and after
 * them what he can do to it where it is, each a press wearing its key: a
 * press and no link, since it changes the session and goes nowhere. The
 * acts are only those this page may ask (acts.ts).
 */
function ways(found: readonly Way[], acts: readonly Act[]): string {
  /** What an answer's press carries of the choice it picks, which the press hands on whole. */
  const picked = ({ picks }: Act): string =>
    picks === undefined
      ? ""
      : ` title="${escaped(picks.label)}"` +
        ` data-want="${escaped(picks.want)}" data-value="${escaped(picks.value)}"` +
        `${picks.raised === null ? "" : ` data-raised="${picks.raised}"`}` +
        `${picks.more ? " data-more" : ""}`;
  const links = found.map(
    (each) =>
      `<a href="${escaped(each.href)}" data-way="${each.key}">${escaped(each.words)} <kbd>${each.key}</kbd></a>`,
  );
  const presses = acts.map(
    (each) =>
      `<button type="button" data-act="${each.act}" data-for="${escaped(each.address)}"` +
      `${each.twice ? " data-twice" : ""}${picked(each)} data-way="${each.key}">` +
      `${escaped(each.words)} <kbd>${each.key}</kbd></button>`,
  );
  const out = links.length === 0 ? "" : `<i>open in</i> ${links.join(" ")}`;
  const done =
    presses.length === 0 ? "" : `<span class="acts"><i>or</i> ${presses.join(" ")}</span>`;
  return out === "" && done === ""
    ? ""
    : `<p class="ways">${[out, done].filter(Boolean).join(" ")}</p>`;
}

/** Who said the words a quest wrote, which marks them as its own and not the page's. */
const QUOTED = ' data-said-by="its quest"';

/** A strip's bars: how wide and tall one is, the gap between two, and the most drawn. */
const BAR = { wide: 5, gap: 2, tall: 12, most: 20 } as const;

/**
 * How many bars a strip draws for `steps` steps, and how many of them
 * ticked: a bar a step up to the most a row has room for, and past that the
 * most, ticked in the plan's share, where one ticked step still shows as a
 * bar and so does one left.
 */
function barsOf(ticked: number, steps: number): { readonly lit: number; readonly bars: number } {
  if (steps <= BAR.most) {
    return { lit: Math.min(ticked, steps), bars: steps };
  }
  if (ticked <= 0 || ticked >= steps) {
    return { lit: ticked <= 0 ? 0 : BAR.most, bars: BAR.most };
  }
  const share = Math.round((ticked / steps) * BAR.most);
  return { lit: Math.min(BAR.most - 1, Math.max(1, share)), bars: BAR.most };
}

/** The steps of a document as a strip of bars, the ticked ones filled: a drawing, said beside it. */
function strip({ ticked, steps }: NonNullable<Row["strip"]>): string {
  const { lit, bars } = barsOf(ticked, steps);
  const pitch = BAR.wide + BAR.gap;
  const wide = bars * pitch - BAR.gap;
  const run = (from: number, to: number): string =>
    Array.from(
      { length: to - from },
      (_, at) => `M${(from + at) * pitch} 0h${BAR.wide}v${BAR.tall}h-${BAR.wide}z`,
    ).join("");
  const filled = lit > 0 ? `<path class="ticked" d="${run(0, lit)}"/>` : "";
  const rest = lit < bars ? `<path d="${run(lit, bars)}"/>` : "";
  return (
    `<svg class="bars" viewBox="0 0 ${wide} ${BAR.tall}" width="${wide}" height="${BAR.tall}"` +
    ` aria-hidden="true">${filled}${rest}</svg>`
  );
}

/**
 * What a row says of what it names: a document's steps after their bars,
 * and a cell's what it does, in the ink of who must act where it asks,
 * and then held to two lines, as every row that asks is.
 */
function saysOf(row: Row): string {
  if (row.kind === "document") {
    const bars = row.strip === undefined ? "" : strip(row.strip);
    return `<span class="says steps">${bars}<span class="count">${escaped(row.says)}</span></span>`;
  }
  const tone = row.tone ? ` ${row.tone}` : "";
  return `<span class="says${tone}">${(row.tone ? lined : worded)(row.says)}</span>`;
}

/**
 * One row inside an opened cell: a link where it leads somewhere, else
 * words alone. A cell's wears its own mark, as its row in the outline does.
 */
function kid(row: Row): string {
  const what = `<span class="what"${row.quoted ? QUOTED : ""}>${worded(row.what)}</span>`;
  const mark =
    row.kind === "cell" ? cellMark(row.drawn ?? "husk", row.tone ?? "") : ROW_MARKS[row.kind];
  const cells = `<span class="g">${mark}</span>${what}${saysOf(row)}`;
  return row.href === null
    ? `<p class="kid ${row.kind}">${cells}</p>`
    : `<a class="kid ${row.kind}" href="${escaped(row.href)}">${cells}</a>`;
}

/**
 * What an opened cell holds under its name, in the order the eye should
 * meet it: what it asks, its ways out, what it is for, its rows, and last
 * what is said aside, how it stands where it asks nothing, and its facts.
 * Its purpose is a quotation of its quest, and is written as one: a
 * paragraph of the page's own there would be the page explaining itself.
 * A cell that asks nothing, or has no purpose written, gets no line and
 * no room for one.
 */
function inside(opened: Opened): string {
  const purpose =
    opened.purpose === ""
      ? ""
      : `<blockquote class="for"${QUOTED}>${lined(opened.purpose)}</blockquote>`;
  const held = `${purpose}${opened.rows.map(kid).join("")}`;
  const stands = fact([opened.stands], " stands");
  const quiet = `${opened.asides.map(aside).join("")}${stands}${fact(opened.facts)}`;
  return `${ask(opened)}${ways(opened.ways, opened.acts)}${held}${quiet}`;
}

/** An opened cell as it hangs from its mark on the map: its name and its age, then what it holds. */
function hung(opened: Opened): string {
  const when = opened.when === "" ? "" : `<span class="when">${escaped(opened.when)}</span>`;
  return (
    `<h2 class="line"><span class="name">${escaped(opened.name)}</span>${when}</h2>` +
    `<div class="in">${inside(opened)}</div>`
  );
}

/** What the id of a row that counts the rest of a list opens with (outline.ts). */
const REST = "more:";

/** What draws a row of the outline: the cell each cell's row opens to, and what is open deepest. */
interface Drawing {
  readonly opened: (cell: string) => Opened | undefined;
  readonly deepest: string | undefined;
}

/**
 * A machine's name as a row says it, quiet and short: whole in the markup,
 * for a screen reader and for a copy, and what resting on it says; the
 * sheet shows its end, which tells one machine from the next, and cuts it
 * at its start by setting it from the right, the name itself set apart
 * from that direction (bdi) so its letters keep their order.
 */
function machineSaid(name: string, more: string): string {
  const whole = escaped(name);
  return `<span class="${more} code" translate="no" title="${whole}"><bdi>${whole}</bdi></span>`;
}

/** How a count's figure is parted from the word it counts, as in "16 cells". */
const COUNTED = /^(?<figure>\S+)(?<counted>\s.*)$/u;

/**
 * How many cells a group stands for: the figure, and what it counts kept
 * for a screen reader, since the marks after it draw a cell each.
 */
function counted(says: string): string {
  const { figure, counted: what } = COUNTED.exec(says)?.groups ?? {};
  return figure === undefined || what === undefined
    ? escaped(says)
    : `<span class="n">${escaped(figure)}</span><span class="sr">${escaped(what)}</span>`;
}

/**
 * A group's cells as marks, after its line: a link a cell, drawn as the
 * map draws its mark, by the class it wears, and named to a screen reader
 * as that mark is. No Tab stops on one: the keys reach them from the
 * group's own line (strip.ts), which also hides those a line has no room
 * for and counts them in the part that ends the strip.
 */
function marked(marks: Line["marks"]): string {
  const dots = marks.map((each) => {
    const tone = `${each.tone === "" ? "" : ` ${each.tone}`}${each.back ? " back" : ""}`;
    return (
      `<a class="${each.drawn}${tone}" href="${escaped(cellAddress(each.cell))}" tabindex="-1"` +
      ` data-cell="${escaped(each.cell)}" aria-label="${escaped(each.says)}"></a>`
    );
  });
  return dots.length === 0
    ? ""
    : `<span class="cells">${dots.join("")}<span class="rest" hidden></span></span>`;
}

/** What a row's line says after its mark: its name, what it says, its machine and its age. */
function lineSaid(row: Line, holds: boolean, whole: boolean): string {
  // A row at rest is cut by the sheet only once it has wrapped, at a word's end; one that
  // is open says its name whole, as it was written.
  const rests = !holds && row.open !== null;
  const tone = row.tone === "" ? "" : ` ${row.tone}`;
  const named = rests && row.kind === "cell" ? lined(row.name) : escaped(row.name);
  const name = row.code ? machineSaid(row.name, "name") : `<span class="name">${named}</span>`;
  const when = row.when === "" ? "" : `<span class="when">${escaped(row.when)}</span>`;
  const on = row.machine === "" || holds ? "" : machineSaid(row.machine, "on");
  if (whole) {
    // An opened cell says what it says under its name, whole (inside), so its own line is
    // its name, across the row, and its age.
    return `${name}${when}`;
  }
  if (row.quiet) {
    return `${name}<span class="says sr">${escaped(row.says)}</span>${on}${when}`;
  }
  // What a cell asks is its own words, held to two lines; a group's count is its figure;
  // why a machine or a builder wants tending is the page's, which is never cut, and nor
  // is a figure, as what a cell spent.
  let says = escaped(row.says);
  if (row.marks.length > 0) {
    says = counted(row.says);
  } else if (rests && row.kind === "cell" && row.tone !== "") {
    says = lined(row.says);
  }
  return `${name}<span class="says${tone}">${says}</span>${when}`;
}

/** One row of the outline at `level`, and under it what it holds once open. */
function node(row: Line, level: number, drawing: Drawing): string {
  const mark = row.kind === "cell" ? cellMark(row.drawn ?? "idle", row.tone) : LINE_MARKS[row.kind];
  // A fold holds nothing: opened, the rows it stands for follow it at its own level.
  const holds = row.open === true && row.kind !== "fold";
  const detail = row.cell === null || !holds ? undefined : drawing.opened(row.cell);
  const whole = detail !== undefined;
  const cells = `<span class="g">${mark}</span>${lineSaid(row, holds, whole)}`;
  // The balance's figure, where the row draws one, stands before its line of facts.
  const figure = row.figure === null ? "" : loadsDrawn(row.figure, escaped);
  // A fold heads the cells it stands for; the row that counts the rest of a long list is one
  // more row of that list, and is marked so the sheet sets it as one.
  const classes = [
    "node",
    row.kind,
    row.small ? "small" : "",
    row.tone === "" ? "" : "needs",
    row.id.startsWith(REST) ? "more" : "",
    row.open ? "open" : "",
    row.back ? "back" : "",
    whole ? "whole" : "",
    drawing.deepest === row.id ? "deepest" : "",
  ]
    .filter(Boolean)
    .join(" ");
  const held = holds
    ? `<div class="${level === 1 ? "in" : "deep"}" role="group">${row.kids
        .map((each) => node(each, level + 1, drawing))
        .join("")}${detail === undefined ? `${figure}${fact(row.facts)}` : inside(detail)}</div>`
    : "";
  // A fold that counts what a find left out stands for no rows, so it says neither.
  const expanded = row.open === null ? "" : ` aria-expanded="${row.open}"`;
  const line = `<button type="button" class="${level === 1 ? "line" : "kid"}" tabindex="-1">`;
  return (
    `<div class="${classes}" role="treeitem" data-id="${escaped(row.id)}" aria-level="${level}"` +
    `${expanded} aria-selected="false">${line}${cells}</button>${marked(row.marks)}${held}</div>`
  );
}

/** The outline's rows as markup. */
function outline(lines: readonly Line[], drawing: Drawing): string {
  return lines.map((each) => node(each, 1, drawing)).join("");
}

export { escaped, hung, outline, part };
