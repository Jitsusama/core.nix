// The gate's second probe (checks.md), beside gate.js and run the same way:
// whole, as one expression in the page as published, at each width and in
// each look. It answers with where the page's layout doesn't hold
// (rulings.md's Layout That Holds), each in a line saying what to do, and an
// empty answer passes. It measures rows of things set side by side, then
// opens each fold and closes it again, so run it on a page nobody is
// reading. It ends without a semicolon, since an eval asked for one
// expression answers nothing for a statement.
(async () => {
  const missing = [];
  const page = document;
  const main = page.querySelector("main");
  if (main === null) {
    return ["a <main> holding the page's own part, for its layout to be measured"];
  }
  const shown = (element) => element?.isConnected === true && element.checkVisibility();
  // A box's name is its text as a screen reader hears it, as gate.js reads
  // a heading: text nodes trimmed and joined by a space, aria-hidden left out.
  const named = (element) => {
    const walker = page.createTreeWalker(element, NodeFilter.SHOW_TEXT);
    const words = [];
    while (walker.nextNode()) {
      if (walker.currentNode.parentElement.closest('[aria-hidden="true"]') === null) {
        words.push(walker.currentNode.textContent.trim());
      }
    }
    return words.filter((word) => word !== "").join(" ");
  };
  const quoted = (element) => named(element).slice(0, 40) || element.localName;
  const inline = (element) => getComputedStyle(element).display.startsWith("inline");

  // Things set side by side are a row: two or more of a grid's or a flex
  // line's children, of about one width, each holding words, none over
  // another. A row holds its shape by layout: framed ones end level, the
  // parts of alike ones (state, title, figure, line, fold) sit on one line
  // across the row, and none is squeezed under 256 px, where a phone takes
  // one to a row. A cell is squeezed only when its text takes more than
  // one line there, or is cut or spills: one under 256 px because its
  // words are, as a wrapping row of links set at their own width, holds
  // them on one line and loses nothing. A row
  // inside a drawing, a table, the head or a dialog is the drawing's own
  // business. Boxes are measured as laid out, before any transform, so a
  // part still arriving by its motion isn't taken for one the layout moved.
  const laid = (element) => {
    if (!(element instanceof HTMLElement)) {
      const edges = element.getBoundingClientRect();
      return { left: edges.left + scrollX, top: edges.top + scrollY, width: 0, height: 0 };
    }
    let left = 0;
    let top = 0;
    for (let at = element; at !== null; at = at.offsetParent) {
      left += at.offsetLeft;
      top += at.offsetTop;
    }
    return { left, top, width: element.offsetWidth, height: element.offsetHeight };
  };
  const holdsWords = (element) =>
    shown(element) && !inline(element) && element.textContent.trim().length >= 30;
  const unpainted = ["rgba(0, 0, 0, 0)", "transparent"];
  const framed = (element) => {
    const look = getComputedStyle(element);
    return (
      !unpainted.includes(look.backgroundColor) ||
      look.boxShadow !== "none" ||
      [look.borderLeftWidth, look.borderRightWidth, look.borderBottomWidth].some(
        (width) => Number.parseFloat(width) > 0,
      )
    );
  };
  const apart = (cells) => {
    const spans = cells.map(laid).sort((one, other) => one.left - other.left);
    return spans.every(
      (span, at) => at === 0 || span.left >= spans[at - 1].left + spans[at - 1].width - 1,
    );
  };
  const rowsOf = (parent) => {
    const lines = [];
    for (const child of [...parent.children].filter(holdsWords)) {
      const { top } = laid(child);
      const line = lines.find((held) => Math.abs(held.top - top) <= 2);
      if (line === undefined) {
        lines.push({ top, cells: [child] });
      } else {
        line.cells.push(child);
      }
    }
    return lines
      .map((line) => line.cells)
      .filter((cells) => {
        const widths = cells.map((cell) => cell.offsetWidth);
        const alike = Math.max(...widths) <= Math.min(...widths) * 1.15;
        return cells.length > 1 && alike && apart(cells);
      });
  };
  // A cell is squeezed when what it shows is set on more than one line, or
  // when what it holds is wider than its box, cut or spilling rather than
  // wrapped. Only a cell whose words all sit on one line, and fit, is let
  // through. Each piece of text gives a box per line, and so does each
  // picture, and a box starting below another's middle, its own middle below
  // that one's foot, is on a later line, however tight the lines are set or
  // their faces and sizes differ; a tall icon set top-aligned beside words
  // starts with them, on their line.
  // Parts stacked one under another count as lines too: a narrow cell
  // holding two of them, or a picture over its caption, is as squeezed as
  // one whose words wrap. A picture is one line whatever it draws inside,
  // so its own labels and pictures are no lines of the cell's. Text kept
  // for a screen reader alone (the kit's .sr, or set off the screen), text
  // in a panel shut to no height or a closed fold, and text not set visible
  // are no part of what a cell shows, so none is a line or a spill: a box a
  // pixel or less across or tall that
  // cuts what overflows it hides what it holds, and visibility is read off
  // the text's own box, since a part set visible shows inside a hidden one.
  // A box set as its contents draws no box of its own, and one that lets
  // its overflow show draws its words, so neither hides them. What spills
  // is read from where the shown words are drawn, past the cell's edges or
  // a part's in it that cuts what overflows, as an ellipsis does, so a
  // hidden tip wider than the cell spills nothing.
  const pictures = "img, svg, picture, video, canvas, iframe";
  const cutsAway = (part) => {
    const box = part.getBoundingClientRect();
    const style = getComputedStyle(part);
    return (
      style.display !== "contents" &&
      style.overflow !== "visible" &&
      (box.width <= 1 || box.height <= 1)
    );
  };
  // What a page hides by its own rules, a [hidden] or a fold, is read as the page draws it, from
  // the nearest part that draws a box, since one set as its contents has none to ask; and a fold
  // closed inside another closed one shows nothing, its name included.
  const drawsBox = (element) => {
    let part = element;
    while (part.parentElement !== null && getComputedStyle(part).display === "contents") {
      part = part.parentElement;
    }
    // It reads a part's skipped contents off its ancestors alone, so a part hidden until found,
    // whose own contents are skipped, is asked of itself.
    return part.checkVisibility() && getComputedStyle(part).contentVisibility !== "hidden";
  };
  const inSight = (cell, element) => {
    if (getComputedStyle(element).visibility !== "visible" || !drawsBox(element)) {
      return false;
    }
    const shut = "details:not([open])";
    const folded = (fold) => fold.parentElement?.closest(shut) ?? null;
    for (let fold = element.closest(shut); fold !== null; fold = folded(fold)) {
      if (element.closest("summary")?.parentElement !== fold) {
        return false;
      }
    }
    for (let part = element; part !== null && part !== cell; part = part.parentElement) {
      if (cutsAway(part)) {
        return false;
      }
    }
    return true;
  };
  const past = (box, edges) => box.left < edges.left - 1 || box.right > edges.right + 1;
  const onScreen = (box) => {
    const across = page.documentElement.clientWidth;
    const above = box.bottom + scrollY <= 0;
    return box.width > 0 && box.height > 0 && box.right > 0 && box.left < across && !above;
  };
  // The boxes of what `cell` shows, and whether a part between some shown
  // words and the cell cuts them off at its edge.
  const shownBoxes = (cell) => {
    const walker = page.createTreeWalker(cell, NodeFilter.SHOW_TEXT);
    const drawnBoxes = [];
    let cut = false;
    const range = page.createRange();
    while (walker.nextNode()) {
      const holder = walker.currentNode.parentElement;
      if (holder.closest(pictures) === null && inSight(cell, holder)) {
        range.selectNodeContents(walker.currentNode);
        const boxes = [...range.getClientRects()].filter(onScreen);
        drawnBoxes.push(...boxes);
        for (let part = holder; !cut && part !== cell; part = part.parentElement) {
          const style = getComputedStyle(part);
          const cuts = style.display !== "contents" && style.overflowX !== "visible";
          cut = cuts && boxes.some((box) => past(box, part.getBoundingClientRect()));
        }
      }
    }
    for (const picture of cell.querySelectorAll(pictures)) {
      if (picture.parentElement.closest(pictures) === null && inSight(cell, picture)) {
        drawnBoxes.push(picture.getBoundingClientRect());
      }
    }
    return { boxes: drawnBoxes.filter(onScreen), cut };
  };
  const middle = (box) => box.top + box.height / 2;
  // How `cell` is squeezed, said as the line names it, or nothing when it isn't.
  const squeezes = (cell) => {
    const { boxes: drawn, cut } = shownBoxes(cell);
    const edges = cell.getBoundingClientRect();
    const later = (box) =>
      drawn.some((other) => other.top >= middle(box) && middle(other) > box.bottom);
    if (cut) {
      return "its words cut short";
    }
    if (drawn.some((box) => past(box, edges))) {
      return "its words spilling past it";
    }
    return drawn.some(later) ? "its words on more than one line" : "";
  };
  const laysOut = ["grid", "inline-grid", "flex", "inline-flex"];
  const rows = [main, ...main.querySelectorAll("*")]
    .filter(
      (parent) =>
        laysOut.includes(getComputedStyle(parent).display) &&
        parent.closest("svg, table, header, nav, dialog, pre") === null,
    )
    .reduce((all, parent) => all.concat(rowsOf(parent)), []);
  const uneven = new Set();
  for (const cells of rows) {
    const heights = cells.map((cell) => cell.offsetHeight);
    const widest = Math.max(...cells.map((cell) => cell.offsetWidth));
    const shapes = cells.map((cell) => [...cell.children].map((part) => part.localName).join());
    if (cells.some(framed) && Math.max(...heights) - Math.min(...heights) > 1.5) {
      uneven.add(
        `framed things side by side end at different heights ("${quoted(cells[0])}"): ` +
          "level them by layout, a grid row each stretches to, never padding",
      );
    } else if (cells[0].children.length > 1 && shapes.every((shape) => shape === shapes[0])) {
      const astray = [...cells[0].children].find((_part, at) => {
        const tops = cells.map((cell) => laid(cell.children[at]).top);
        return Math.max(...tops) - Math.min(...tops) > 2;
      });
      if (astray !== undefined) {
        const where = named(astray).length > 2 ? astray : cells[0];
        uneven.add(
          `the parts of things side by side don't line up ("${quoted(where)}"): ` +
            "put each part on one line across the row with subgrid",
        );
      }
    }
    const squeezed = widest < 256 ? cells.find((cell) => squeezes(cell) !== "") : undefined;
    if (squeezed !== undefined) {
      uneven.add(
        `${cells.length} side by side at ${Math.round(widest)} px each ("${quoted(squeezed)}", ` +
          `${squeezes(squeezed)}), squeezed under 256 px: drop a column, one to a row on a phone`,
      );
    }
  }
  missing.push(...[...uneven].slice(0, 4));

  // Opening a fold never reflows the page: it grows only itself, downward,
  // or opens over the page in a side sheet. Each closed <details>, and each
  // button that expands what it controls, is opened in turn, every box in
  // <main> measured before and after, and closed again. Above it nothing
  // moves; beside it nothing resizes or moves; below it things only move
  // down; what holds it may grow taller but never wider.
  const boxes = [...main.querySelectorAll("*")]
    .filter(
      (element) => shown(element) && element.closest("svg, dialog") === null && !inline(element),
    )
    .slice(0, 3000);
  const folds = [
    ...main.querySelectorAll("details:not([open]), button[aria-expanded='false'][aria-controls]"),
  ]
    .filter(shown)
    .slice(0, 24);
  // It waits for the motion of an opening or a closing to settle: for the
  // animations the page lists, a second at most, and then until the page's
  // own part, every <details> in it and what each button opens lie the same
  // four readings running, which it says it found or didn't. A fold's own
  // growing is in no list a page can read, and a fold read while a tall one
  // before it was still closing was said to move, on 15 December 2026. A
  // tab that isn't drawn is given no frames, so a reading comes on a timer
  // too and the wait always ends. Motion that begins late, as after a
  // delay, reads as rest: the second opening of each fold is what meets it.
  const frame = () =>
    new Promise((done) => {
      requestAnimationFrame(() => done());
      setTimeout(done, 50);
    });
  const moving = [
    main,
    ...main.querySelectorAll("details"),
    ...folds.map((fold) => page.getElementById(fold.getAttribute("aria-controls") ?? "")),
  ].filter((element) => element !== null);
  const lie = () =>
    moving
      .map((element) => laid(element))
      .map((box) => `${box.left} ${box.top} ${box.width} ${box.height}`)
      .join(" ");
  const settled = async () => {
    const ends = performance.now() + 1000;
    await Promise.race([
      Promise.all(page.getAnimations().map((motion) => motion.finished.catch(() => null))),
      new Promise((done) => setTimeout(done, 1000)),
    ]);
    const seen = [lie()];
    const rests = () => {
      const last = seen.slice(-4);
      return last.length > 3 && last.every((one) => one === last[0]);
    };
    while (!rests() && (seen.length < 4 || performance.now() < ends)) {
      await frame();
      seen.push(lie());
    }
    return rests();
  };
  // Three pixels of slack, since a fold closing leaves a pixel or two of its
  // motion behind, which no reader sees.
  const moved = (before, after) =>
    ["left", "top", "width", "height"].filter((side) => Math.abs(before[side] - after[side]) > 3);
  const close = (fold, dialogs) => {
    for (const dialog of page.querySelectorAll("dialog[open]")) {
      if (!dialogs.has(dialog)) {
        dialog.close();
      }
    }
    if (fold.localName === "details") {
      fold.open = false;
    } else if (fold.getAttribute("aria-expanded") === "true") {
      fold.click();
    }
  };
  const trial = async (fold) => {
    const was = new Map(boxes.map((element) => [element, laid(element)]));
    const opened =
      fold.localName === "details" ? fold : page.getElementById(fold.getAttribute("aria-controls"));
    const dialogs = new Set(page.querySelectorAll("dialog[open]"));
    if (fold.localName === "details") {
      fold.open = true;
    } else {
      fold.click();
    }
    const opens = await settled();
    const grown = opened === null || !shown(opened) ? null : laid(opened);
    const from = grown?.top;
    // Whether a box stood above the fold, or level with its top beside it.
    // A box level with its top and under it, as the next thing after a
    // panel that was shut to nothing, is below it, free to move down.
    const above = (then) => {
      if (then.top < from - 1) {
        return true;
      }
      const level = then.top < from + 1;
      const under = then.left < grown.left + grown.width && then.left + then.width > grown.left;
      return level && !under;
    };
    // What stood beside it as it opened: begun above its top and running
    // past it, and not holding it. Anything inside one of these that moves
    // is a neighbour reflowing, such as the parts of the next card over.
    const beside = boxes.filter((element) => {
      const then = was.get(element);
      return (
        grown !== null &&
        !element.contains(opened) &&
        !opened.contains(element) &&
        above(then) &&
        then.top + then.height > from + 1
      );
    });
    const culprit = boxes.find((element) => {
      if (grown === null) {
        return false;
      }
      const then = was.get(element);
      const sides = moved(then, laid(element));
      if (element === opened) {
        return sides.some((side) => side !== "height");
      }
      if (fold.contains(element) || opened.contains(element)) {
        return false;
      }
      if (element.contains(opened)) {
        return sides.includes("left") || sides.includes("width");
      }
      // Above it or beside it, nothing changes, though an unframed box may
      // stretch unseen; below it, things only move down, and nothing inside
      // what stood beside it moves at all.
      if (above(then)) {
        return sides.some((side) => side !== "height") || (sides.length > 0 && framed(element));
      }
      const neighbour = beside.some((other) => other.contains(element));
      return sides.some((side) => side !== "top") || (sides.length > 0 && neighbour);
    });
    close(fold, dialogs);
    const closes = await settled();
    // Read while the page still moved, a fold's boxes say nothing true, so
    // the fold is named for that and for nothing it seemed to move.
    if (!(opens && closes)) {
      return { unread: opens ? "closes" : "opens" };
    }
    return culprit === undefined ? null : { culprit, opened };
  };
  // A box that settles late (a part kept unrendered off screen, a font)
  // can move once by itself, so a reflow counts only when a second opening
  // shows it too.
  const reflows = [];
  await folds.reduce(async (before, fold) => {
    await before;
    const seen = (await trial(fold)) && (await trial(fold));
    const asks = fold.querySelector(":scope > summary") ?? fold;
    if (seen?.unread !== undefined) {
      reflows.push(
        `the page still moves a second after "${quoted(asks)}" ${seen.unread}, ` +
          "so what opening it moves went unread: let it settle within a second",
      );
    } else if (seen !== null) {
      const what =
        seen.culprit === seen.opened ? "widens or moves it" : `moves "${quoted(seen.culprit)}"`;
      reflows.push(
        `opening "${quoted(asks)}" ${what}: let it grow only downward, or open it in a side sheet`,
      );
    }
  }, Promise.resolve());
  missing.push(...[...new Set(reflows)].slice(0, 4));
  return missing;
})()
