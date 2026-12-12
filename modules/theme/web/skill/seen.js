// What the gate's probes share (checks.md): run this in the page first, then
// any probe beside it. first.js, floor.js, gate.js, names.js, orphans.js,
// rest.js and words.js each ask it the one question they once answered with a
// copy of their own, and two of the seven copies had drifted. It leaves one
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
  };
})()
