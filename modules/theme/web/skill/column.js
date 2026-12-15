// The gate's probe of a page to read's one column (checks.md), run as
// gate.js is: whole, as one expression in the page as published, at each
// width. It answers with each block that leaves the column (rulings.md,
// Measure, Grid and Space), each in a line saying what to do, and an empty
// answer passes. A page to read sets its words, its tables, its drawings
// and its things side by side on one column: all begin on its left edge
// and end on its right. The only other width is the window's own, edge to
// edge, for a drawing, a table, a rule or a band that needs the whole
// screen, so nothing sits a little wider or a little narrower than the
// words. The same holds inside each box that draws edges of its own: a
// frame, a card in a row and a part that scrolls each hold one column, so
// none hides a second width behind its edge. A main in which it finds
// nothing to measure is told so, never passed. An interface has no column
// and answers nothing. It ends without a semicolon, since an eval asked
// for one expression answers nothing for a statement.
(() => {
  const missing = [];
  const page = document;
  const root = page.documentElement;
  if (root.dataset.kind === "interface") {
    return missing;
  }
  const main = page.querySelector("main");
  if (main === null) {
    return ["a <main> holding the page's own part, for its column to be measured"];
  }
  // A pixel and a half of slack, since a column set in em lands between
  // pixels; the least a drawing measures each way to be one, as walls.js
  // counts it, so a mark or an ornament is none; and the most the
  // window's full line may stand in from each of its edges.
  const slack = 1.5;
  const least = 96;
  const inset = 64;
  const across = root.clientWidth;
  const look = (element) => getComputedStyle(element);
  const shown = (element) => element.checkVisibility({ visibilityProperty: true });
  const quoted = (element) =>
    element.textContent.replace(/\s+/gu, " ").replaceAll('"', "'").trim().slice(0, 40) ||
    element.localName;
  // A box as laid out, before any transform, so a part still arriving by
  // its motion isn't taken for one the layout moved (layout.js).
  const laid = (element) => {
    const box = element.getBoundingClientRect();
    if (!(element instanceof HTMLElement)) {
      return {
        left: box.left + scrollX,
        top: box.top + scrollY,
        width: box.width,
        height: box.height,
      };
    }
    let left = 0;
    let top = 0;
    for (let at = element; at !== null; at = at.offsetParent) {
      left += at.offsetLeft;
      top += at.offsetTop;
    }
    return { left, top, width: element.offsetWidth, height: element.offsetHeight };
  };
  const unpainted = ["rgba(0, 0, 0, 0)", "transparent"];
  const framed = (element) => {
    const style = look(element);
    const sides = [style.borderLeftWidth, style.borderRightWidth, style.borderBottomWidth];
    return (
      !unpainted.includes(style.backgroundColor) ||
      style.boxShadow !== "none" ||
      sides.some((width) => Number.parseFloat(width) > 0)
    );
  };

  // What a reader opens over the page, a caption, what draws nothing and
  // what is placed out of the page's flow hold no block of its column,
  // wherever they stand. A head, a nav and a foot hold none where they
  // frame the whole page: in main itself, or in a box that holds most of
  // its letters. Among the page's words each is a block like any other,
  // as a note set aside and a floated figure are: no tag frees a block
  // from the column. A box with no box of its own (display: contents)
  // flows as what it holds does.
  const apart = "dialog, figcaption, template, script, style";
  const furniture = "header, nav, footer";
  const words = "p, ul, ol, dl, pre, blockquote, hr, details, h1, h2, h3, h4, h5, h6";
  const lists = "ul, ol, dl";
  const pictures = "img, svg, picture, video, canvas, iframe, object";
  const flows = (element) => {
    const style = look(element);
    const out = ["absolute", "fixed"].includes(style.position);
    const drawn = shown(element) || style.display === "contents";
    return drawn && !out && !element.matches(apart);
  };
  // The lines a grid's or a flex box's children sit on, each the children
  // that stand beside one another, wherever each starts: cards of unlike
  // heights set on their middles or their feet still share a row, and so
  // do cells each wrapped in a box with no box of its own.
  const laysOut = ["grid", "inline-grid", "flex", "inline-flex"];
  const cellsOf = (parent) => {
    const cells = [];
    for (const child of [...parent.children].filter(flows)) {
      if (look(child).display === "contents") {
        cells.push(...cellsOf(child));
      } else {
        cells.push(child);
      }
    }
    return cells;
  };
  const linesOf = (parent) => {
    const lines = [];
    for (const child of cellsOf(parent)) {
      const box = laid(child);
      const [top, bottom] = [box.top, box.top + box.height];
      const line = lines.find((held) => top < held.bottom - 2 && bottom > held.top + 2);
      if (line === undefined) {
        lines.push({ top, bottom, cells: [child] });
      } else {
        line.top = Math.min(line.top, top);
        line.bottom = Math.max(line.bottom, bottom);
        line.cells.push(child);
      }
    }
    return lines.map((line) => line.cells);
  };
  const sideBySide = (element) =>
    laysOut.includes(look(element).display) && linesOf(element).some((cells) => cells.length > 1);

  // The letters an element shows: what a script, a sheet of styles or a
  // hidden part holds is none of the page's words, and words set straight
  // in a box with no box of its own are shown where what holds it is.
  const boxed = (element) => {
    let at = element;
    while (at.parentElement !== null && look(at).display === "contents") {
      at = at.parentElement;
    }
    return at;
  };
  const counted = new Map();
  const letters = (element) => {
    if (!counted.has(element)) {
      let count = 0;
      const texts = page.createTreeWalker(element, NodeFilter.SHOW_TEXT);
      for (let node = texts.nextNode(); node !== null; node = texts.nextNode()) {
        count += shown(boxed(node.parentElement)) ? node.data.trim().length : 0;
      }
      counted.set(element, count);
    }
    return counted.get(element);
  };
  const holdsMost = (element) => letters(element) * 2 > letters(main);

  // Each block of a column, the outermost that draws: words, a table, a
  // drawing, a part that scrolls sideways in its own line, things set side
  // by side, and a frame. A plain box that only holds others is looked
  // into, and so is each box that would hide the page behind it: a band
  // painted across the window, whose words still sit on the column, a box
  // that clips, which a reader can't scroll, and one with no box of its
  // own. A part that scrolls is a table's where a table is all it holds.
  // A list laid out as a row is things side by side before it is words,
  // and a box set in a line is a run of words unless it is a table or a
  // row of cards, told from a button or a chip by a cell that holds a
  // drawing or words set as a block. A plain box in the page's flow that
  // holds no block and has words set in it is words; a band's own line,
  // and a link alone in a row, are not.
  const opened = new Set();
  const bleeds = (box) => box.left <= slack && box.left + box.width >= across - slack;
  const big = (element) => {
    const box = laid(element);
    return box.width >= least && box.height >= least;
  };
  const blocky = (cell) =>
    cell.matches(words) ||
    cell.querySelector(words) !== null ||
    [cell, ...cell.querySelectorAll(pictures)].some((one) => one.matches(pictures) && big(one));
  const cardRow = (element) => sideBySide(element) && cellsOf(element).some(blocky);
  const tabled = (element) => {
    const held = cellsOf(element);
    return held.length === 1 && held[0].matches("table");
  };
  const plain = (element, style) =>
    ["block", "flow-root", "list-item"].includes(style.display) &&
    style.float === "none" &&
    !framed(element) &&
    !laysOut.includes(look(element.parentElement).display);
  const says = (element) =>
    [...element.childNodes].some(
      (node) =>
        (node.nodeType === 3 && node.data.trim() !== "") ||
        (node.nodeType === 1 && look(node).display === "inline" && letters(node) > 0),
    );
  const row = "things side by side";
  const walk = (parent, framesThePage, found) => {
    for (const child of [...parent.children].filter(flows)) {
      const box = laid(child);
      const style = look(child);
      const block = (kind) => found.push({ element: child, kind, box, frames: framesThePage });
      const scrolling = ["auto", "scroll"].includes(style.overflowX);
      const table = child.matches("table") || style.display === "inline-table";
      const inLine = style.display.startsWith("inline") && !table;
      if (framesThePage && child.matches(furniture)) {
        // The page's own head, nav or foot.
      } else if (style.display === "contents") {
        walk(child, framesThePage, found);
      } else if (child.matches(pictures)) {
        if (big(child)) {
          block("a drawing");
        }
      } else if ((inLine && !cardRow(child)) || box.width <= 1) {
        // A run of words in a line, or what is kept for a screen reader.
      } else if (child.localName === "hr") {
        // A rule cuts what overflows it by the browser's own sheet.
        block("words");
      } else if (table || (scrolling && tabled(child))) {
        block("a table");
      } else if (scrolling) {
        block("a part that scrolls");
      } else if (child.matches(lists) && sideBySide(child)) {
        block(row);
      } else if (child.matches(words)) {
        block("words");
      } else if (sideBySide(child)) {
        block(row);
      } else if (framed(child) && !bleeds(box) && !opened.has(child)) {
        block("a frame");
      } else {
        const before = found.length;
        walk(child, framesThePage && holdsMost(child), found);
        if (found.length === before && plain(child, style) && says(child)) {
          block("words");
        }
      }
    }
  };

  // The column is where most of the words are set, by their letters;
  // drawings alone have the one most of them share.
  const key = ({ box }) => `${Math.round(box.left)}:${Math.round(box.left + box.width)}`;
  const columnOf = (found) => {
    const weights = new Map();
    const said = found.filter(({ kind }) => kind === "words");
    for (const one of said.length > 0 ? said : found) {
      const weight = one.kind === "words" ? letters(one.element) : 1;
      weights.set(key(one), (weights.get(key(one)) ?? 0) + weight);
    }
    const most = Math.max(0, ...weights.values());
    return found.find((one) => weights.get(key(one)) === most)?.box;
  };
  // The one line words set, where they set one: its left and right ends
  // as drawn. A line has no box a reader sees, only its own two ends.
  const lineOf = (element) => {
    const rows = [];
    const texts = page.createTreeWalker(element, NodeFilter.SHOW_TEXT);
    const range = page.createRange();
    for (let node = texts.nextNode(); node !== null; node = texts.nextNode()) {
      range.selectNodeContents(node);
      for (const rect of node.data.trim() === "" ? [] : range.getClientRects()) {
        const held = rows.find((one) => rect.top < one.bottom - 2 && rect.bottom > one.top + 2);
        if (held === undefined) {
          rows.push({ top: rect.top, bottom: rect.bottom, left: rect.left, right: rect.right });
        } else {
          held.top = Math.min(held.top, rect.top);
          held.bottom = Math.max(held.bottom, rect.bottom);
          held.left = Math.min(held.left, rect.left);
          held.right = Math.max(held.right, rect.right);
        }
      }
    }
    const [only] = rows;
    return rows.length === 1
      ? { left: only.left + scrollX, right: only.right + scrollX }
      : undefined;
  };

  // What one line draws: words' own two ends, and the box of a frame
  // that holds one line of words and no block, which is a button or a
  // chip wherever it is set.
  const bare = (element) => {
    const held = [];
    walk(element, false, held);
    return held.length === 0;
  };
  const drawn = ({ element, kind, box }) => {
    if (kind === "words" && element.localName !== "hr") {
      return lineOf(element);
    }
    const chip = kind === "a frame" && bare(element) && lineOf(element) !== undefined;
    return chip ? { left: box.left, right: box.left + box.width } : undefined;
  };

  // What leaves a column, each in a line. Words set centred, a rule and
  // an ornament may sit narrower on the column's own axis: a line
  // composed on the centre is no second edge. One line inside the
  // column that begins on its left edge, ends on its right or sits on
  // its axis is none either, whatever box it is set in. What is not
  // words may run across the whole of what holds the column.
  const off = new Set();
  const judge = (found, column, { whole, where, cure }) => {
    const columnRight = column.left + column.width;
    const near = (one, other) => Math.abs(one - other) <= slack;
    const rule = ({ element }) => element.localName === "hr";
    const centred = ({ element, kind, box }) =>
      kind === "words" &&
      (rule({ element }) || look(element).textAlign === "center") &&
      box.left >= column.left - slack &&
      near(box.left + box.width / 2, column.left + column.width / 2);
    const aLine = (one) => {
      const { box } = one;
      const fits = box.left >= column.left - slack && box.left + box.width <= columnRight + slack;
      const line = fits ? drawn(one) : undefined;
      return (
        line !== undefined &&
        (near(line.left, column.left) ||
          near(line.right, columnRight) ||
          near((line.left + line.right) / 2, column.left + column.width / 2))
      );
    };
    const onColumn = ({ box }) =>
      near(box.left, column.left) && near(box.left + box.width, columnRight);
    const acrossAll = (one) => (one.kind !== "words" || rule(one)) && whole(one);
    for (const one of found) {
      if (!(onColumn(one) || centred(one) || acrossAll(one) || aLine(one))) {
        off.add(
          `${one.kind} ("${quoted(one.element)}") is ${Math.round(one.box.width)} px wide, ` +
            `${Math.round(one.box.left)} px in, where ${where} is ` +
            `${Math.round(column.width)} px wide, ${Math.round(column.left)} px in: ${cure}`,
        );
      }
    }
  };

  // Things side by side fill their rows: a last row holding fewer of the
  // same things leaves the rest of it blank paper.
  const short = new Set();
  const filled = ({ element, kind }) => {
    const lines = linesOf(element);
    const full = lines.reduce((best, cells) => (cells.length > best.length ? cells : best), []);
    const width = Math.max(...full.map((cell) => laid(cell).width));
    const alike = (cell) => laid(cell).width <= width * 1.15 && laid(cell).width * 1.15 >= width;
    const left = lines.find((cells) => cells.length < full.length && cells.every(alike));
    if (full.every(alike) && left !== undefined) {
      short.add(
        `${kind} ("${quoted(left[0])}") leave ${left.length} in a row of ${full.length}: ` +
          "make the count fill its rows, or let the last span the row",
      );
    }
  };

  // Each box that draws edges of its own holds a column of its own, and
  // so do the boxes inside it: a frame and a part that scrolls by what
  // they hold inside their borders, a row by each of its cells. What is
  // not words may run across the whole of such a box, as across the
  // window.
  const holds = { "a frame": "the frame", "a part that scrolls": "the part that scrolls" };
  const inner = "set every block inside it on that column, or across the whole of it";
  const inside = (element) => {
    const box = laid(element);
    return element instanceof HTMLElement
      ? { left: box.left + element.clientLeft, width: element.clientWidth }
      : box;
  };
  const within = (found) => {
    for (const one of found) {
      const cells = one.kind === row ? cellsOf(one.element) : [];
      const boxes = one.kind in holds ? [one.element] : cells;
      if (one.kind === row) {
        filled(one);
      }
      for (const box of boxes) {
        const held = [];
        walk(box, one.frames && holdsMost(box), held);
        const column = columnOf(held);
        const edges = inside(box);
        const whole = (each) =>
          each.box.left <= edges.left + slack &&
          each.box.left + each.box.width >= edges.left + edges.width - slack;
        if (column !== undefined) {
          const where = `the column inside ${holds[one.kind] ?? "the cell"} it is in`;
          judge(held, column, { whole, where, cure: inner });
        }
        within(held);
      }
    }
  };

  // The window's own line: edge to edge, or, where the column itself
  // stands further in than the inset, within the inset of each edge of the
  // window and past the column on both sides. On a phone, where the column
  // is nearly the window, only edge to edge is such a line: a block a
  // little wider or a little narrower than the words is neither.
  const wholeBy = (edges, { box }) =>
    bleeds(box) ||
    (edges.left > inset &&
      box.left <= inset &&
      box.left + box.width >= across - inset &&
      box.left + box.width > edges.left + edges.width + slack);
  // A frame that takes the window's line is a band, painted a little in
  // from its edges, and is looked into as one painted edge to edge is:
  // the page is walked again with each such band opened, one more a
  // pass, until none is left: a band once opened is never a frame
  // again, so each pass but the last opens one the page still held.
  const settled = () => {
    for (;;) {
      const found = [];
      walk(main, true, found);
      const column = columnOf(found);
      const band =
        column && found.find((one) => one.kind === "a frame" && wholeBy(column, one));
      if (!band) {
        return { found, column };
      }
      opened.add(band.element);
    }
  };
  const top = settled();
  if (top.column === undefined) {
    return ["a <main> holding words, a table or a drawing, for its column to be measured"];
  }
  judge(top.found, top.column, {
    whole: (one) => wholeBy(top.column, one),
    where: "the page's column",
    cure: "set every block of a page to read on the column's two edges, or across the whole window",
  });
  within(top.found);
  missing.push(...[...off].slice(0, 4));
  missing.push(...[...short].slice(0, 4));
  return missing;
})()
