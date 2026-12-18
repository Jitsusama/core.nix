// (The retest's evaluate.js; the probes are core.nix main's, from this helper's agent folder.)
// Part 2's measuring of one built page, run as a codemode script (the browser tools
// are only reachable there). The caller sets RUNS = [[name, port], ...] above this text;
// each run's ./site is already served on its port (serve_all.sh). For each run it writes
// p2/eval/<run>.json: the five browser checks at 375, 768 and 1280 wide, the web-design
// skill's probes at its own desk and phone windows, what the page holds, its console
// errors and failed requests, and photographs for the panel (first screens and the
// whole page at a desk's width).
const P2 = "<workspaces>/QEST-20261218-A04Z5U/p3";
const SKILL = "<workspaces>/QEST-20261218-A04Z5U/agent/skills/web-design";
const PROBES = ["gate", "help", "layout", "column", "first", "walls", "orphans", "words", "floor", "pixels", "names", "rest", "svgtext"];
const KINDS = ["visual", "accessibility", "typography", "keyboard", "design"];
const sh = async (command) => (await tools.bash({ command })).output;
const source = {};
for (const name of ["seen", ...PROBES]) source[name] = await sh(`cat ${SKILL}/${name}.js`);
const said = (value) => String(value);
const pause = (ms) => tools.browser_do({ kind: "wait", for: "duration", ms });
let bundle = null;
const shoot = async (args, to) => {
  if (bundle) await sh(`mkdir -p ${bundle}`);
  // Any headless session starting on this machine may reap this browser's picture folder;
  // a shot that finds it gone names the path, so the folder is made again and the shot retaken.
  let shot = "";
  for (let attempt = 0; attempt < 4; attempt++) {
    try { shot = said(await tools.browser_see({ kind: "shot", ...args })); break; }
    catch (error) {
      const lost = String(error.message).match(/'(\/[^']+)\/[^\/']+\.png'/);
      if (!lost || attempt === 3) throw error;
      await sh(`mkdir -p ${lost[1]}`);
    }
  }
  const files = [...shot.matchAll(/(\/\S+\.png)/g)].map((m) => m[1]);
  if (files.length) bundle = files[0].replace(/\/[^\/]+$/, "");
  const kept = [];
  for (let i = 0; i < files.length; i++) {
    const name = files.length > 1 ? `${to}-${String(i + 1).padStart(2, "0")}.png` : `${to}.png`;
    await sh(`cp ${files[i]} ${P2}/photos/${name}`);
    kept.push(name);
  }
  return kept;
};
const done = [];
await sh(`mkdir -p ${P2}/eval ${P2}/photos`);
for (const [run, port] of RUNS) {
  const url = `http://127.0.0.1:${port}/`;
  const out = { run, url, checks: {}, probes: { desk: {}, phone: {} }, photos: {} };
  try {
    await tools.browser_go({ kind: "emulate", device: "none", width: 1280, height: 900, colorScheme: "dark" });
    await tools.browser_go({ url });
    await pause(1500);
    out.holds = said(await tools.browser_do({ kind: "eval", expression: `JSON.stringify({
      title: document.title, words: (document.body.innerText.match(/\\S+/g) || []).length,
      h1: document.querySelectorAll("h1").length, headings: document.querySelectorAll("h1,h2,h3,h4").length,
      images: document.images.length, drawings: document.querySelectorAll("svg,canvas").length,
      tables: document.querySelectorAll("table").length, scripts: document.scripts.length,
      sheets: document.styleSheets.length, folds: document.querySelectorAll("details").length,
      controls: document.querySelectorAll("button,a[href],input,select,summary").length,
      pages: [...new Set([...document.querySelectorAll("a[href]")].map((a) => new URL(a.getAttribute("href"), location.href).href).filter((h) => h.startsWith(location.origin)).map((h) => h.split("#")[0]))],
      outside: [...new Set(performance.getEntriesByType("resource").map((e) => e.name).filter((n) => !n.startsWith(location.origin)))],
      faces: [...new Set([...document.fonts].filter((f) => f.status === "loaded").map((f) => f.family))],
      body: getComputedStyle(document.body).fontFamily.slice(0, 80), ground: getComputedStyle(document.body).backgroundColor,
      height: document.documentElement.scrollHeight, lang: document.documentElement.lang,
      light: !!matchMedia("(prefers-color-scheme: light)").media })` }));
    // The eval's answer is cut to a couple of thousand characters, so the page's words are read in pieces.
    // Folds are opened first so the words behind them are read too; the page is loaded afresh after.
    await tools.browser_do({ kind: "eval", expression: `document.querySelectorAll("details").forEach((d) => { d.open = true; }), 1` });
    await pause(1200);
    out.text = "";
    for (let at = 0; at < 60000; at += 1200) {
      const piece = said(await tools.browser_do({ kind: "eval", expression: `JSON.stringify(document.body.innerText.slice(${at}, ${at + 1200}))` }));
      let words = "";
      try { words = JSON.parse(piece.slice(piece.indexOf('"'))); } catch (error) { out.textError = piece.slice(0, 200); }
      out.text += words;
      if (words.length < 1200) break;
    }
    out.foldsOpened = 2;
    await tools.browser_go({ url });
    await pause(1200);
    for (const kind of KINDS) {
      try { out.checks[kind] = said(await tools.browser_check({ kind, widths: [375, 768, 1280] })); }
      catch (error) { out.checks[kind] = "ERR " + error.message; }
    }
    out.errors = said(await tools.browser_see({ kind: "logs", level: "error" })).slice(0, 3000);
    out.failed = said(await tools.browser_see({ kind: "requests", filter: "failed" })).slice(0, 3000);
    for (const [label, width, height] of [["desk", 1440, 900], ["phone", 390, 844]]) {
      await tools.browser_go({ kind: "emulate", device: "none", width, height, colorScheme: "dark" });
      for (const probe of PROBES) {
        try {
          await tools.browser_go({ url });
          await pause(700);
          out.probes[label][probe] = said(await tools.browser_do({ kind: "eval", expression: source.seen + ";\n" + source[probe] })).slice(0, 20000);
          // The skill's first-screen probe throws on a link inside a drawing, whose href is
          // no string. Where it does, it is run again with that one line mended, and marked.
          if (probe === "first" && out.probes[label][probe].includes("url.split is not a function")) {
            const mended = source[probe].replace('const address = (url) => url.split("#")[0];',
              'const address = (url) => String(url && url.baseVal !== undefined ? new URL(url.baseVal, location.href).href : url).split("#")[0];');
            out.probes[label][probe] = said(await tools.browser_do({ kind: "eval", expression: source.seen + ";\n" + mended })).slice(0, 20000);
            out.mended = (out.mended || []).concat(label + ":first");
          }
        } catch (error) { out.probes[label][probe] = "ERR " + error.message; }
      }
    }
    await tools.browser_go({ kind: "emulate", device: "none", width: 1440, height: 900, colorScheme: "dark" });
    await tools.browser_go({ url });
    await pause(1500);
    out.photos.desk = await shoot({}, `${run}-desk`);
    // The whole page comes back as tiles 1280 by 900, so it is taken at that width.
    await tools.browser_go({ kind: "emulate", device: "none", width: 1280, height: 900, colorScheme: "dark" });
    await tools.browser_go({ url });
    await pause(1000);
    // The tool's own whole-page shot left parts of a long page out, so the page is scrolled a
    // screen at a time and each screen photographed, up to eight.
    out.photos.whole = [];
    await sh(`rm -f ${P2}/photos/${run}-whole-*.png`);
    const tall = Number(said(await tools.browser_do({ kind: "eval", expression: "document.documentElement.scrollHeight" })).replace(/\D/g, "")) || 900;
    out.height1280 = tall;
    for (let i = 0; i < 8 && i * 900 < tall; i++) {
      await tools.browser_do({ kind: "eval", expression: `window.scrollTo({ top: ${i * 900}, behavior: "instant" }), 1` });
      await pause(400);
      out.photos.whole.push(...(await shoot({}, `${run}-whole-${String(i + 1).padStart(2, "0")}`)));
    }
    await tools.browser_go({ kind: "emulate", device: "none", width: 1440, height: 900, colorScheme: "light" });
    await tools.browser_go({ url });
    await pause(1000);
    out.photos.light = await shoot({}, `${run}-light`);
    await tools.browser_go({ kind: "close" });
    await tools.browser_go({ kind: "open", url });
    await tools.browser_go({ kind: "emulate", device: "iPhone 8", colorScheme: "dark" });
    await tools.browser_go({ url });
    await pause(1500);
    out.photos.phone = await shoot({}, `${run}-phone`);
    await tools.browser_go({ kind: "close" });
    await tools.browser_go({ kind: "open", url });
  } catch (error) { out.error = String(error.message).slice(0, 500); }
  await tools.write({ path: `${P2}/eval/${run}.json`, content: JSON.stringify(out, null, 1) });
  done.push(`${run} ${out.error || "ok"} ${Object.keys(out.checks).length} checks, ${Object.values(out.photos).flat().length} photos`);
}
return done.join("\n");
