// What the gate's probes share (checks.md): run this in the page first, then
// any probe beside it. first.js, floor.js, gate.js, names.js, orphans.js,
// rest.js and words.js each ask it the one question they once answered with a
// copy of their own, and two of the seven copies had drifted; gate.js and
// help.js ask it to press Escape on a Keys list, which each once did by a
// copy of its own that only one test held to a browser; column.js asks
// it where a box is laid, whether it draws edges of its own and which
// cells of a row share a line, which it read by itself until it met the
// 500 lines a file here may hold. It leaves one
// name on the page, webSkill, and answers nothing. It ends without a
// semicolon, since an eval asked for one expression answers nothing for a
// statement; whatever runs it and a probe as one text puts a semicolon
// between them.
(() => {
  const layers = "dialog[open], [popover]:popover-open";
  // Every layer up, in the page's tree and in each open shadow root under it.
  // A root is told by its kind of node, a document fragment's, said as its
  // number: one made in a frame's document is no ShadowRoot of this window's,
  // a form answers with a control so named, and a page's script may name a
  // class of its own Node, which hides the browser's from this.
  const fragment = 11;
  const up = (root) => {
    const found = [...root.querySelectorAll(layers)];
    for (const element of root.querySelectorAll("*")) {
      if (element.shadowRoot?.nodeType === fragment) {
        found.push(...up(element.shadowRoot));
      }
    }
    return found;
  };
  // The layers up as this ran, before any probe asked for a Keys list, so
  // each was shown before the list. A browser that can't read `layers` has
  // none to keep: it is still left the words below, all most probes ask,
  // and is told so where one asks for Escape.
  const atRest = () => {
    try {
      return new Set(up(document));
    } catch {
      return null;
    }
  };
  const rested = atRest();
  // A box as laid out, before any transform, so a part still arriving by
  // its motion isn't taken for one the layout moved. An offset is told
  // from inside the border of what it is an offset in, so each such
  // border is added on the way out, the body's apart: a browser tells
  // what stands in a body from outside its border already.
  const laid = (element) => {
    if (!(element instanceof HTMLElement)) {
      const { x, y, width, height } = element.getBoundingClientRect();
      return { left: x + scrollX, top: y + scrollY, width, height };
    }
    let [left, top] = [0, 0];
    for (let at = element; at !== null; at = at.offsetParent) {
      const counted = at === element || at === document.body;
      left += at.offsetLeft + (counted ? 0 : at.clientLeft);
      top += at.offsetTop + (counted ? 0 : at.clientTop);
    }
    return { left, top, width: element.offsetWidth, height: element.offsetHeight };
  };
  // What draws a box's edges whatever holds focus: a fill, or a border
  // at a side or at its foot. A shadow may be kept for focus.
  const unpainted = ["rgba(0, 0, 0, 0)", "transparent"];
  const edged = (style) => {
    const sides = [style.borderLeftWidth, style.borderRightWidth, style.borderBottomWidth];
    return (
      !unpainted.includes(style.backgroundColor) ||
      sides.some((width) => Number.parseFloat(width) > 0)
    );
  };
  globalThis.webSkill = {
    edged,
    laid,
    unpainted,
    // A box that draws edges of its own: a fill, a border or a shadow.
    framed: (element) => {
      const style = getComputedStyle(element);
      return edged(style) || style.boxShadow !== "none";
    },
    // The lines `cells` sit on, each the cells that stand beside one
    // another, wherever each starts: cards of unlike heights set on
    // their middles or their feet still share a row.
    lines: (cells) => {
      const found = [];
      for (const cell of cells) {
        const box = laid(cell);
        const [top, bottom] = [box.top, box.top + box.height];
        const line = found.find((held) => top < held.bottom - 2 && bottom > held.top + 2);
        if (line === undefined) {
          found.push({ top, bottom, cells: [cell] });
        } else {
          line.top = Math.min(line.top, top);
          line.bottom = Math.max(line.bottom, bottom);
          line.cells.push(cell);
        }
      }
      return found.map((line) => line.cells);
    },
    // Text kept for a screen reader alone, clipped to a pixel, isn't shown:
    // `element` or a box round it, up to `root`, is clipped away. A wrapper
    // laid out as its children (display: contents) has no box to be clipped
    // to, so it is passed over.
    forEarsOnly: (element, root) => {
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
    },
    // Escape, pressed on the Keys list `heading` heads. A script's key is
    // made up, sent with its old number since a page may still tell Escape
    // by that alone, and a browser acts on no made-up key: on a real one it
    // asks the layer shown last, and closes it unless it is a dialog
    // closedby none (which one never shown modal is, left to itself). A
    // manual popover is no such layer, so the key goes on to what is round
    // it; a dialog that stays is one, so nothing round it is asked. That
    // part is done here, on the layer round the heading the key reaches,
    // and only when the page let the key through. Which layer was shown
    // last can't be read from a page, so another one up beside the list,
    // in a shadow root too, is named and nothing is closed, unless it was
    // up as this file ran: that one was shown before the list and is asked
    // after it. (Two up at a load close on one key, so a list bare in the
    // first goes too; where a person showed each by a key, only the second
    // closes, and that page is passed, wrongly.) A sheet round the list as
    // drawn, by a slot too, is taken as shown before it, as a page shows
    // one: a real Escape then closes the list whatever the sheet is, and
    // naming a sheet that stays would fail each such page for the one that
    // shows its sheet after the list in it, which is passed. A closed
    // shadow root isn't seen, nor a watcher the page made itself. It
    // answers with what keeps the list up, "" where nothing seen here does;
    // a page that hides its own list on the key has done so by then.
    escaped: (heading) => {
      const key = { key: "Escape", code: "Escape", keyCode: 27, which: 27 };
      const heard = (document.activeElement ?? document.body).dispatchEvent(
        new KeyboardEvent("keydown", { ...key, bubbles: true, cancelable: true, composed: true }),
      );
      if (rested === null) {
        return "what is up can't be read here, so what a real Escape closes can't be told";
      }
      const card = (layer) => layer.matches(":popover-open");
      const passed = (layer) => card(layer) && layer.popover === "manual";
      // A browser that doesn't say how a dialog closes closes one shown modal.
      const by = (dialog) =>
        dialog.closedBy ?? (dialog.matches(":modal") ? "closerequest" : "none");
      const near = heading.closest(layers);
      let closes = near;
      while (closes !== null && passed(closes)) {
        closes = closes.parentElement?.closest(layers) ?? null;
      }
      if (near === null) {
        return "";
      }
      const held = closes === null || (!card(closes) && by(closes) === "none");
      if (held && card(near)) {
        return "its popover is manual, which no Escape puts away: write popover alone";
      }
      if (held) {
        return near.matches(":modal")
          ? 'its dialog is closedby="none", which no Escape closes: leave closedby out'
          : "its dialog isn't modal, which no Escape closes: open it by showModal()";
      }
      // What is round the heading as it is drawn, out through the slot that
      // shows it and the host of each shadow root: the path the browser
      // gives an event sent from it. A page's own nodes can't be asked,
      // since a form answers for its parent, or for whether it contains
      // one, with a control so named. The event is a keyboard one, of a
      // name no page listens for, only because that is the one kind of
      // event this rule already makes.
      let round = [];
      const keep = (event) => {
        round = event.composedPath();
      };
      heading.addEventListener("webskill-round", keep, { once: true });
      heading.dispatchEvent(new KeyboardEvent("webskill-round"));
      const beside = up(document).some(
        (layer) => !(passed(layer) || rested.has(layer) || round.includes(layer)),
      );
      if (beside) {
        const last = "and Escape closes the one shown last, which can't be told here";
        return `another layer is up that the list isn't in, ${last}: show the list alone`;
      }
      if (!heard) {
        const refused = "the page's own keydown refused the key, so a browser closes nothing";
        return `${refused}: hide the list there, or let the key through`;
      }
      if (card(closes)) {
        closes.hidePopover();
        return "";
      }
      if (typeof closes.requestClose !== "function") {
        return "this browser can't ask a dialog to close as Escape asks, so it can't be told here";
      }
      closes.requestClose();
      const cancelled = "its dialog refused the cancel an Escape sends it: let that cancel through";
      return closes.open ? cancelled : "";
    },
  };
})()
