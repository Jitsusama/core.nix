// The gate's probe of a page to read's one column (checks.md), run as
// gate.js is: whole, as one expression in the page as published, at each
// width. It answers with each block that leaves the column (rulings.md,
// Measure, Grid and Space), each in a line saying what to do, and an empty
// answer passes. A page to read sets its words, its tables, its drawings
// and its things side by side on one column: all begin on its left edge
// and end on its right. The only other width is the window's own, edge to
// edge, for a drawing, a table, a rule or a band that needs the whole
// screen. The same holds inside each box that draws edges of its own: a
// frame, a card in a row and a part that scrolls each hold one column,
// and words set straight in a box are measured where that box sets them.
// A main with nothing to measure is told so, never passed. An interface
// has no column and answers nothing. It ends without a semicolon, since
// an eval asked for one expression answers nothing for a statement.
(() => {
  const page = document;
  const root = page.documentElement;
  if (root.dataset.kind === "interface") {
    return [];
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
  const clipped = (text) => text.replace(/\s+/gu, " ").replaceAll('"', "'").trim().slice(0, 40);
  const quoted = (element) => clipped(element.textContent) || element.localName;
  // A box as laid out, before any transform, so a part still arriving by
  // its motion isn't taken for one the layout moved (layout.js). An offset
  // is told from inside the border of what it is an offset in, so each
  // such border is added on the way out, the body's apart: a browser
  // tells what stands in a body from outside its border already.
  const laid = (element) => {
    if (!(element instanceof HTMLElement)) {
      const { x, y, width, height } = element.getBoundingClientRect();
      return { left: x + scrollX, top: y + scrollY, width, height };
    }
    let [left, top] = [0, 0];
    for (let at = element; at !== null; at = at.offsetParent) {
      const counted = at === element || at === page.body;
      left += at.offsetLeft + (counted ? 0 : at.clientLeft);
      top += at.offsetTop + (counted ? 0 : at.clientTop);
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
  // what is placed out of the page's flow hold no block of its column. A
  // head, a nav and a foot hold none where they frame the whole page: in
  // main itself, or in a box that holds most of its letters. Among the
  // page's words each is a block like any other: no tag frees a block
  // from the column. A box with no box of its own flows as what it holds.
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
  const kids = (parent) => [...parent.children].filter(flows);
  const cellsOf = (parent) =>
    [].concat(
      ...kids(parent).map((kid) => (look(kid).display === "contents" ? cellsOf(kid) : [kid])),
    );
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
  // painted across the window, a box that clips, one that could scroll
  // and has nothing to, and one with no box of its own. A part that
  // scrolls is a table's where a table is all it holds. A list laid out
  // as a row is things side by side before it is words, and a box set in
  // a line is a run of words unless it holds a block: a table, a drawing
  // or words set as one. Words set straight in a box that is looked into
  // are words too, measured inside that box's border and padding.
  const opened = new Set();
  const bleeds = (box) => box.left <= slack && box.left + box.width >= across - slack;
  const big = (element) => Math.min(laid(element).width, laid(element).height) >= least;
  const blocky = (cell) =>
    cell.matches(words) ||
    cell.querySelector(`${words}, table`) !== null ||
    [cell, ...cell.querySelectorAll(pictures)].some((one) => one.matches(pictures) && big(one));
  const tabled = (element) => {
    const held = cellsOf(element);
    return held.length === 1 && held[0].matches("table");
  };
  // The letters set straight in a box, in no block of their own, and
  // where the box sets them: inside its border and its padding.
  // A run in a line and a box with no box of its own are read through,
  // so a block one of them holds is never loose words, and words count
  // where what they are set in shows.
  const through = ["inline", "contents"];
  const strayed = (element) =>
    [...element.childNodes]
      .map((node) => {
        if (node instanceof Text) {
          return shown(boxed(element)) ? node.data : "";
        }
        const run = node instanceof Element && through.includes(look(node).display);
        return run && !node.matches(apart) ? strayed(node) : "";
      })
      .join(" ");
  const loose = (element) => strayed(element).replace(/\s+/gu, "").length;
  const inside = (element) => {
    const box = laid(element);
    return element instanceof HTMLElement && element.clientWidth > 0
      ? { ...box, left: box.left + element.clientLeft, width: element.clientWidth }
      : box;
  };
  const contentOf = (element) => {
    const style = look(element);
    const pad = (side) => Number.parseFloat(style[side]) || 0;
    const edges = inside(element);
    const [left, right] = [pad("paddingLeft"), pad("paddingRight")];
    return { ...edges, left: edges.left + left, width: edges.width - left - right };
  };
  const ownWords = (element) => {
    const [own, quote] = [loose(element), clipped(strayed(element))];
    const one = { element, kind: "words", box: contentOf(element), frames: false, own, quote };
    return own > 0 ? [one] : [];
  };
  const row = "things side by side";
  const walk = (children, framesThePage, found) => {
    for (const child of children) {
      const box = laid(child);
      const style = look(child);
      const block = (kind, at = box) =>
        found.push({ element: child, kind, box: at, frames: framesThePage });
      const scrolling =
        ["auto", "scroll"].includes(style.overflowX) && child.scrollWidth - child.clientWidth > 1;
      const table = child.matches("table") || style.display === "inline-table";
      const inLine = style.display.startsWith("inline") && !table;
      if (framesThePage && child.matches(furniture) && !holdsMost(child)) {
        // The page's own head, nav or foot, unless it holds most of the page.
      } else if (style.display === "contents") {
        walk(kids(child), framesThePage, found);
      } else if (child.matches(pictures) && big(child)) {
        block("a drawing");
      } else if (child.matches(pictures) || (inLine && !blocky(child)) || box.width <= 1) {
        // A mark, a run of words in a line, or what is kept for a screen reader.
      } else if (button(child) && !opened.has(child)) {
        block("a frame", framed(child) || painted(style) ? box : contentOf(child));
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
        walk(kids(child), framesThePage && holdsMost(child), found);
        found.push(...(style.display === "inline" ? [] : ownWords(child)));
      }
    }
  };

  // The column is where most of the words are set, by their letters;
  // drawings alone have the one most of them share. A rule has no
  // letters and chooses no column while anything else stands beside it.
  const key = ({ box }) => `${Math.round(box.left)}:${Math.round(box.left + box.width)}`;
  const rule = ({ element }) => element.localName === "hr";
  const columnOf = (found) => {
    const weights = new Map();
    const worded = found.filter((one) => one.kind === "words" && !rule(one));
    const ruleless = found.filter((one) => !rule(one));
    const voters = [worded, ruleless, found].find((some) => some.length > 0) ?? [];
    for (const one of voters) {
      const weight = one.kind === "words" ? (one.own ?? letters(one.element)) : 1;
      weights.set(key(one), (weights.get(key(one)) ?? 0) + weight);
    }
    const heaviest = Math.max(0, ...weights.values());
    return voters.find((one) => weights.get(key(one)) === heaviest)?.box;
  };
  // The one line words set, where they set one: its two ends, told from
  // the element's own left as laid out, as a box is.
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
    const from = laid(element).left - element.getBoundingClientRect().left;
    const ends = () => ({ left: only.left + from, right: only.right + from });
    return rows.length === 1 ? ends() : undefined;
  };

  // What one line draws: words' own two ends, unless they stand beside
  // a drawing in one block, and the box of a button or a chip. A button
  // is a control that holds one line and no block, whatever lays out its
  // mark and its label, and one that draws no frame, a picture behind
  // it and an outline counted as one, is read inside its padding, where
  // they stand. A chip is a frame that holds the same and is as wide as
  // it would be left to itself and no wider, its mark counted: a framed
  // note set to a width of its own, a least one too, is a frame. The
  // width a box would take is asked of the browser through its style, and
  // the style is put back to the letter, with no motion begun either way.
  const controls = "a, button, summary, label";
  const bare = (element) => {
    const held = [];
    walk(kids(element), false, held);
    return held.every((one) => one.own !== undefined) && lineOf(element) !== undefined;
  };
  const button = (element) => element.matches(controls) && bare(element);
  const painted = (style) => style.backgroundImage !== "none" || style.outlineStyle !== "none";
  const free = ["transition: none", "inline-size: max-content", "min-inline-size: 0"];
  const hugs = (element, box) => {
    const was = element.getAttribute("style");
    element.style.cssText += free.map((one) => `;${one} !important`).join("");
    const alone = element.offsetWidth;
    element.style.cssText = was ?? "";
    element.style.setProperty("transition", "none", "important");
    element.getBoundingClientRect();
    if (was !== null) {
      element.setAttribute("style", was);
    } else if (element.hasAttribute("style")) {
      element.removeAttribute("style");
    }
    return box.width <= alone + slack;
  };
  const pictured = (element) => [...element.querySelectorAll(pictures)].some(big);
  const chip = ({ element, kind, box }) =>
    kind === "a frame" && bare(element) && (element.matches(controls) || hugs(element, box));
  const drawn = (one) => {
    if (one.kind === "words" && one.element.localName !== "hr") {
      return one.own === undefined && pictured(one.element) ? undefined : lineOf(one.element);
    }
    return chip(one) ? { left: one.box.left, right: one.box.left + one.box.width } : undefined;
  };

  // What leaves a column, each in a line. Words set centred, a rule and
  // an ornament may sit narrower on the column's own axis: a line
  // composed on the centre is no second edge. One line inside the
  // column that begins on its left edge, ends on its right or sits on
  // its axis is none either, whatever box it is set in. What is not
  // words may run across the whole of what holds the column.
  const off = new Map();
  const noted = (lines, line) => lines.set(line, (lines.get(line) ?? 0) + 1);
  const judge = (found, column, { whole, where, cure, tracks = [] }) => {
    const columnRight = column.left + column.width;
    const near = (one, other) => Math.abs(one - other) <= slack;
    const centred = ({ element, kind, box }) =>
      kind === "words" &&
      (rule({ element }) || look(element).textAlign === "center") &&
      box.left >= column.left - slack &&
      near(box.left + box.width / 2, column.left + column.width / 2);
    const aLine = (one) => {
      const line = drawn(one);
      const edge = (at) => near(line.left, at.left) || near(line.right, at.left + at.width);
      return (
        line !== undefined &&
        line.left >= column.left - slack &&
        line.right <= columnRight + slack &&
        ([column, ...tracks].some(edge) ||
          near((line.left + line.right) / 2, column.left + column.width / 2))
      );
    };
    const onColumn = ({ box }) =>
      near(box.left, column.left) && near(box.left + box.width, columnRight);
    const acrossAll = (one) => (one.kind !== "words" || rule(one)) && whole(one);
    for (const one of found) {
      if (!(onColumn(one) || centred(one) || acrossAll(one) || aLine(one))) {
        const quote = one.quote ?? quoted(one.element);
        noted(
          off,
          `${one.kind} ("${quote}") is ${Math.round(one.box.width)} px wide, ` +
            `${Math.round(one.box.left)} px in, where ${where} is ` +
            `${Math.round(column.width)} px wide, ${Math.round(column.left)} px in: ${cure}`,
        );
      }
    }
  };

  // Things side by side fill their rows: a last row holding fewer of the
  // same things leaves the rest of it blank paper.
  const short = new Map();
  const filled = ({ element, kind }) => {
    const lines = linesOf(element);
    const full = lines.reduce((best, cells) => (cells.length > best.length ? cells : best), []);
    const width = Math.max(...full.map((cell) => laid(cell).width));
    const alike = (cell) => laid(cell).width <= width * 1.15 && laid(cell).width * 1.15 >= width;
    const left = lines.find((cells) => cells.length < full.length && cells.every(alike));
    if (full.every(alike) && left !== undefined) {
      noted(
        short,
        `${kind} ("${quoted(left[0])}") leave ${left.length} in a row of ${full.length}: ` +
          "make the count fill its rows, or let the last span the row",
      );
    }
  };

  // Each box that draws edges of its own holds a column of its own, and
  // so do the boxes inside it: a frame and a part that scrolls by what
  // they hold inside their borders, their own loose words among it, and
  // a row by each of its cells that stands beside another. A cell is
  // read as any block is before it is looked into: one that is words, a
  // table or a drawing is that block whole, and one that lays out a row
  // of its own is a row, as a frame or a part that scrolls is where it
  // lays its own out side by side. The cells that stand alone in their
  // lines are stacked as a page's blocks are, and share one column: one
  // pair side by side frees no page laid out in a grid from the rule. A
  // button or a chip alone in its line chooses no column of that stack:
  // it is a line on that column, or on the row's own edges where nothing
  // else stacks, and a line may begin or end where a cell beside another,
  // or a block in one, does. What is not words may run across such a box.
  const holds = { "a frame": "the frame", "a part that scrolls": "the part that scrolls" };
  const inner = "set every block inside it on that column, or across the whole of it";
  const insideOf = (name) => `the column inside ${name} it is in`;
  const rowsOf = (one) => {
    const lines = linesOf(one.element);
    const beside = [].concat(...lines.filter((cells) => cells.length > 1));
    const tracks = [];
    const scopes = beside.map((cell) => {
      const held = [];
      walk([cell], one.frames && holdsMost(cell), held);
      tracks.push(laid(cell), ...held.map((each) => each.box));
      return { box: cell, held, where: insideOf("the cell") };
    });
    const stacked = [];
    const alone = [].concat(...lines.filter((cells) => cells.length === 1));
    walk(alone, one.frames && holdsMost(one.element), stacked);
    const where = "the column of the blocks stacked with it";
    return [...scopes, { box: one.element, held: stacked, where, tracks }];
  };
  const heldIn = (one) => {
    if (one.kind === row || (one.kind in holds && sideBySide(one.element))) {
      return rowsOf(one);
    }
    if (!(one.kind in holds)) {
      return [];
    }
    const held = [];
    walk(kids(one.element), one.frames && holdsMost(one.element), held);
    held.push(...ownWords(one.element));
    return [{ box: one.element, held, where: insideOf(holds[one.kind]) }];
  };
  const within = (found) => {
    for (const one of found) {
      if (one.kind === row) {
        filled(one);
      }
      for (const { box, held, where, tracks } of heldIn(one)) {
        const lone = tracks && held.length > 0 ? contentOf(box) : undefined;
        const column = columnOf(tracks ? held.filter((each) => !chip(each)) : held) ?? lone;
        const edges = inside(box);
        const whole = (each) =>
          each.box.left <= edges.left + slack &&
          each.box.left + each.box.width >= edges.left + edges.width - slack;
        if (column !== undefined) {
          judge(held, column, { whole, where, cure: inner, tracks });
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
  // pass, until none is left: a band once opened is never a frame again.
  const settled = () => {
    for (;;) {
      const found = [];
      walk(kids(main), true, found);
      found.push(...ownWords(main));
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
  // Four of each are said, each with how many blocks say the same, and
  // how many more wait behind them, so a page of like cards isn't taken
  // for mended four at a time.
  const told = 4;
  const capped = (lines, [one, many]) => {
    const all = [...lines].map(([line, count]) =>
      count > 1 ? `${line} (and ${count - 1} more like it)` : line,
    );
    const rest = [...lines.values()].slice(told).reduce((sum, count) => sum + count, 0);
    const more = rest > 0 ? [`and ${rest} more ${rest === 1 ? one : many}: mend these first`] : [];
    return [...all.slice(0, told), ...more];
  };
  return [
    ...capped(off, ["leaves its column", "leave their column"]),
    ...capped(short, ["row left part empty", "rows left part empty"]),
  ];
})()
