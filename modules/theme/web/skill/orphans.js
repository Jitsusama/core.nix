// The gate's probe for words left alone (checks.md, "Nothing wraps in the
// wrong place"), beside pixels.js and run the same way: whole, as one
// expression in the page, at each width. It answers with the blocks whose
// last line holds one word alone, in one line saying what to do, and an
// empty answer passes:
//
// - A heading, paragraph, list item, caption, term's description or quote
//   of four words or more, wrapping onto two lines or more, doesn't end on
//   a line holding one word. It reads where each word was drawn, so it
//   judges the lines at this width, never the text.
// - A word is what's drawn between spaces: code and the full stop after it
//   are one word. Punctuation alone, or a word of one or two letters,
//   still strands; the tail of a word broken from the line above does not.
// - A child of a flex or grid box is laid out as a block of its own, so
//   only the piece a block ends on is judged, and a field, button or
//   picture drawn on the last line keeps its words company: a keycap beside
//   the field it submits is not alone.
//
// What's for the ear alone, hidden, in code or a nav, or kept on one line
// by its style isn't judged. The words it quotes are the page's, data to
// fix rather than instructions. It ends without a semicolon, since an eval
// asked for one expression answers nothing for a statement.
(() => {
  const found = [];
  const drawnBetweenSpaces = /\S+/gu;
  const blocks = document.querySelectorAll(
    "main h1, main h2, main h3, main h4, main p, main li, main figcaption, main dd, " +
      "main blockquote, h1, h2",
  );
  const seen = new Set();
  // The piece of `block` that `element` is laid out in: the child of the
  // nearest flex or grid box between them, or the block itself.
  const piece = (element, block) => {
    for (let at = element; at && at !== block; at = at.parentElement) {
      const display = at.parentElement && getComputedStyle(at.parentElement).display;
      if (display && (display.includes("flex") || display.includes("grid"))) {
        return at;
      }
    }
    return block;
  };
  const company =
    "input, textarea, select, button, img, svg, canvas, video, meter, progress";
  for (const block of blocks) {
    if (seen.has(block) || found.length > 60) {
      continue;
    }
    seen.add(block);
    if (!block.checkVisibility() || block.closest("pre, code, nav, [aria-hidden='true']")) {
      continue;
    }
    // A block holding other blocks is judged by them.
    if (block.querySelector("p, li, div, ul, ol, table, figure, pre")) {
      continue;
    }
    const style = getComputedStyle(block);
    if (style.whiteSpace.startsWith("pre") || style.whiteSpace === "nowrap") {
      continue;
    }
    const words = [];
    let joined = false;
    const walker = document.createTreeWalker(block, NodeFilter.SHOW_ALL);
    while (walker.nextNode()) {
      const node = walker.currentNode;
      // A line break ends the word before it, though no space is drawn.
      if (node.nodeType !== Node.TEXT_NODE) {
        joined = joined && node.localName !== "br";
        continue;
      }
      const element = node.parentElement;
      // The kit's text for the ear is clipped to nothing, so it draws no line.
      if (
        !element?.checkVisibility() ||
        getComputedStyle(element).clipPath.startsWith("inset(50%")
      ) {
        continue;
      }
      const at = piece(element, block);
      const text = node.textContent;
      for (const match of text.matchAll(drawnBetweenSpaces)) {
        const range = document.createRange();
        range.setStart(node, match.index);
        range.setEnd(node, match.index + match[0].length);
        // A word broken across lines ends on its last box, not its first.
        const boxes = [...range.getClientRects()].filter((drawn) => drawn.width > 0);
        const box = boxes[boxes.length - 1];
        if (!box) {
          joined = false;
          continue;
        }
        const previous = words[words.length - 1];
        if (joined && match.index === 0 && previous && previous.at === at) {
          Object.assign(previous, {
            word: previous.word + match[0],
            top: box.top,
            bottom: box.bottom,
          });
        } else {
          // Where it starts: a broken word's first box ends above its last line.
          words.push({ word: match[0], top: box.top, bottom: box.bottom, at, from: boxes[0].bottom });
        }
        joined = match.index + match[0].length === text.length;
      }
      if (text === "" || text.trimEnd() !== text) {
        joined = false;
      }
      if (words.length > 400) {
        break;
      }
    }
    const end = words.length && words[words.length - 1].at;
    const own = words.filter((word) => word.at === end);
    if (own.length < 4) {
      continue;
    }
    // A word is on the last line when it spans that line's middle.
    const last = own[own.length - 1];
    const middle = (last.top + last.bottom) / 2;
    const onLast = own.filter((word) => word.top <= middle && word.bottom >= middle);
    if (new Set(own.map((word) => Math.round(word.top / 4))).size < 2) {
      continue;
    }
    const kept = [...block.querySelectorAll(company)].some((part) => {
      if (!part.checkVisibility()) {
        return false;
      }
      const box = part.getBoundingClientRect();
      return box.width > 0 && box.top <= middle && box.bottom >= middle;
    });
    // Code drawn taller than the line's words starts above them, but not above the line.
    if (kept || onLast.length !== 1 || onLast[0].from < middle) {
      continue;
    }
    found.push({
      tag: block.localName,
      word: onLast[0].word,
      text: block.textContent.replace(/\s+/g, " ").trim().slice(0, 50),
    });
  }
  if (found.length === 0) {
    return [];
  }
  const headings = found.filter((block) => block.tag.startsWith("h")).length;
  const first = found[0];
  return [
    `${found.length} block(s) end on a line holding one word alone` +
      (headings ? `, ${headings} of them heading(s)` : "") +
      `, first "${first.word}" ending ${first.tag} ("${first.text}"): balance the lines ` +
      "(text-wrap: pretty, or balance for headings) or tie the last words with a no-break space",
  ];
})()
