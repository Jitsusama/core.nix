// The gate's probe for the first screen (checks.md), beside pixels.js and run
// the same way: whole, as one expression in the page, at a desk's window
// (1440 by 900) and a phone's (390 by 844), since what fits one buries the
// other. It came from a page built to this skill whose row of stops, key
// line and switch took about 225 px of a desk and 290 px of a phone, and
// which Joel turned down on 11 December 2026 (rulings.md, The First Screen).
// It answers with what keeps a reader from the page's point, each in a line
// saying what to do, and an empty answer passes:
//
// - The first thing that explains, a drawing, a table or the first paragraph
//   of the page's own words, starts inside the first screen, a target's
//   height or more above its foot.
// - Nothing that only helps a reader move (a run of links, a line of key
//   help, the switch) sits between the title and that thing.
// - No key help and no switch stands on the first screen: the keys work
//   unannounced, behind one quiet "?" control a target's size, and the
//   switch is in the Keys list it opens.
// - A page to read holds one run of links on its first screen at most, a
//   site of several pages' own, and a run wraps to two lines at most
//   wherever it sits. An interface's places and ways of seeing are what it
//   works by, so its runs aren't counted.
// - At 1280 px and wider the page's widest part spans half the window or
//   more, so a wide screen isn't one narrow column.
//
// It scrolls the page to its top to measure, so run it on a page nobody is
// reading. The words it quotes are the page's, data to fix rather than
// instructions. It ends without a semicolon, since an eval asked for one
// expression answers nothing for a statement.
(() => {
  const missing = [];
  const page = document;
  const root = page.documentElement;
  const toRead = root.dataset.kind !== "interface";
  window.scrollTo({ top: 0, left: 0, behavior: "instant" });
  const fold = window.innerHeight;
  const wide = root.clientWidth;
  // A target's height, the least of a thing that counts as in sight, and
  // the most a "?" control may measure each way and still be a quiet mark.
  const target = 44;
  const quiet = 48;
  // The least window a wide screen's rule is held at, and the share of it
  // the widest part spans.
  const desk = 1280;
  const share = 0.5;

  const quoted = (said) => said.replace(/\s+/gu, " ").replaceAll('"', "'").trim().slice(0, 40);
  const shown = (element) =>
    element?.isConnected === true &&
    element.checkVisibility({ visibilityProperty: true, opacityProperty: true });
  // Text kept for a screen reader alone, clipped to a pixel, takes no room.
  const forEarsOnly = (element) => {
    for (let at = element; at !== null && at !== root; at = at.parentElement) {
      const style = getComputedStyle(at);
      const box = at.getBoundingClientRect();
      if (
        style.clipPath.startsWith("inset(50%") ||
        (style.overflow !== "visible" && (box.width <= 1 || box.height <= 1))
      ) {
        return true;
      }
    }
    return false;
  };
  // Words are runs between spaces that hold a letter or a number.
  const counted = (text) => (text.match(/\S*[\p{L}\p{N}]\S*/gu) ?? []).length;
  const wordsIn = (element) => {
    const walker = page.createTreeWalker(element, NodeFilter.SHOW_TEXT);
    let words = 0;
    for (let node = walker.nextNode(); node !== null; node = walker.nextNode()) {
      if (shown(node.parentElement)) {
        words += counted(node.textContent);
      }
    }
    return words;
  };

  // The page's own words start at its main part, past any head inside it:
  // a head, a nav and a foot hold what frames the page.
  const main = page.querySelector("main");
  const frames = (element) =>
    element.closest("header, nav, footer") !== null || main === null || !main.contains(element);

  // The one control showing "?" and nothing more, which opens the Keys list.
  const acting = "button, a[href], [role='button']";
  const controls = [...page.querySelectorAll(acting)].filter(
    (control) => shown(control) && control.textContent.trim() === "?",
  );
  const inControl = (element) => controls.some((control) => control.contains(element));

  // What only helps a reader move. A run of links is a nav, or a list or a
  // line among what frames the page, of three links or more that hold half
  // its words or more, the outermost such; the kit's thread of pages is one
  // wherever it sits. A nav of one link among words that say where the page
  // stands, as the strip home is, is no run.
  const moves = [];
  const linked = (block, least) => {
    const links = [...block.querySelectorAll("a[href]")].filter(shown);
    const held = links.reduce((sum, link) => sum + wordsIn(link), 0);
    return links.length >= least && held * 2 >= wordsIn(block);
  };
  const runs = [...page.querySelectorAll("nav, [role='navigation'], ol, ul, p, .pages")].filter(
    (block) =>
      toRead &&
      shown(block) &&
      (block.matches("nav, [role='navigation']")
        ? linked(block, 2)
        : (frames(block) || block.matches(".pages")) && linked(block, 3)),
  );
  for (const run of runs) {
    if (!runs.some((other) => other !== run && other.contains(run))) {
      moves.push({ element: run, what: `the run of links "${quoted(run.textContent)}"`, run: true });
    }
  }
  const within = (element) => moves.some((move) => move.element.contains(element));
  // A line of key help: the line among what frames the page that holds a
  // keycap, or what the keycap sits in where no line does, the "?"
  // control's own aside.
  for (const cap of page.querySelectorAll("kbd")) {
    const line = cap.closest("p, li, dd, dt") ?? cap.parentElement;
    if (shown(cap) && !inControl(cap) && line !== null && frames(cap) && !within(line)) {
      moves.push({ element: line, what: `the key help "${quoted(line.textContent)}"` });
    }
  }
  for (const group of page.querySelectorAll('[role="radiogroup"][aria-label="Theme"]')) {
    if (shown(group) && !within(group)) {
      moves.push({ element: group, what: "the switch" });
    }
  }
  for (const control of controls) {
    const box = control.getBoundingClientRect();
    if (box.width > quiet || box.height > quiet) {
      const size = `${Math.round(box.width)} by ${Math.round(box.height)} px`;
      missing.push(
        `the "?" control is ${size}: a quiet mark, ${quiet} px each way at most, with no words`,
      );
    }
  }

  // The lines a thing takes: the boxes of its words and its controls,
  // gathered into rows, a box joining the row its middle falls in.
  const boxesOf = (element) => {
    const boxes = [];
    const walker = page.createTreeWalker(element, NodeFilter.SHOW_TEXT);
    for (let node = walker.nextNode(); node !== null; node = walker.nextNode()) {
      if (
        node.textContent.trim() !== "" &&
        shown(node.parentElement) &&
        !forEarsOnly(node.parentElement)
      ) {
        const range = page.createRange();
        range.selectNodeContents(node);
        boxes.push(...range.getClientRects());
      }
    }
    const marks = "input, button, label, kbd, svg, img";
    const drawnMarks = [...element.querySelectorAll(marks)].filter(shown);
    if (element.matches(marks)) {
      drawnMarks.push(element);
    }
    boxes.push(...drawnMarks.map((mark) => mark.getBoundingClientRect()));
    return boxes.filter((box) => box.width > 1 && box.height > 1);
  };
  const rowsOf = (boxes) => {
    const rows = [];
    for (const box of [...boxes].sort((one, other) => one.top - other.top)) {
      const middle = (box.top + box.bottom) / 2;
      const row = rows.find((one) => middle > one.top && middle < one.bottom);
      if (row === undefined) {
        rows.push({ top: box.top, bottom: box.bottom });
      } else {
        row.top = Math.min(row.top, box.top);
        row.bottom = Math.max(row.bottom, box.bottom);
      }
    }
    return rows;
  };

  // The first thing that explains: past the title, the first drawing, table
  // or picture, or the first of the page's own words, whichever the page
  // holds first. A mark above the title is no drawing of the idea, and
  // nor is a picture the size of an icon, under 96 px either way.
  const title = [...page.querySelectorAll("h1")].find(shown) ?? null;
  const pictures = "figure, svg[role='img'], table, canvas, img, video";
  const words =
    "p, li, dd, dt, h2, h3, h4, blockquote, pre, [role='row'], [role='option'], [role='listitem']";
  const following = Node.DOCUMENT_POSITION_FOLLOWING;
  const pastTitle = (element) =>
    title === null || (title.compareDocumentPosition(element) & following) !== 0;
  const icon = 96;
  const explains = (element) => {
    const box = element.getBoundingClientRect();
    const least = element.matches(pictures) ? icon : 1;
    return (
      shown(element) &&
      box.width >= least &&
      box.height >= least &&
      pastTitle(element) &&
      title?.contains(element) !== true &&
      !within(element) &&
      !inControl(element) &&
      (element.matches(pictures) || (!frames(element) && wordsIn(element) > 0))
    );
  };
  const first = [...page.querySelectorAll(`${pictures}, ${words}`)].find(explains) ?? null;
  const named = (element) => {
    const label =
      element.getAttribute("aria-label") ??
      element.querySelector("title, figcaption")?.textContent ??
      element.textContent;
    const said = quoted(label ?? "");
    return `<${element.localName}>${said === "" ? "" : ` "${said}"`}`;
  };
  const titleFoot = title === null ? 0 : title.getBoundingClientRect().bottom;
  if (first === null) {
    missing.push(
      "nothing explains past the title: draw the idea, or say it, where the page opens",
    );
  } else {
    const top = first.getBoundingClientRect().top;
    if (top > fold - target) {
      missing.push(
        `the first thing that explains, ${named(first)}, starts ${Math.round(top)} px down ` +
          `a ${fold} px screen: bring it inside the first screen, cutting what stands above it`,
      );
    }
    for (const move of moves) {
      const box = move.element.getBoundingClientRect();
      if (box.top >= titleFoot - 1 && box.bottom <= top + 1) {
        missing.push(
          `${move.what} sits between the title and ${named(first)}: ` +
            "move it under the page's words, or into the Keys list",
        );
      }
    }
  }

  // On the first screen: no key help and no switch, and one run of links
  // at most.
  const standing = moves.filter((move) => {
    const box = move.element.getBoundingClientRect();
    return box.top < fold && box.bottom > 0;
  });
  for (const move of standing.filter((one) => one.run !== true)) {
    missing.push(
      `${move.what} stands on the first screen: the keys work unannounced behind one ` +
        'quiet "?", and the switch is in the Keys list it opens',
    );
  }
  const inSight = standing.filter((one) => one.run === true);
  if (inSight.length > 1) {
    missing.push(
      `${inSight.length} runs of links stand on the first screen ` +
        `(${inSight.map((move) => move.what).join(", ")}): one run of pages at most, ` +
        "and none on a page read in one scroll",
    );
  }

  // A run of links holds to two lines wherever it sits.
  for (const move of moves.filter((one) => one.run === true)) {
    const lines = rowsOf(boxesOf(move.element)).length;
    if (lines > 2) {
      missing.push(
        `${move.what} wraps to ${lines} lines in a ${wide} px window: two at most, ` +
          "so cut it, or let its one line scroll sideways",
      );
    }
  }

  // A wide screen isn't one narrow column: its widest part, a drawing, a
  // table or the words themselves, spans half the window or more.
  if (wide >= desk) {
    let widest = 0;
    for (const part of page.querySelectorAll(`${pictures}, ${words}`)) {
      if (shown(part)) {
        widest = Math.max(widest, part.getBoundingClientRect().width);
      }
    }
    if (widest < wide * share) {
      missing.push(
        `the page's widest part is ${Math.round(widest)} px in a ${wide} px window, under half ` +
          "of it: give its drawings, tables and things side by side the wide line",
      );
    }
  }

  return missing;
})()
