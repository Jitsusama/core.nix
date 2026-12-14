// What the gate's probes share (checks.md): run this in the page first, then
// any probe beside it. first.js, floor.js, gate.js, names.js, orphans.js,
// rest.js and words.js each ask it the one question they once answered with a
// copy of their own, and two of the seven copies had drifted; gate.js and
// help.js ask it to press Escape on a Keys list, which each once did by a
// copy of its own that only one test held to a browser. It leaves one
// name on the page, webSkill, and answers nothing. It ends without a
// semicolon, since an eval asked for one expression answers nothing for a
// statement; whatever runs it and a probe as one text puts a semicolon
// between them.
(() => {
  globalThis.webSkill = {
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
    // closes the layer shown last, a popover that isn't manual or a dialog
    // that isn't closedby none (which one never shown modal is, left to
    // itself). So that part is done here, on the nearest such layer round
    // the heading, and only when the page let the key through. It answers
    // with what keeps the list up, "" where nothing seen here does; a page
    // that hides its own list on the key has done so by then.
    escaped: (heading) => {
      const key = { key: "Escape", code: "Escape", keyCode: 27, which: 27 };
      const heard = (document.activeElement ?? document.body).dispatchEvent(
        new KeyboardEvent("keydown", { ...key, bubbles: true, cancelable: true, composed: true }),
      );
      const layers = "dialog[open], [popover]:popover-open";
      const card = (layer) => layer.matches(":popover-open");
      const stays = (layer) =>
        card(layer) ? layer.popover === "manual" : layer.closedBy === "none";
      const near = heading.closest(layers);
      let closes = near;
      while (closes !== null && stays(closes)) {
        closes = closes.parentElement?.closest(layers) ?? null;
      }
      if (near === null) {
        return "";
      }
      if (closes === null && card(near)) {
        return "its popover is manual, which no Escape puts away: write popover alone";
      }
      if (closes === null) {
        return near.matches(":modal")
          ? 'its dialog is closedby="none", which no Escape closes: leave closedby out'
          : "its dialog isn't modal, which no Escape closes: open it by showModal()";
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
