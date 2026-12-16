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
//   wherever it sits. A row of stops, links to the page's own parts, stands
//   nowhere on it, under the drawing and among the page's words included:
//   moved down it was still too much. An interface's places and ways of
//   seeing are what it works by, so its runs aren't counted.
// - At 1280 px and wider a page to read's widest row spans half the window
//   or more, so a wide screen isn't one narrow column: the kit's measure
//   is that wide at a desk, and column.js holds every block to it. A
//   window wider than a desk's 1440 px asks no more than that one does,
//   since a line of prose reads no better for a wider screen. It is
//   measured as drawn: a drawing or a table by its own box, the page's
//   words by the lines they set or, where they wrap, the box they fill,
//   and things side by side together. A head's lines frame
//   the page and aren't counted, since a centred line's box is as wide as
//   the window whatever it draws. An interface isn't held to it: the
//   verdict was on a page to read, and a list worked by its rows keeps
//   the measure its rows read at.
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
  // The least window a wide screen's rule is held at, the share of it the
  // widest part spans, and the window past which the share asks no more: a
  // column is as wide as a line of prose reads at, however wide the screen.
  const desk = 1280;
  const share = 0.5;
  const widest = 1440;

  const quoted = (said) => said.replace(/\s+/gu, " ").replaceAll('"', "'").trim().slice(0, 40);
  const shown = (element) =>
    element?.isConnected === true &&
    element.checkVisibility({ visibilityProperty: true, opacityProperty: true });
  // Text kept for a screen reader alone, clipped to a pixel, takes no room
  // (seen.js, run before this).
  const forEarsOnly = (element) => globalThis.webSkill.forEarsOnly(element, root);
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

  // The one control that opens the Keys list: "?" and nothing more, or the
  // "?" key drawn beside one word, as the head he accepted on 11 December
  // 2026 says "Keys" (interface.md, The Look He Accepted).
  const acting = "button, a[href], [role='button']";
  const besideKey = (control) =>
    control.querySelector("kbd")?.textContent.trim() === "?"
      ? control.textContent.split(/\s+/gu).filter((word) => word !== "" && word !== "?").length
      : Number.NaN;
  const controls = [...page.querySelectorAll(acting)].filter(
    (control) => shown(control) && (control.textContent.trim() === "?" || besideKey(control) <= 1),
  );
  const inControl = (element) => controls.some((control) => control.contains(element));

  // What only helps a reader move. A run of links is a nav of two links or
  // more, or a list, a line or a bare block of three or more, whose links
  // hold half its words or more, the outermost such. A nav and the kit's
  // thread of pages are runs wherever they sit and however they're set. A
  // plain list or line is one among what frames the page, where two of its
  // links share a row: a foot's column of sources is no run. A row of stops
  // is one wherever it sits, the page's own words included, since every
  // link in it goes to a part of this page, which tells it from a site's
  // pages and an index's rows. A nav of one link among words that say where
  // the page stands, as the strip home is, is no run, and nor is the
  // standing line, whose counts may each link down to what they count.
  const moves = [];
  const navs = "nav, [role='navigation']";
  const linksOf = (block) => [...block.querySelectorAll("a[href]")].filter(shown);
  const linked = (block) => {
    const links = linksOf(block);
    const held = links.reduce((sum, link) => sum + wordsIn(link), 0);
    return links.length >= (block.matches(navs) ? 2 : 3) && held * 2 >= wordsIn(block);
  };
  const address = (url) => url.split("#")[0];
  // Where a link goes, as text: one drawn in a picture gives an object as
  // its `href`, so the attribute is read against the page's base. One the
  // browser can't read goes nowhere on this page.
  const whole = (link) => {
    try {
      return new URL(link.getAttribute("href"), page.baseURI).href;
    } catch {
      return "";
    }
  };
  const here = (link) =>
    link.getAttribute("href").includes("#") && address(whole(link)) === address(location.href);
  const stops = (block) => linksOf(block).every(here);
  const sharesARow = (block) => {
    const boxes = linksOf(block)
      .map((link) => link.getClientRects()[0])
      .filter((box) => box !== undefined);
    return boxes.some((box, at) =>
      boxes.some(
        (other, to) =>
          to > at && (box.top + box.bottom) / 2 > other.top && (box.top + box.bottom) / 2 < other.bottom,
      ),
    );
  };
  // A bare block of links is one holding no list, line or nav of its own.
  const bare = (block) => block.localName !== "div" || block.querySelector(`${navs}, ol, ul, p`) === null;
  const runs = [...page.querySelectorAll(`${navs}, ol, ul, p, div, .pages`)].filter(
    (block) =>
      toRead &&
      shown(block) &&
      !block.matches(".standing") &&
      bare(block) &&
      linked(block) &&
      (block.matches(`${navs}, .pages`) || stops(block) || (frames(block) && sharesARow(block))),
  );
  for (const run of runs) {
    if (!runs.some((other) => other !== run && other.contains(run))) {
      const row = stops(run);
      const what = `the ${row ? "row of stops" : "run of links"} "${quoted(run.textContent)}"`;
      moves.push({ element: run, what, run: true, stops: row });
    }
  }
  const within = (element) => moves.some((move) => move.element.contains(element));
  // A line of key help: the line among what frames the page that holds a
  // keycap, or what the keycap sits in where no line does. A keycap drawn
  // on a control is that control's own key, the "?" control's among them,
  // and no line of help.
  for (const cap of page.querySelectorAll("kbd")) {
    const line = cap.closest("p, li, dd, dt") ?? cap.parentElement;
    const onControl = cap.closest(acting) !== null;
    if (shown(cap) && !onControl && line !== null && frames(cap) && !within(line)) {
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
    // A word beside the key runs as wide as it is set; the bare mark doesn't.
    const worded = control.textContent.trim() !== "?";
    if (box.height > quiet || (!worded && box.width > quiet)) {
      const size = `${Math.round(box.width)} by ${Math.round(box.height)} px`;
      missing.push(
        `the "?" control is ${size}: a quiet mark, ${quiet} px each way at most, or its key ` +
          `beside the one word Keys, ${quiet} px high at most`,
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
  // A box inside its own border and padding, where its words are set.
  const insideOf = (element, box) => {
    const style = getComputedStyle(element);
    const px = (value) => Number.parseFloat(value) || 0;
    return {
      left: box.left + px(style.borderLeftWidth) + px(style.paddingLeft),
      right: box.right - px(style.borderRightWidth) - px(style.paddingRight),
      top: box.top,
      bottom: box.bottom,
    };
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
  const drawn = "svg[role='img'], svg[role='group'], table, canvas, img, video";
  const pictures = `figure, ${drawn}`;
  const words =
    "p, li, dd, dt, h2, h3, h4, blockquote, pre, " +
    "[role='row'], [role='option'], [role='listitem'], [role='treeitem']";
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
    // A row of stops is cut, not moved, so it is named once, below.
    for (const move of moves.filter((one) => one.stops !== true)) {
      const box = move.element.getBoundingClientRect();
      if (box.top >= titleFoot - 1 && box.bottom <= top + 1) {
        const where =
          move.run === true
            ? "a site's one line of pages goes above the title, or under the page's words"
            : "move it into the Keys list";
        missing.push(`${move.what} sits between the title and ${named(first)}: ${where}`);
      }
    }
  }

  // On the first screen: no key help, no switch and no row of stops, and
  // one run of links at most.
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
  for (const move of standing.filter((one) => one.stops === true)) {
    missing.push(
      `${move.what} stands on the first screen: a page read in one scroll has none, so cut ` +
        "it, since its headings are its contents and lower on the screen is no fix",
    );
  }
  const inSight = standing.filter((one) => one.run === true && one.stops !== true);
  if (inSight.length > 1) {
    missing.push(
      `${inSight.length} runs of links stand on the first screen ` +
        `(${inSight.map((move) => move.what).join(", ")}): one run of pages at most`,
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

  // A wide screen isn't one narrow column: its widest row, a drawing, a
  // table, the words themselves or things side by side, spans half the
  // window or more. Each part is measured as drawn, since a block's box is
  // as wide as what holds it whatever it draws: a drawing or a table by its
  // own box and never its figure's, the page's words by the lines they set,
  // and a head's, a nav's and a foot's words not at all. A page nothing
  // explains is told that, and has no row to measure.
  if (toRead && wide >= desk && first !== null) {
    const spans = [];
    for (const part of page.querySelectorAll(`${drawn}, ${words}`)) {
      const framing = part.closest("header, nav, footer") !== null;
      const picture = part.matches(drawn);
      const lines = picture ? [] : boxesOf(part);
      // Words that wrap fill the box they are set in, inside its padding,
      // their lines' ragged ends and all: wrapped words are told by a line
      // that comes within a fifth of that box of filling it. Short lines
      // broken by hand, and one line alone, draw only themselves.
      const outer = part.getBoundingClientRect();
      const inner = picture ? outer : insideOf(part, outer);
      const reach =
        Math.max(0, ...lines.map((box) => box.right)) -
        Math.min(inner.right, ...lines.map((box) => box.left));
      const wraps = rowsOf(lines).length > 1 && reach >= (inner.right - inner.left) * 0.8;
      const boxes = picture || wraps ? [inner, ...lines] : lines;
      if (shown(part) && (picture || !framing) && boxes.length > 0) {
        spans.push({
          left: Math.min(...boxes.map((box) => box.left)),
          right: Math.max(...boxes.map((box) => box.right)),
          top: Math.min(...boxes.map((box) => box.top)),
          bottom: Math.max(...boxes.map((box) => box.bottom)),
        });
      }
    }
    // What a row draws: the room its parts cover between them, each part
    // that crosses the row's middle counted once where two overlap.
    const covered = (row) => {
      const middle = (row.top + row.bottom) / 2;
      const across = spans
        .filter((span) => span.top < middle && span.bottom > middle)
        .sort((one, other) => one.left - other.left);
      let [sum, reached] = [0, Number.NEGATIVE_INFINITY];
      for (const span of across) {
        sum += Math.max(0, span.right - Math.max(span.left, reached));
        reached = Math.max(reached, span.right);
      }
      return sum;
    };
    const spanned = Math.max(0, ...spans.map(covered));
    const asked = Math.round(Math.min(wide, widest) * share);
    if (spanned < asked - 1.5) {
      missing.push(
        `the page's widest part is ${Math.round(spanned)} px in a ${wide} px window, under the ` +
          `${asked} px a page's column spans at the least: set the page's column at the kit's ` +
          "measure, and every block on it",
      );
    }
  }

  return missing;
})()
