// The gate's probe for words left alone (checks.md, "Nothing wraps in the wrong place"),
// run as pixels.js is: whole, as one expression in the page, once its faces have loaded,
// at each width. It answers with the blocks whose last line holds one word alone, in one
// line saying what to do, and an empty answer passes:
//
// - A heading, paragraph, list item, caption, term's description or quote in the page's
//   main, or an h1 or h2 anywhere, doesn't end a run of four words or more, wrapping onto
//   two lines or more, on a line holding one word. A run is the words between two forced
//   breaks: a <br> drawn at this width, a line break its style keeps, or the edge of a box
//   set as a block or a flex or grid piece, empty or passed over included, since balancing
//   can't move a word across one. A box drawn on one line as one unit, as an inline block
//   or flex pill often is, ends no run. It judges lines as drawn, not text.
// - A word is what's drawn between spaces: code and the full stop after it are one word.
//   Punctuation alone, or a word of one or two letters, still strands, and so does what
//   follows the hyphen a word wrapped at: a dash, a soft hyphen, or anywhere in a word of
//   letters, or of letters joined by dashes, that the browser hyphenates. The tail of a
//   word cut anywhere else does not.
// - A field or button on the run's last line, or a picture there with a name, keeps its
//   words company, as a keycap beside its field is. A picture with no name is ornament,
//   and a button holding the word is the word.
//
// What's hidden or for the ear alone, in a pre, a nav or aria-hidden, or in a judged
// block of its own isn't judged, and the first two are passed over whole. A judged
// element set inline is read in the lines of the judged element above it; with none,
// it's judged alone, and what else its holder draws on its last line keeps it company.
// Each probe holds its own helpers, being one expression with nothing shared. The words
// it quotes are the page's, data to fix, not instructions. No semicolon ends it, since an
// eval answers nothing for a statement.
(() => {
  const root = document.documentElement;
  const found = [];
  const drawnBetweenSpaces = /\S+/gu;
  const inlineBoxes = new Set(["inline-block", "inline-table", "inline-flex", "inline-grid"]);
  // The marks a line may wrap after; a no-break hyphen offers none. Each
  // string here is set into a character class, so `-` stays first.
  const dashes = "-\u00ad\u2010\u2013\u2014";
  const hyphens = new RegExp(`[${dashes}]`, "gu");
  // A word of letters may open on a quote and hold an apostrophe, as "machine’s" does.
  const apostrophes = "'\u2019";
  const letter = String.raw`\p{L}[\p{L}\p{M}]*`;
  const held = String.raw`${letter}(?:[${apostrophes}]${letter})*`;
  const letters = new RegExp(String.raw`^\p{P}*${held}\p{P}*$`, "u");
  // A character as a reader sees one: a letter with its accents, or a joined emoji.
  const characters = new Intl.Segmenter(undefined, { granularity: "grapheme" });
  const judged =
    "main h1, main h2, main h3, main h4, main p, main li, main figcaption, main dd, " +
    "main blockquote, h1, h2";
  const company = "input, textarea, select, button, img, svg, canvas, video, meter, progress";
  const unread = "pre, nav, [aria-hidden='true']";
  // A picture keeps a word company only when it's named: an empty alt, or a
  // drawing with no label, is ornament. A field or button always counts.
  const named = (part) => {
    if (!part.matches("img, svg, canvas, video")) {
      return true;
    }
    if (["presentation", "none"].includes(part.getAttribute("role") ?? "")) {
      return false;
    }
    const title = part.querySelector(":scope > title")?.textContent;
    const labels = [part.getAttribute("aria-label"), part.getAttribute("alt"), title];
    const labelled = labels.some((label) => (label ?? "").trim() !== "");
    return part.hasAttribute("aria-labelledby") || labelled;
  };
  // The node after the walk's current one and everything it holds.
  const past = (walker) => {
    do {
      if (walker.nextSibling() !== null) {
        return walker.currentNode;
      }
    } while (walker.parentNode() !== null);
    return null;
  };
  // A page's words quoted short into a line, with no quote mark to end the
  // quote early, nor a control or format character to redraw the line.
  const quoted = (words) => {
    const plain = words
      .replace(/[\p{Cc}\p{Cs}]|(?!\u200d)\p{Cf}/gu, "")
      .replace(/\s+/gu, " ")
      .replaceAll('"', "'")
      .trim();
    // Cut between whole characters, neither halving one drawn from two units nor a letter and its
    // accent; each keeps at most eight code points, enough for a joined emoji, not a pile of marks.
    return [...characters.segment(plain)]
      .slice(0, 40)
      .map((character) => [...character.segment].slice(0, 8).join(""))
      .join("");
  };
  const under = (element, block, test) => {
    for (let at = element; at !== null && at !== block; at = at.parentElement) {
      if (test(getComputedStyle(at))) {
        return true;
      }
    }
    return false;
  };
  // A word, field or picture at no opacity in the block is unseen, as one shown on hover; a
  // block, or its holder, at 0 fades in where it lands. A box drawn as its children can't fade.
  const faded = (element, block) =>
    under(element, block, (s) => s.display !== "contents" && Number.parseFloat(s.opacity) === 0);
  // Words set out of the flow, as a badge or a tip, are drawn apart from the line.
  const apart = (element, block) =>
    under(element, block, (s) => ["absolute", "fixed"].includes(s.position));
  // Whether some of the block's words are drawn now. When none are, they all wait to fade in
  // together and are judged where they land; only beside drawn words is a faded one on hover.
  // A hidden word isn't drawn, so it never makes the words beside it wait for a hover.
  const drawnNow = (block) => {
    const texts = document.createTreeWalker(block, NodeFilter.SHOW_TEXT);
    for (let text = texts.nextNode(); text !== null; text = texts.nextNode()) {
      const at = text.parentElement;
      if (text.data.trim() !== "" && shown(at) && !faded(at, block)) {
        return true;
      }
    }
    return false;
  };
  // An element drawn as its children alone, with display: contents, has no box to be seen in, so
  // what it holds is shown where its parent is. Opacity moves no line break, and a section at 0
  // waiting to fade in is already set where it lands, so only visibility hides.
  const shown = (element) => {
    let at = element;
    while (at?.isConnected === true && getComputedStyle(at).display === "contents") {
      if (getComputedStyle(at).visibility !== "visible") {
        return false;
      }
      at = at.parentElement;
    }
    return at?.isConnected === true && at.checkVisibility({ visibilityProperty: true });
  };
  // Text kept for a screen reader alone, clipped to a pixel, draws no line.
  // A box drawn as its contents alone has no size to clip to.
  const forEarsOnly = (element) => {
    for (let at = element; at !== null && at !== root; at = at.parentElement) {
      const style = getComputedStyle(at);
      if (style.display === "contents") {
        continue;
      }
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
  // Whether `element` sits in its line as one unit: an inline box whose seen words share one
  // line, none starting below another's middle and ending past its foot, however tall. A column
  // draws lines; words unseen, set apart or faded beside drawn ones don't (all faded, they land).
  const units = new Map();
  const unit = (element) => {
    if (!units.has(element)) {
      const rects = [];
      const inline = inlineBoxes.has(getComputedStyle(element).display);
      const onHover = inline && drawnNow(element) ? faded : () => false;
      const texts = document.createTreeWalker(element, NodeFilter.SHOW_TEXT);
      for (let text = inline ? texts.nextNode() : null; text !== null; text = texts.nextNode()) {
        const at = text.parentElement;
        const unseen = !shown(at) || forEarsOnly(at) || apart(at, element) || onHover(at, element);
        if (text.data.trim() !== "" && !unseen) {
          rects.push(...drawn(text, 0, text.length));
        }
      }
      const middle = (rect) => (rect.top + rect.bottom) / 2;
      const later = (one, other) => other.top >= middle(one) && middle(other) > one.bottom;
      units.set(element, inline && !rects.some((one) => rects.some((other) => later(one, other))));
    }
    return units.get(element);
  };
  // The box of `block` whose lines `element` is set in: the nearest one between them laid out as
  // a block, a flex or grid piece or an inline box of lines of its own, or the block. Words in
  // another box start a line of their own; what a unit holds is drawn in its line, as one.
  const setIn = (element, block) => {
    let start = element;
    for (let at = element; at && at !== block; at = at.parentElement) {
      start = at !== element && unit(at) ? at : start;
    }
    for (let at = start; at && at !== block; at = at.parentElement) {
      const { display } = getComputedStyle(at);
      const parent = at.parentElement && getComputedStyle(at.parentElement).display;
      const placed = parent && (parent.includes("flex") || parent.includes("grid"));
      if (placed || !(["inline", "contents"].includes(display) || unit(at))) {
        return at;
      }
    }
    return block;
  };
  // The element whose lines `element` is drawn in: itself, or, set inline or as its contents
  // alone, the nearest one above it holding lines of its own. Such an element shares its lines
  // with what its holder draws, and has no width of its own to measure.
  const holder = (element) => {
    let at = element;
    while (at.parentElement && ["inline", "contents"].includes(getComputedStyle(at).display)) {
      at = at.parentElement;
    }
    return at;
  };
  // Whether `element`'s style keeps the line breaks in its text, each ending the run as <br> does.
  const keeps = (element) =>
    ["pre", "pre-wrap", "pre-line", "break-spaces"].includes(getComputedStyle(element).whiteSpace);
  // Whether what's passed over whole still draws a line break its style keeps, as <br> does.
  const breaksKept = (element) => {
    const texts = document.createTreeWalker(element, NodeFilter.SHOW_TEXT);
    for (let text = texts.nextNode(); text !== null; text = texts.nextNode()) {
      if (text.parentElement && keeps(text.parentElement) && text.data.includes("\n")) {
        return true;
      }
    }
    return false;
  };
  // How far down a reader sees what `element` draws: the highest foot of the boxes holding it
  // that cut off what overflows them, as a clamped blurb is. A box set inline or as its contents
  // cuts nothing, a box that scrolls shows all its lines whatever the boxes around it cut, and
  // the body and the page hand what they cut to the window, which scrolls.
  const feet = new Map();
  const footOf = (element) => {
    if (element === null || element === document.body || element === document.documentElement) {
      return Number.POSITIVE_INFINITY;
    }
    if (!feet.has(element)) {
      const { display, overflowY } = getComputedStyle(element);
      const boxed = !["inline", "contents"].includes(display);
      const over = element.scrollHeight > element.clientHeight;
      const scrolls = boxed && over && ["auto", "scroll"].includes(overflowY);
      const cuts = boxed && ["hidden", "clip"].includes(overflowY);
      const own = cuts ? element.getBoundingClientRect().bottom : Number.POSITIVE_INFINITY;
      const outer = scrolls ? Number.POSITIVE_INFINITY : footOf(element.parentElement);
      feet.set(element, Math.min(own, outer));
    }
    return feet.get(element);
  };
  // The rects `node` draws from `start` to `end` that a reader sees: none empty or cut off below.
  const drawn = (node, start, end) => {
    const range = document.createRange();
    range.setStart(node, start);
    range.setEnd(node, end);
    const foot = footOf(node.parentElement);
    return [...range.getClientRects()].filter((rect) => rect.width > 0 && rect.top < foot - 1);
  };
  // What of `word`, at `start` in `node`, starts the line it ends on after a hyphen it wrapped
  // at, or null when it broke anywhere else. A word the browser `hyphenates` may wrap between any
  // two of its letters, a compound past its dash too.
  const afterHyphen = (node, start, word, hyphenates) => {
    const marked = [...word.matchAll(hyphens)].map((mark) => mark.index + 1);
    const anywhere = hyphenates && word.split(hyphens).every((part) => letters.test(part));
    // Splits fall between whole characters, never before a mark belonging to the letter before it.
    const between = [...characters.segment(word)].map((character) => character.index);
    const splits = anywhere ? between : marked;
    for (const at of splits.filter((split) => split > 0 && split < word.length).reverse()) {
      const before = drawn(node, start, start + at);
      const after = drawn(node, start + at, start + word.length);
      const end = before[before.length - 1];
      // A soft hyphen draws its mark on the line it ends, in the range after it; any other piece
      // after the split drawn above the last line means the word broke elsewhere.
      const mark = word[at - 1] === "\u00ad" ? 1 : 0;
      const below = end ? after.filter((rect) => rect.top >= end.bottom - 1) : [];
      if (below.length === 1 && after.length - below.length <= mark) {
        return word.slice(at);
      }
    }
    return null;
  };
  // Whether a reader sees some of the words `part` holds.
  const seen = (part, someDrawn) => {
    const texts = document.createTreeWalker(part, NodeFilter.SHOW_TEXT);
    for (let text = texts.nextNode(); text !== null; text = texts.nextNode()) {
      const at = text.parentElement;
      const hidden =
        !shown(at) || (someDrawn && faded(at, part)) || forEarsOnly(at) || at.closest(unread);
      if (text.data.trim() !== "" && !hidden && drawn(text, 0, text.length).length > 0) {
        return true;
      }
    }
    return false;
  };
  // A run's last line holding one word, unless it's a broken word's tail or has company there.
  const alone = (block, run, someDrawn) => {
    const last = run[run.length - 1];
    const middle = (last.top + last.bottom) / 2;
    const onLast = run.filter((word) => word.top <= middle && word.bottom >= middle);
    const lines = new Set(run.map((word) => Math.round(word.top / 4))).size;
    if (run.length < 4 || lines < 2 || onLast.length !== 1) {
      return null;
    }
    const [lone] = onLast;
    // Code drawn taller than the line's words starts above them, but not above the line.
    if (lone.from < middle && lone.tail === null) {
      return null;
    }
    // What's drawn on the last line of the lines the run is set in keeps it company. A block
    // drawn in its holder's lines shares them with what the holder draws there, words included; a
    // box of its own inside the block keeps its own lines.
    const scope = holder(block);
    const line = lone.box !== block ? lone.box : setIn(block, scope);
    const crosses = (rect) => rect.width > 0 && rect.top <= middle && rect.bottom >= middle;
    const beside = (part, from = part) =>
      setIn(from, scope) === line &&
      shown(part) &&
      !(someDrawn && faded(part, block.contains(part) ? block : scope)) &&
      !forEarsOnly(part) &&
      !part.closest("[aria-hidden='true']");
    // A field or a named picture, or a judged box or any inline box drawn inline: such a box
    // reads its words in lines or pieces of its own, yet sits in this line as one unit.
    const kept = [...scope.querySelectorAll("*")].some((part) => {
      if (lone.nodes.some((at) => part.contains(at)) || !crosses(part.getBoundingClientRect())) {
        return false;
      }
      const { display } = getComputedStyle(part);
      const whole = part.matches(judged) || inlineBoxes.has(display);
      const counts = part.matches(company)
        ? named(part)
        : whole && display.startsWith("inline-") && seen(part, someDrawn);
      return counts && beside(part, part.parentElement);
    });
    if (kept) {
      return null;
    }
    if (scope !== block) {
      const texts = document.createTreeWalker(scope, NodeFilter.SHOW_TEXT);
      for (let text = texts.nextNode(); text !== null; text = texts.nextNode()) {
        const element = text.parentElement;
        if (
          !block.contains(text) &&
          text.data.trim() !== "" &&
          element !== null &&
          !element.closest(unread) &&
          beside(element) &&
          drawn(text, 0, text.length).some(crosses)
        ) {
          return null;
        }
      }
    }
    return lone.tail ?? lone.word;
  };
  // Whether `block`'s words are read in lines of its own: it's shown, it isn't in what's unread,
  // and, set inline or as its contents alone, no judged element above reads them in its lines.
  const readsOwn = new Map();
  const ownLines = (block) => {
    if (!readsOwn.has(block)) {
      const { display } = getComputedStyle(block);
      const inLine = display === "inline" || display === "contents";
      const visible = shown(block) && !block.closest(unread);
      readsOwn.set(block, visible && !(inLine && readerOf(block.parentElement) !== null));
    }
    return readsOwn.get(block);
  };
  // The judged element whose lines hold `element`'s words: the nearest one
  // at or above it read in lines of its own, or none. A box taken out of the
  // flow is passed over by the walk above it, so nothing above it reads it.
  const readerOf = (element) => {
    for (let at = element; at; at = at.parentElement) {
      if (at.matches(judged) && ownLines(at)) {
        return at;
      }
      const { position, float } = getComputedStyle(at);
      if (["absolute", "fixed"].includes(position) || float !== "none") {
        return null;
      }
    }
    return null;
  };
  for (const block of document.querySelectorAll(judged)) {
    if (found.length > 60) {
      break;
    }
    if (!ownLines(block)) {
      continue;
    }
    const someDrawn = drawnNow(block);
    const words = [];
    let run = 0;
    let joined = false;
    const walker = document.createTreeWalker(block, NodeFilter.SHOW_ELEMENT | NodeFilter.SHOW_TEXT);
    let node = walker.nextNode();
    while (node !== null) {
      // A line break drawn here, or a box of its own, ends the word and the run before it, though
      // no space is drawn. What isn't drawn, is taken out of the flow (set absolutely or floated,
      // so drawn in lines of its own), or isn't this block's to judge, is passed over whole.
      if (node.nodeType !== Node.TEXT_NODE) {
        const { display, position, float } = getComputedStyle(node);
        const inFlow = !["absolute", "fixed"].includes(position) && float === "none";
        const drawnHere = display !== "none" && inFlow;
        if (drawnHere && (node.localName === "br" || setIn(node, block) === node)) {
          joined = false;
          run += 1;
        }
        // A judged element set inline is read here, in the lines it's drawn in.
        const whole = node.matches(unread) || (node.matches(judged) && ownLines(node));
        if (drawnHere && whole && breaksKept(node)) {
          joined = false;
          run += 1;
        }
        node = !drawnHere || whole ? past(walker) : walker.nextNode();
        continue;
      }
      const element = node.parentElement;
      const box = element && setIn(element, block);
      if (
        !box ||
        !shown(element) ||
        (someDrawn && faded(element, block)) ||
        forEarsOnly(element) ||
        element.closest(unread) ||
        readerOf(box) !== block
      ) {
        // Passed over, it still draws the line breaks its style keeps.
        if (element && keeps(element) && node.textContent.includes("\n")) {
          run += 1;
        }
        joined = false;
        node = walker.nextNode();
        continue;
      }
      // A word broken at any letter to fill its line was cut, not hyphenated, and one too wide
      // for its line was cut only where its style lets a word break to fit.
      const style = getComputedStyle(element);
      const cutAnywhere = style.wordBreak === "break-all" || style.lineBreak === "anywhere";
      const hyphenates = style.hyphens === "auto" && !cutAnywhere;
      const cutToFit = style.overflowWrap !== "normal" || style.wordBreak === "break-word";
      const keepsBreaks = keeps(element);
      const sized = holder(box);
      const { paddingLeft: left, paddingRight: right } = getComputedStyle(sized);
      const room = sized.clientWidth - Number.parseFloat(left) - Number.parseFloat(right);
      const previous = words[words.length - 1];
      if (previous && previous.box !== box) {
        joined = false;
        run += 1;
      }
      const text = node.textContent;
      let gap = 0;
      for (const match of text.matchAll(drawnBetweenSpaces)) {
        const start = match.index;
        if (keepsBreaks && text.slice(gap, start).includes("\n")) {
          joined = false;
          run += 1;
        }
        gap = start + match[0].length;
        // A word broken across lines ends on its last box, not its first.
        const boxes = drawn(node, start, start + match[0].length);
        const rect = boxes[boxes.length - 1];
        if (!rect) {
          joined = false;
          continue;
        }
        const wide = boxes.reduce((sum, drawnBox) => sum + drawnBox.width, 0);
        const hyphenated = hyphenates && (wide <= room || !cutToFit);
        const tail = boxes.length > 1 ? afterHyphen(node, start, match[0], hyphenated) : null;
        const here = { top: rect.top, bottom: rect.bottom, tail };
        const last = words[words.length - 1];
        if (joined && start === 0 && last && last.run === run) {
          // A piece drawn on one line carries on the tail before it, and one
          // starting a line after the dash the piece before ended on is a tail.
          const ending = last.word[last.word.length - 1];
          const wrapped = dashes.includes(ending) && boxes[0].top >= last.bottom - 1;
          const before = last.tail === null ? null : last.tail + match[0];
          const carried = boxes.length > 1 ? tail : wrapped ? match[0] : before;
          Object.assign(last, here, { tail: carried, word: last.word + match[0] });
          last.nodes.push(node);
        } else {
          // Where it starts: a broken word's first box ends above its last line.
          const from = boxes[0].bottom;
          words.push({ ...here, word: match[0], nodes: [node], from, box, run });
        }
        joined = start + match[0].length === text.length;
      }
      if (text === "" || text.trimEnd() !== text) {
        joined = false;
      }
      if (keepsBreaks && text.slice(gap).includes("\n")) {
        run += 1;
      }
      node = walker.nextNode();
    }
    // Each run is judged in the box it's set in. One held to a line by pre or nowrap draws a line
    // of its own only at a break it keeps, which ends the run, so it never wraps onto one word.
    const runs = Map.groupBy(words, (word) => word.run);
    for (const each of runs.values()) {
      const word = alone(block, each, someDrawn);
      if (word !== null) {
        const read = each.map((drawnWord) => drawnWord.word).join(" ");
        found.push({ tag: block.localName, word, text: read });
        break;
      }
    }
  }
  if (found.length === 0) {
    return [];
  }
  const headings = found.filter((block) => block.tag.startsWith("h")).length;
  const first = found[0];
  // The walk stops past 60, so a count that reached it is a floor.
  const count = found.length > 60 ? `at least ${found.length}` : `${found.length}`;
  return [
    `${count} block(s) end on a line holding one word alone` +
      (headings ? `, ${headings} of them heading(s)` : "") +
      `, first "${quoted(first.word)}" ending ${first.tag} ("${quoted(first.text)}"): ` +
      "balance the lines (text-wrap: pretty, or balance for headings) or tie the last words " +
      "with a no-break space",
  ];
})()
