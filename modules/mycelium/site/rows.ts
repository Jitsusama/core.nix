// How an opened cell and the outline's rows are put into markup: every word
// the node says made safe, a small mark for what each row is of, the rows a
// cell opens to, its one line of facts and its ways out, each a word wearing
// its key. The same markup hangs from a cell on the map and opens under its
// row in the outline, so a cell reads alike in both.

import type { Opened, Row, Way } from "./opened.ts";
import type { Line } from "./outline.ts";
import type { Drawn } from "./web.ts";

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

/** The mark of each kind of row inside a cell: a making, talk, more cells, a place, a cell. */
const ROW_MARKS: Readonly<Record<Row["kind"], string>> = {
  made: sketch('<path class="m" d="M2 13c1-7 5-10 12-10"/>'),
  talk: sketch('<path class="v" d="M2 8h12"/>'),
  more: sketch('<circle class="dot" cx="8" cy="8" r="4.2"/>'),
  place: sketch('<path d="M3 13C3 7 7 3 13 3c0 6-4 10-10 10zM3 13 9 7"/>'),
  cell: sketch('<circle class="dot" cx="8" cy="8" r="4.2"/>'),
};

/** A cell's mark as the map draws it, small: filled at work, hollow waiting, square a receptor. */
function cellMark(drawn: Drawn, tone: Line["tone"]): string {
  const ring = tone === "" ? "" : `<circle class="ring ${tone}" cx="8" cy="8" r="6.6"/>`;
  const shape =
    drawn === "receptor"
      ? '<rect class="cell receptor" x="4.5" y="4.5" width="7" height="7" rx="1.2"/>'
      : `<circle class="cell ${drawn}" cx="8" cy="8" r="4"/>`;
  return sketch(`${shape}${ring}`);
}

/** The mark of each kind of row the outline holds besides a cell's. */
const LINE_MARKS: Readonly<Record<Exclude<Line["kind"], "cell">, string>> = {
  fold: sketch('<path d="M5 3l5 5-5 5"/>'),
  machine: sketch('<rect x="2.5" y="3.5" width="11" height="7.5" rx="1"/><path d="M5.5 13.5h5"/>'),
  builder: sketch('<path d="M3 13V6l5-3 5 3v7M6.5 13V9.5h3V13"/>'),
  share: sketch('<rect x="2.5" y="3.5" width="11" height="7.5" rx="1"/><path d="M5.5 13.5h5"/>'),
  balance: sketch('<path d="M8 3v10M3 6h10M3 6l-1.5 4h3zM13 6l-1.5 4h3z"/>'),
  spend: sketch('<circle cx="8" cy="8" r="5.5"/><path d="M8 5v6"/>'),
};

/** The facts of a thing open, each part alone, parted by a dot; nothing where it has none. */
function fact(parts: readonly string[]): string {
  const said = parts.filter(Boolean).map(escaped);
  return said.length === 0 ? "" : `<p class="fact">${said.join(" · ")}</p>`;
}

/** The ways out of a thing open, each a link wearing its own key. */
function ways(found: readonly Way[]): string {
  const links = found.map(
    (each) =>
      `<a href="${escaped(each.href)}" data-way="${each.key}">${escaped(each.words)} <kbd>${each.key}</kbd></a>`,
  );
  return links.length === 0 ? "" : `<p class="ways"><i>open in</i> ${links.join(" ")}</p>`;
}

/** One row inside an opened cell: a link where it leads somewhere, else words alone. */
function kid(row: Row): string {
  const says = row.folder
    ? `<span class="says code" translate="no">${escaped(row.says)}</span>`
    : `<span class="says">${escaped(row.says)}</span>`;
  const cells = `<span class="g">${ROW_MARKS[row.kind]}</span><span class="what">${escaped(row.what)}</span>${says}`;
  return row.href === null
    ? `<p class="kid">${cells}</p>`
    : `<a class="kid" href="${escaped(row.href)}">${cells}</a>`;
}

/** What an opened cell holds under its name: its rows, its facts and its ways out. */
function inside(opened: Opened): string {
  return `${opened.rows.map(kid).join("")}${fact(opened.facts)}${ways(opened.ways)}`;
}

/** An opened cell as it hangs from its mark on the map: its name's line, then what it holds. */
function hung(opened: Opened): string {
  const says = `<span class="says${opened.asks ? " asks" : ""}">${escaped(opened.says)}</span>`;
  const when = opened.when === "" ? "" : `<span class="when">${escaped(opened.when)}</span>`;
  return (
    `<h2 class="line"><span class="name">${escaped(opened.name)}</span>${says}${when}</h2>` +
    `<div class="in">${inside(opened)}</div>`
  );
}

/** What draws a row of the outline: the cell each cell's row opens to, and what is open deepest. */
interface Drawing {
  readonly opened: (cell: string) => Opened | undefined;
  readonly deepest: string | undefined;
}

/** One row of the outline at `level`, and under it what it holds once open. */
function node(row: Line, level: number, drawing: Drawing): string {
  const mark = row.kind === "cell" ? cellMark(row.drawn ?? "idle", row.tone) : LINE_MARKS[row.kind];
  const tone = row.tone === "" ? "" : ` ${row.tone}`;
  const name = row.code
    ? `<span class="name code" translate="no">${escaped(row.name)}</span>`
    : `<span class="name">${escaped(row.name)}</span>`;
  const when = row.when === "" ? "" : `<span class="when">${escaped(row.when)}</span>`;
  const cells = `<span class="g">${mark}</span>${name}<span class="says${tone}">${escaped(row.says)}</span>${when}`;
  // What holds nothing to open, as a machine's share of the work, only says: it is no row of
  // the tree, so the keys step past it and a press opens nothing, as on a row inside a cell.
  if (row.open === null && row.kind !== "fold") {
    return `<p class="kid ${row.kind}">${cells}</p>`;
  }
  const deepest = drawing.deepest === row.id;
  const classes = [
    "node",
    row.kind,
    row.small ? "small" : "",
    row.open ? "open" : "",
    deepest ? "deepest" : "",
  ]
    .filter(Boolean)
    .join(" ");
  // A fold holds nothing: opened, the rows it stands for follow it at its own level.
  const holds = row.open === true && row.kind !== "fold";
  const detail = row.cell === null || !holds ? undefined : drawing.opened(row.cell);
  const held = holds
    ? `<div class="${level === 1 ? "in" : "deep"}" role="group">${row.kids
        .map((each) => node(each, level + 1, drawing))
        .join("")}${detail === undefined ? fact(row.facts) : inside(detail)}</div>`
    : "";
  // A fold that counts what a find left out stands for no rows, so it says neither.
  const expanded = row.open === null ? "" : ` aria-expanded="${row.open}"`;
  return (
    `<div class="${classes}" role="treeitem" data-id="${escaped(row.id)}" aria-level="${level}"` +
    `${expanded} aria-selected="false"><button type="button" class="${level === 1 ? "line" : "kid"}" tabindex="-1">${cells}</button>${held}</div>`
  );
}

/** The outline's rows as markup. */
function outline(lines: readonly Line[], drawing: Drawing): string {
  return lines.map((each) => node(each, 1, drawing)).join("");
}

export { escaped, hung, outline };
