// The gate's probe of a page to read's one column (checks.md), run as
// gate.js is: whole, as one expression in the page as published, at each
// width. It answers with each block that leaves the column (rulings.md,
// Measure, Grid and Space), each in a line saying what to do, and an empty
// answer passes. A page to read sets its words, its tables, its drawings
// and its things side by side on one column: all begin on its left edge
// and end on its right. The only other width is the window's own, edge to
// edge, for a drawing, a table, a rule or a band that needs the whole
// screen, so nothing sits a little wider or a little narrower than the
// words. A main in which it finds nothing to measure is told so, never
// passed. An interface has no column and answers nothing. It ends without a
// semicolon, since an eval asked for one expression answers nothing for a
// statement.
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

  // Each block of the page's column, the outermost that draws: words, a
  // table, a drawing, a part that scrolls sideways in its own line, things
  // set side by side, and a frame. A plain box that only holds others is
  // looked into, and so is each box that would hide the page behind it: a
  // band painted across the window, whose words still sit on the column,
  // a sheet that holds nine in ten of the letters the page shows, whether
  // it is painted or scrolls, a box that clips, which a reader can't
  // scroll, and one with no box of its own. A frame on the column that
  // holds most of a short page is a frame still. A list laid out as a row
  // is things side by side before it is words, and a box set in a line is
  // a run of words unless it is a row of cards, told from a button or a
  // chip by a cell that holds words set as a block. A box looked into
  // that holds no block and has words set straight in it is words.
  const blocks = [];
  const opened = new Set();
  const bleeds = (box) => box.left <= slack && box.left + box.width >= across - slack;
  // The letters an element shows: what a script, a sheet of styles or a
  // hidden part holds is none of the page's words.
  const counted = new Map();
  const letters = (element) => {
    if (!counted.has(element)) {
      let count = 0;
      const texts = page.createTreeWalker(element, NodeFilter.SHOW_TEXT);
      for (let node = texts.nextNode(); node !== null; node = texts.nextNode()) {
        count += shown(node.parentElement) ? node.data.trim().length : 0;
      }
      counted.set(element, count);
    }
    return counted.get(element);
  };
  const shownLetters = letters(main);
  const holdsMost = (element) => letters(element) * 2 > shownLetters;
  const sheet = (element) => letters(element) * 10 >= shownLetters * 9;
  const scrolls = (element, style) =>
    ["auto", "scroll"].includes(style.overflowX) && !sheet(element);
  const cardRow = (element) =>
    sideBySide(element) &&
    cellsOf(element).some((cell) => cell.matches(words) || cell.querySelector(words) !== null);
  const says = (element) =>
    [...element.childNodes].some((node) => node.nodeType === 3 && node.data.trim() !== "");
  const walk = (parent, framesThePage) => {
    for (const child of [...parent.children].filter(flows)) {
      const box = laid(child);
      const style = look(child);
      const block = (kind) => blocks.push({ element: child, kind, box });
      const scrolling = scrolls(child, style);
      if (framesThePage && child.matches(furniture)) {
        // The page's own head, nav or foot.
      } else if (style.display === "contents") {
        walk(child, framesThePage);
      } else if (child.matches(pictures)) {
        if (box.width >= least && box.height >= least) {
          block("a drawing");
        }
      } else if ((style.display.startsWith("inline") && !cardRow(child)) || box.width <= 1) {
        // A run of words in a line, or what is kept for a screen reader.
      } else if (child.localName === "hr") {
        // A rule cuts what overflows it by the browser's own sheet.
        block("words");
      } else if (child.matches("table") || (scrolling && child.querySelector("table"))) {
        block("a table");
      } else if (scrolling) {
        block("a part that scrolls");
      } else if (child.matches(lists) && sideBySide(child)) {
        block("things side by side");
      } else if (child.matches(words)) {
        block("words");
      } else if (sideBySide(child)) {
        block("things side by side");
      } else if (framed(child) && !bleeds(box) && !sheet(child) && !opened.has(child)) {
        block("a frame");
      } else {
        const before = blocks.length;
        walk(child, framesThePage && holdsMost(child));
        if (blocks.length === before && says(child)) {
          block("words");
        }
      }
    }
  };

  // The column is where most of the page's words are set, by their
  // letters; a page of drawings alone has the one most of them share.
  const key = ({ box }) => `${Math.round(box.left)}:${Math.round(box.left + box.width)}`;
  const columnOf = () => {
    const weights = new Map();
    const said = blocks.filter(({ kind }) => kind === "words");
    for (const one of said.length > 0 ? said : blocks) {
      const weight = one.kind === "words" ? letters(one.element) : 1;
      weights.set(key(one), (weights.get(key(one)) ?? 0) + weight);
    }
    const most = Math.max(0, ...weights.values());
    return blocks.find((one) => weights.get(key(one)) === most)?.box;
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
  // the page is walked again with each such band opened, until none is
  // left.
  const settled = () => {
    for (;;) {
      blocks.length = 0;
      walk(main, true);
      const found = columnOf();
      const band =
        found && blocks.find((one) => one.kind === "a frame" && wholeBy(found, one));
      if (!band) {
        return found;
      }
      opened.add(band.element);
    }
  };
  const column = settled();
  if (column === undefined) {
    return ["a <main> holding words, a table or a drawing, for its column to be measured"];
  }
  const columnRight = column.left + column.width;
  const whole = (one) => wholeBy(column, one);
  const rule = ({ element }) => element.localName === "hr";
  // Words set centred, a rule and an ornament may sit narrower on the
  // column's own axis: a line composed on the centre is no second edge.
  const centred = ({ element, kind, box }) =>
    kind === "words" &&
    (rule({ element }) || look(element).textAlign === "center") &&
    box.left >= column.left - slack &&
    Math.abs(box.left + box.width / 2 - (column.left + column.width / 2)) <= slack;
  const onColumn = ({ box }) =>
    Math.abs(box.left - column.left) <= slack &&
    Math.abs(box.left + box.width - columnRight) <= slack;
  const acrossAll = (one) => (one.kind !== "words" || rule(one)) && whole(one);
  const astray = blocks.filter((one) => !onColumn(one) && !centred(one) && !acrossAll(one));
  const off = new Set();
  for (const { element, kind, box } of astray) {
    off.add(
      `${kind} ("${quoted(element)}") is ${Math.round(box.width)} px wide, ` +
        `${Math.round(box.left)} px in, where the page's column is ` +
        `${Math.round(column.width)} px wide, ${Math.round(column.left)} px in: set every ` +
        "block of a page to read on the column's two edges, or across the whole window",
    );
  }
  missing.push(...[...off].slice(0, 4));

  // Things side by side fill their rows: a last row holding fewer of the
  // same things leaves the rest of it blank paper.
  const short = new Set();
  for (const { element, kind } of blocks.filter((one) => one.kind === "things side by side")) {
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
  }
  missing.push(...[...short].slice(0, 4));
  return missing;
})()
