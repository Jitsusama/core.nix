#!/usr/bin/env node
// Measure built pages as layout, by script, from the DOM and from a screenshot.
//
//   node measure.js <list> <out>
//
// <list>: one page a line, "<name> <folder holding index.html>". For each page, <out> gets
//   m/<name>.json       what was measured at a desk's window (1440 by 900) and a phone's
//                       (390 by 844), dark look, with the page's words at four depths:
//                       the first screen, a skim (headings and each section's first
//                       sentence), the page as it loads, and the page with every fold opened
//   shots/<name>-<desk|phone>-first.png   the first screen, as a reader meets it
//   shots/<name>-<desk|phone>-full.png    the whole page
//
// Nothing here asks a model anything. The page is served from its own folder on a
// loopback port of its own, so a page that names its files from the root loads whole.
const http = require("http");
const fs = require("fs");
const path = require("path");
const { chromium } = require(process.env.PLAYWRIGHT || "<store>/playwright-core-1.64.1");
const CHROME = process.env.CHROME || "<store>/chromium-157.0.8103.50/bin/chromium";
const WINDOWS = { desk: { width: 1440, height: 900, scale: 1 }, phone: { width: 390, height: 844, scale: 2 } };
const TYPES = { ".html": "text/html; charset=utf-8", ".css": "text/css", ".js": "text/javascript", ".mjs": "text/javascript",
  ".json": "application/json", ".svg": "image/svg+xml", ".png": "image/png", ".jpg": "image/jpeg", ".jpeg": "image/jpeg",
  ".webp": "image/webp", ".gif": "image/gif", ".ico": "image/x-icon", ".woff2": "font/woff2", ".woff": "font/woff",
  ".ttf": "font/ttf", ".otf": "font/otf", ".txt": "text/plain; charset=utf-8", ".md": "text/markdown; charset=utf-8",
  ".xml": "application/xml", ".webmanifest": "application/manifest+json" };

function serve(root) {
  const server = http.createServer((req, res) => {
    let file = path.normalize(path.join(root, decodeURIComponent(req.url.split("?")[0].split("#")[0])));
    if (!file.startsWith(root)) { res.writeHead(403).end(); return; }
    if (fs.existsSync(file) && fs.statSync(file).isDirectory()) file = path.join(file, "index.html");
    if (!fs.existsSync(file)) { res.writeHead(404).end("not found"); return; }
    res.writeHead(200, { "content-type": TYPES[path.extname(file).toLowerCase()] || "application/octet-stream" });
    fs.createReadStream(file).pipe(res);
  });
  return new Promise((done) => server.listen(0, "127.0.0.1", () => done(server)));
}

// Runs in the page. Everything it answers is plain data.
function inPage() {
  const vw = innerWidth, vh = innerHeight;
  // Any colour CSS can name (oklch, lab, color-mix, display-p3) as sRGB: painted on a pixel and read back.
  const pixel = document.createElement("canvas");
  pixel.width = pixel.height = 1;
  const paint = pixel.getContext("2d", { willReadFrequently: true });
  const known = new Map();
  const rgba = (text) => {
    if (!text || text === "none") return null;
    if (known.has(text)) return known.get(text);
    let found = null;
    const got = text.match(/^rgba?\(([^)]+)\)$/);
    if (got) {
      const parts = got[1].split(/[,\/\s]+/).filter(Boolean).map(Number);
      found = [parts[0], parts[1], parts[2], parts.length > 3 ? parts[3] : 1];
    } else {
      paint.clearRect(0, 0, 1, 1);
      paint.fillStyle = "rgba(0,0,0,0)";
      paint.fillStyle = text;
      paint.fillRect(0, 0, 1, 1);
      const d = paint.getImageData(0, 0, 1, 1).data;
      found = [d[0], d[1], d[2], d[3] / 255];
    }
    known.set(text, found);
    return found;
  };
  const over = (top, under) => {
    const a = top[3];
    return [top[0] * a + under[0] * (1 - a), top[1] * a + under[1] * (1 - a), top[2] * a + under[2] * (1 - a), 1];
  };
  const luminance = (c) => {
    const f = (v) => { v /= 255; return v <= 0.03928 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4; };
    return 0.2126 * f(c[0]) + 0.7152 * f(c[1]) + 0.0722 * f(c[2]);
  };
  const contrast = (a, b) => { const x = luminance(a), y = luminance(b); return (Math.max(x, y) + 0.05) / (Math.min(x, y) + 0.05); };
  // How far a colour stands from grey: its chroma, 0 to 1 (a cream or an off-white stays low).
  const saturation = (c) => (Math.max(c[0], c[1], c[2]) - Math.min(c[0], c[1], c[2])) / 255;
  const hue = (c) => { const r = c[0] / 255, g = c[1] / 255, b = c[2] / 255, max = Math.max(r, g, b), min = Math.min(r, g, b); if (max === min) return 0; const d = max - min; let h = max === r ? ((g - b) / d) % 6 : max === g ? (b - r) / d + 2 : (r - g) / d + 4; h *= 60; return h < 0 ? h + 360 : h; };
  const scheme = getComputedStyle(document.documentElement).colorScheme || "";
  const canvas = matchMedia("(prefers-color-scheme: dark)").matches && /dark/.test(scheme) ? [18, 18, 18, 1] : [255, 255, 255, 1];
  const ground = (el) => {
    // The colour behind an element's text: its own and its ancestors' backgrounds, laid over one another.
    const layers = [];
    let picture = false;
    for (let at = el; at && at.nodeType === 1; at = at.parentElement || (at.getRootNode() && at.getRootNode().host)) {
      const style = getComputedStyle(at);
      if (style.backgroundImage && style.backgroundImage !== "none") picture = true;
      const c = rgba(style.backgroundColor);
      if (c && c[3] > 0) { layers.push(c); if (c[3] >= 0.999) break; }
    }
    let under = canvas;
    for (const c of layers.reverse()) under = over(c, under);
    return { colour: under, picture };
  };
  const shown = (el) => {
    if (!el || !el.isConnected) return false;
    if (el.checkVisibility && !el.checkVisibility({ checkOpacity: true, checkVisibilityCSS: true })) return false;
    if (el.closest("[aria-hidden='true']") && !el.closest("svg")) return false;
    return true;
  };
  const block = (el) => {
    for (let at = el; at; at = at.parentElement) {
      const d = getComputedStyle(at).display;
      if (!/^inline/.test(d) && d !== "contents") return at;
    }
    return document.body;
  };

  // Every run of text a reader can see, with how it is set.
  const runs = [];
  const walker = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
  const range = document.createRange();
  for (let node = walker.nextNode(); node; node = walker.nextNode()) {
    const words = node.nodeValue.replace(/\s+/g, " ").trim();
    const el = node.parentElement;
    if (!words || !el || /^(SCRIPT|STYLE|NOSCRIPT|TEMPLATE|TITLE)$/i.test(el.tagName) || !shown(el)) continue;
    range.selectNodeContents(node);
    const rects = [...range.getClientRects()].filter((r) => r.width > 0 && r.height > 0);
    if (!rects.length) continue;
    const style = getComputedStyle(el);
    const inSvg = !!el.closest("svg");
    let colour = rgba(inSvg ? style.fill : style.color) || rgba(style.color) || [0, 0, 0, 1];
    const behind = ground(inSvg ? el.closest("svg") : el);
    const opacity = (() => { let o = 1; for (let at = el; at && at.nodeType === 1; at = at.parentElement) o *= parseFloat(getComputedStyle(at).opacity || 1); return o; })();
    colour = over([colour[0], colour[1], colour[2], colour[3] * opacity], behind.colour);
    const size = inSvg ? rects[0].height / 1.15 : parseFloat(style.fontSize);
    const top = Math.min(...rects.map((r) => r.top)) + scrollY, bottom = Math.max(...rects.map((r) => r.bottom)) + scrollY;
    const left = Math.min(...rects.map((r) => r.left)), right = Math.max(...rects.map((r) => r.right));
    const first = rects.some((r) => r.top + scrollY < vh - 4 && r.bottom + scrollY > 0 && r.left < vw && r.right > 0);
    const holder = block(el);
    const boxed = (() => {
      for (let at = el; at && at !== holder.parentElement; at = at.parentElement) {
        const s = getComputedStyle(at);
        const c = rgba(s.backgroundColor);
        if (at !== document.body && at !== document.documentElement && c && c[3] > 0.2 && at.getBoundingClientRect().width < vw * 0.6
            && contrast(over(c, behind.colour), ground(at.parentElement || at).colour) > 1.25) return true;
        if (at === holder) break;
      }
      return false;
    })();
    runs.push({ words, chars: words.length, size: Math.round(size * 2) / 2, weight: parseInt(style.fontWeight, 10) || 400,
      italic: style.fontStyle === "italic", upper: style.textTransform === "uppercase", family: style.fontFamily.split(",")[0].replace(/["']/g, "").trim(),
      colour: colour.slice(0, 3).map(Math.round), ground: behind.colour.slice(0, 3).map(Math.round), picture: behind.picture,
      ratio: Math.round(contrast(colour, behind.colour) * 100) / 100, sat: Math.round(saturation(colour) * 100) / 100, hue: Math.round(hue(colour)),
      top: Math.round(top), bottom: Math.round(bottom), left: Math.round(left), right: Math.round(right), first, svg: inSvg, boxed,
      heading: !!el.closest("h1,h2,h3,h4,h5,h6,[role=heading]"), link: !!el.closest("a[href],button,summary"),
      item: !!el.closest("li,dt,dd"), cell: !!el.closest("td,th"), nav: !!el.closest("nav,header nav,footer"),
      tag: el.tagName.toLowerCase() });
  }

  // The measure: for each block of running prose that wraps, the characters a full line holds.
  const measures = [];
  for (const el of document.querySelectorAll("p,li,dd,blockquote,figcaption")) {
    if (!shown(el) || el.closest("svg,nav")) continue;
    if (el.querySelector("p,li,dd,blockquote,table,ul,ol")) continue;
    const words = el.innerText.replace(/\s+/g, " ").trim();
    if (words.length < 60) continue;
    range.selectNodeContents(el);
    const rects = [...range.getClientRects()].filter((r) => r.width > 0 && r.height > 0);
    const lines = new Map();
    for (const r of rects) { const key = Math.round(r.top / 4); const at = lines.get(key) || { left: r.left, right: r.right }; at.left = Math.min(at.left, r.left); at.right = Math.max(at.right, r.right); lines.set(key, at); }
    if (lines.size < 2) continue;
    const widths = [...lines.values()].map((l) => l.right - l.left);
    const inked = widths.reduce((a, b) => a + b, 0);
    const full = Math.max(...widths);
    measures.push({ chars: words.length, lines: lines.size, measure: Math.round(full / (inked / words.length)), width: Math.round(full),
      tag: el.tagName.toLowerCase(), size: parseFloat(getComputedStyle(el).fontSize) });
  }

  // A skim: each heading and the first sentence of what stands under it, as a reader's eye would take them.
  const sentence = (text) => {
    const clean = text.replace(/\s+/g, " ").trim();
    const found = clean.match(/^.*?[.!?…](?=\s+["“(A-Z0-9]|\s*$)/);
    return (found ? found[0] : clean).slice(0, 320);
  };
  const skim = [];
  let open = { heading: null, level: 0, text: "" };
  const close = () => { if (open.heading !== null || open.text.trim()) skim.push({ heading: open.heading, level: open.level, first: sentence(open.text) }); };
  const isHeading = (el) => /^H[1-6]$/.test(el.tagName) || el.getAttribute("role") === "heading" || el.tagName === "SUMMARY";
  const tree = document.createTreeWalker(document.body, NodeFilter.SHOW_ELEMENT | NodeFilter.SHOW_TEXT);
  let inside = null;
  for (let node = tree.nextNode(); node; node = tree.nextNode()) {
    if (node.nodeType === 1) {
      if (isHeading(node) && shown(node) && !node.closest("svg") && !(inside && inside.contains(node))) {
        close();
        open = { heading: node.innerText.replace(/\s+/g, " ").trim(), level: /^H/.test(node.tagName) ? +node.tagName[1] : 7, text: "" };
        inside = node;
      }
      continue;
    }
    const el = node.parentElement;
    if (inside && inside.contains(node)) continue;
    if (!el || /^(SCRIPT|STYLE|NOSCRIPT|TEMPLATE)$/i.test(el.tagName) || el.closest("svg,nav") || !shown(el)) continue;
    if (open.text.length < 1200) {
      const piece = node.nodeValue.replace(/\s+/g, " ");
      // A new block starts a new sentence for the skimmer, whatever its punctuation.
      const edge = open.text.trim() && block(el) !== open.lastBlock && !/[.!?…:]\s*$/.test(open.text.trim()) ? ". " : "";
      open.text += edge + piece;
      open.lastBlock = block(el);
    }
  }
  close();

  // The same skim by eye: a line set a quarter larger than body text, and short, heads a part
  // as a marked-up heading does, since a reader skimming takes what stands out, whatever its tag.
  const sizes = new Map();
  for (const r of runs) if (!r.svg && !r.heading && !r.nav) sizes.set(r.size, (sizes.get(r.size) || 0) + r.chars);
  const bodySize = [...sizes.entries()].sort((a, b) => b[1] - a[1])[0]?.[0] || 16;
  const skimSeen = [];
  let part = { heading: null, level: 0, text: "" };
  const shut = () => { if (part.heading !== null || part.text.trim()) skimSeen.push({ heading: part.heading, level: part.level, first: sentence(part.text) }); };
  const texts = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
  let within = null;
  for (let node = texts.nextNode(); node; node = texts.nextNode()) {
    const el = node.parentElement;
    if (!node.nodeValue.trim() || !el || /^(SCRIPT|STYLE|NOSCRIPT|TEMPLATE|TITLE)$/i.test(el.tagName) || el.closest("svg,nav") || !shown(el)) continue;
    if (within && within.contains(node)) continue;
    let head = el.closest("h1,h2,h3,h4,h5,h6,[role=heading],summary");
    let level = head ? (/^H/.test(head.tagName) ? +head.tagName[1] : 7) : 0;
    if (!head) {
      const holder = block(el);
      const words = holder.innerText.replace(/\s+/g, " ").trim().split(" ").length;
      if (parseFloat(getComputedStyle(el).fontSize) >= bodySize * 1.25 && words <= 14 && holder !== document.body) { head = holder; level = 5; }
    }
    if (head) {
      shut();
      part = { heading: head.innerText.replace(/\s+/g, " ").trim(), level, text: "" };
      within = head;
      continue;
    }
    if (part.text.length < 1200) {
      const edge = part.text.trim() && block(el) !== part.lastBlock && !/[.!?…:]\s*$/.test(part.text.trim()) ? ". " : "";
      part.text += edge + node.nodeValue.replace(/\s+/g, " ");
      part.lastBlock = block(el);
    }
  }
  shut();

  const count = (selector) => [...document.querySelectorAll(selector)].filter((el) => shown(el) && !el.closest("svg")).length;
  const text = document.body.innerText;
  return { vw, vh, height: document.documentElement.scrollHeight, wide: document.documentElement.scrollWidth,
    title: document.title, lang: document.documentElement.lang, canvas: getComputedStyle(document.body).backgroundColor,
    runs, measures, skim, skimSeen, bodySize, text,
    counts: { h1: count("h1"), headings: count("h1,h2,h3,h4,h5,h6"), paragraphs: count("p"), tables: count("table"), rows: count("tr"),
      lists: count("ul,ol,dl"), items: count("li,dt"), folds: document.querySelectorAll("details").length, images: count("img,picture"),
      drawings: [...document.querySelectorAll("svg,canvas")].filter((el) => shown(el) && el.getBoundingClientRect().width > 48).length,
      links: count("a[href]"), buttons: count("button,input,select,textarea"), figures: count("figure"), code: count("pre,code"),
      pages: [...new Set([...document.querySelectorAll("a[href]")].map((a) => { try { return new URL(a.getAttribute("href"), location.href); } catch (e) { return null; } })
        .filter((u) => u && u.origin === location.origin).map((u) => u.pathname))].length } };
}

// Runs in the page, folds closed: what the research cell's measures (its measures.md, M1 to M28)
// take from the DOM beyond what inPage reads. rubric.py turns these into its values and passes.
function inExtra() {
  const vw = innerWidth, vh = innerHeight;
  const root = document.querySelector("main") || document.body;
  const shown = (el) => !!el && el.isConnected && el.getClientRects().length > 0
    && (!el.checkVisibility || el.checkVisibility({ checkOpacity: true, checkVisibilityCSS: true }));
  const clean = (t) => (t || "").replace(/\s+/g, " ").trim();
  const words = (t) => clean(t).match(/\S*[\p{L}\p{N}]\S*/gu) || [];
  const CHROME = "nav,[role=navigation],footer,button,input,select,textarea,.skip,.skip-link,[class*=skip]";
  const chrome = (el) => !!el.closest(CHROME);
  const box = (el) => { const r = el.getBoundingClientRect(); return [Math.round(r.left), Math.round(r.top + scrollY), Math.round(r.right), Math.round(r.bottom + scrollY)]; };
  const all = (selector, within = root) => [...within.querySelectorAll(selector)].filter(shown);
  const prose = all("p,li,dd,blockquote").filter((el) => !el.closest("nav,table,figure,pre,code,svg") && !chrome(el)
    && !el.querySelector("p,li,dd,blockquote,ul,ol,table") && clean(el.innerText).length >= 40);

  // The body style: what sets the most characters of prose.
  const tally = new Map();
  for (const el of prose) {
    const s = getComputedStyle(el);
    const key = [s.fontFamily, s.fontSize, s.fontWeight, s.fontStyle].join("|");
    const at = tally.get(key) || { chars: 0, el };
    at.chars += clean(el.innerText).length;
    tally.set(key, at);
  }
  const bodyEl = [...tally.values()].sort((a, b) => b.chars - a.chars)[0]?.el || document.body;
  const bs = getComputedStyle(bodyEl);
  const body = { family: bs.fontFamily.split(",")[0].replace(/["']/g, "").trim(), size: parseFloat(bs.fontSize), weight: parseInt(bs.fontWeight, 10) || 400,
    italic: bs.fontStyle === "italic", colour: bs.color };
  const pen = document.createElement("canvas").getContext("2d");
  pen.font = `${bs.fontStyle} ${bs.fontWeight} ${bs.fontSize} ${bs.fontFamily}`;
  body.xheight = Math.round(pen.measureText("x").actualBoundingBoxAscent * 100) / 100;
  const range = document.createRange();
  const tops = (el) => { range.selectNodeContents(el); return [...new Set([...range.getClientRects()].filter((r) => r.height > 0).map((r) => Math.round(r.top)))].sort((a, b) => a - b); };
  const lined = prose.find((el) => { const s = getComputedStyle(el); return s.fontSize === bs.fontSize && s.fontFamily === bs.fontFamily && tops(el).length >= 3; });
  // The distance from one line to the next: the block's own line height where it is a length, else as drawn.
  const line = lined ? (() => {
    const set = parseFloat(getComputedStyle(lined).lineHeight);
    if (set > 0) return set;
    const t = tops(lined).filter((v, i, a) => i === 0 || v - a[i - 1] > body.size * 0.8);
    return t.length > 1 ? t[1] - t[0] : null;
  })() : null;
  body.leading = line ? Math.round(line / body.size * 100) / 100 : null;
  const gaps = [];
  for (const el of all("p")) {
    const next = el.nextElementSibling;
    if (next && next.tagName === "P" && shown(next)) gaps.push(next.getBoundingClientRect().top - el.getBoundingClientRect().bottom);
  }
  gaps.sort((a, b) => a - b);
  body.paraGap = gaps.length && line ? Math.round(gaps[gaps.length >> 1] / line * 100) / 100 : null;

  // The first screen: the title, the lede, the first figure and the chrome, as boxes.
  const h1 = all("h1", document)[0] || null;
  let lede = all(".lede,.lead,.standfirst,.dek", document)[0] || null;
  if (!lede && h1) {
    const after = all("p", document).filter((p) => h1.compareDocumentPosition(p) & Node.DOCUMENT_POSITION_FOLLOWING && !chrome(p) && clean(p.innerText).length >= 20);
    lede = after[0] || null;
  }
  const figures = all("figure,svg,img,canvas").filter((el) => (el.tagName === "FIGURE" || !el.closest("figure")) && !(el.parentElement && el.parentElement.closest("svg"))
    && el.getBoundingClientRect().width >= 96 && el.getBoundingClientRect().height >= 96);
  const chromes = all(CHROME, document).filter((el) => !(el.parentElement && el.parentElement.closest(CHROME)));
  let chromeArea = 0;
  for (const el of chromes) {
    const r = el.getBoundingClientRect();
    const w = Math.min(r.right, vw) - Math.max(r.left, 0), h = Math.min(r.bottom + scrollY, vh) - Math.max(r.top + scrollY, 0);
    if (w > 0 && h > 0) chromeArea += w * h;
  }
  const foldCross = all("p,h1,h2,h3,h4,li,figure,svg,img,table,pre").some((el) => { const r = el.getBoundingClientRect(); return r.top + scrollY < vh - 8 && r.bottom + scrollY > vh + 8; });
  let items = 0;
  for (const el of all("*", document.body)) {
    const r = el.getBoundingClientRect();
    if (r.top + scrollY >= vh - 4 || r.bottom + scrollY <= 0 || el.closest("svg") && el.tagName.toLowerCase() !== "svg") continue;
    if (/^(img|svg|canvas|video)$/i.test(el.tagName) || [...el.childNodes].some((n) => n.nodeType === 3 && /[\p{L}\p{N}]/u.test(n.nodeValue))) items++;
  }
  const first = { h1: h1 && box(h1), h1Words: h1 ? words(h1.innerText).length : 0, lede: lede && box(lede), ledeWords: lede ? words(lede.innerText).length : 0,
    ledeText: lede ? clean(lede.innerText).slice(0, 600) : null, figure: figures[0] ? box(figures[0]) : null, chrome: chromes.map(box).filter((b) => b[1] < vh),
    chromeAreaShare: chromeArea / (vw * vh), foldCross, items };

  // The skim layer's parts, in words.
  const heads = all("h2,h3,h4").filter((el) => !el.closest("svg"));
  const marked = [];
  for (const el of prose) for (const m of el.querySelectorAll("strong,b,em,i,mark")) if (shown(m) && clean(m.innerText) && clean(m.innerText) !== clean(el.innerText)) marked.push(words(m.innerText).length);
  const own = [];
  let between = 0, most = 0;
  const walk = document.createTreeWalker(root, NodeFilter.SHOW_TEXT);
  for (let node = walk.nextNode(); node; node = walk.nextNode()) {
    const el = node.parentElement;
    if (!el || !node.nodeValue.trim() || /^(SCRIPT|STYLE|NOSCRIPT|TEMPLATE)$/i.test(el.tagName) || chrome(el) || !shown(el)) continue;
    if (el.closest("h1,h2,h3,h4")) { most = Math.max(most, between); between = 0; continue; }
    const n = words(node.nodeValue).length;
    between += n;
    own.push(n);
  }
  most = Math.max(most, between);
  const skim = { headings: heads.map((el) => clean(el.innerText)), levels: heads.map((el) => +el.tagName[1]), marked: marked.reduce((a, b) => a + b, 0),
    captions: all("figcaption,caption").map((el) => words(el.innerText).length), summaries: all("details > summary").map((el) => clean(el.innerText)),
    maxBetween: most, ownWords: own.reduce((a, b) => a + b, 0) };

  // Emphasis inside prose.
  const colourOf = (el) => getComputedStyle(el).color;
  let proseWords = 0, markedWords = 0, linkWords = 0, capsRuns = 0, loudBlocks = 0, justified = 0, proseChars = 0, centredLong = 0;
  for (const el of prose) {
    if (el === lede) continue;  // a lede set apart as a whole is the page's opening, not a marking within prose
    let mine = 0, loud = 0;
    const inner = document.createTreeWalker(el, NodeFilter.SHOW_TEXT);
    for (let node = inner.nextNode(); node; node = inner.nextNode()) {
      const at = node.parentElement;
      const n = words(node.nodeValue).length;
      if (!n || !shown(at)) continue;
      const s = getComputedStyle(at);
      const link = !!at.closest("a[href]");
      const isMarked = !!at.closest("strong,b,em,i,mark,u") && el.contains(at.closest("strong,b,em,i,mark,u")) || (parseInt(s.fontWeight, 10) || 400) >= body.weight + 200
        || s.fontStyle === "italic" && !body.italic || !link && s.color !== colourOf(el) ;
      mine += n;
      if (isMarked) loud += n;
      if (link) linkWords += n;
      if (n > 4 && (s.textTransform === "uppercase" || /^[^a-z]*[A-Z][^a-z]*$/.test(node.nodeValue.trim()))) capsRuns++;
    }
    proseWords += mine; markedWords += loud;
    if (mine && loud / mine > 0.5) loudBlocks++;
    const s = getComputedStyle(el), chars = clean(el.innerText).length;
    proseChars += chars;
    if (s.textAlign === "justify") justified += chars;
    if (s.textAlign === "center" && tops(el).length >= 4) centredLong++;
  }
  const emphasis = { proseWords, markedWords, linkWords, capsRuns, loudBlocks, proseBlocks: prose.length, justifiedShare: proseChars ? justified / proseChars : 0, centredLong };

  // How close each heading sits to what it heads, against what it follows.
  const blocks = all("p,h1,h2,h3,h4,h5,h6,ul,ol,dl,figure,table,pre,blockquote,details,hr").concat(all("svg,img").filter((el) => !el.closest("figure") && el.getBoundingClientRect().width > 48));
  const rects = blocks.map((el) => ({ el, r: el.getBoundingClientRect() }));
  const ties = [];
  for (const h of heads) {
    const r = h.getBoundingClientRect();
    const beside = rects.filter((b) => b.el !== h && !b.el.contains(h) && !h.contains(b.el) && b.r.left < r.right && b.r.right > r.left);
    // A short line set close over a heading (a kicker, a number) is part of the heading, not what it follows.
    let top = r.top, above = null;
    for (const b of beside.filter((b) => b.r.bottom <= r.top + 1).sort((a, b) => b.r.bottom - a.r.bottom)) {
      if (b.r.bottom > top + 1) continue;
      if (b.el.tagName === "P" && top - b.r.bottom <= 24 && words(b.el.innerText).length <= 8) { top = b.r.top; continue; }
      above = b;
      break;
    }
    const below = beside.filter((b) => b.r.top >= r.bottom - 1).sort((a, b) => a.r.top - b.r.top)[0];
    if (above && below) ties.push({ level: +h.tagName[1], above: Math.round(top - above.r.bottom), below: Math.round(below.r.top - r.bottom) });
  }
  const lefts = new Map();
  const edgeBlocks = all("p,h1,h2,h3,h4,ul,ol,figure,table,pre,blockquote,details").filter((el) => !chrome(el) && getComputedStyle(el).textAlign !== "center");
  for (const el of edgeBlocks) { const key = Math.round(el.getBoundingClientRect().left / 2) * 2; lefts.set(key, (lefts.get(key) || 0) + 1); }
  const edges = [...lefts.entries()].filter(([, n]) => n / Math.max(1, edgeBlocks.length) >= 0.05).map(([left, n]) => [left, n]);

  // Links and folds: do their names say what is behind them.
  const VAGUE = new Set(["here", "click here", "this", "link", "more", "read more", "learn more", "see more", "details", "info"]);
  const links = all("a[href]").filter((a) => !chrome(a));
  const named = links.map((a) => clean(a.innerText).toLowerCase().replace(/[^\p{L}\p{N} ]/gu, "").trim());
  const byName = new Map();
  links.forEach((a, i) => { const set = byName.get(named[i]) || new Set(); set.add(a.href); byName.set(named[i], set); });
  const scent = { links: links.length, vague: named.filter((n) => VAGUE.has(n)).length, linkWords: named.map((n) => words(n).length),
    twins: [...byName.entries()].filter(([n, set]) => n && set.size > 1).length,
    bareSummaries: all("details > summary").filter((el) => { const n = words(el.innerText).length; return n < 3 || n > 15; }).length };

  // Figures and tables.
  const figureCensus = figures.map((el) => {
    const cap = el.tagName === "FIGURE" ? el.querySelector("figcaption") : null;
    const svg = el.tagName.toLowerCase() === "svg" ? el : el.querySelector("svg");
    const labels = svg ? [...svg.querySelectorAll("text")].filter(shown).map((t) => t.getBoundingClientRect().height / 1.15) : [];
    return { tag: el.tagName.toLowerCase(), caption: cap ? words(cap.innerText).length : 0, labelMin: labels.length ? Math.round(Math.min(...labels) * 10) / 10 : null, box: box(el) };
  });
  const tables = all("table").map((t) => {
    const rows = [...t.querySelectorAll("tr")];
    const bodyRows = rows.filter((r) => r.querySelector("td"));
    const cols = Math.max(0, ...rows.map((r) => r.children.length));
    let ragged = 0, numeric = 0;
    for (let c = 0; c < cols; c++) {
      const cells = bodyRows.map((r) => r.children[c]).filter(Boolean);
      const nums = cells.filter((cell) => /^[\s$€£~≈<>±+-]*\d[\d,.\s]*(%|[a-zA-Zµ°/]{0,6})?\s*$/.test(clean(cell.innerText)));
      if (cells.length >= 2 && nums.length / cells.length >= 0.8) {
        numeric++;
        const s = getComputedStyle(nums[0]);
        if (!/right|end/.test(s.textAlign) || !/tabular-nums/.test(s.fontVariantNumeric) && !/mono/i.test(s.fontFamily)) ragged++;
      }
    }
    return { rows: rows.length, cols, headed: !!t.querySelector("th"), numeric, ragged, proseCells: [...t.querySelectorAll("td,th")].filter((cell) => words(cell.innerText).length > 25).length };
  });

  // Wayfinding, folds, and whether one kind of thing keeps one look.
  const levels = all("h1,h2,h3,h4,h5,h6", document).filter((el) => !el.closest("svg")).map((el) => +el.tagName[1]);
  const h2s = all("h2");
  const way = { screens: document.documentElement.scrollHeight / vh, h1: all("h1", document).length, skipped: levels.filter((l, i) => i && l > levels[i - 1] + 1).length,
    h2Linkable: h2s.length ? h2s.filter((h) => h.id || h.closest("section[id],article[id],div[id]")).length / h2s.length : 1,
    outline: [...document.querySelectorAll("nav")].some((n) => [...n.querySelectorAll("a[href^='#']")].length >= 3),
    current: !!document.querySelector("[aria-current]"), folds: document.querySelectorAll("details:not([open])").length };
  const kinds = {};
  for (const kind of ["h2", "h3", "h4", "figcaption", "summary", "th", "blockquote", "strong"]) {
    const seen = new Map();
    const els = all(kind).filter((el) => !el.closest("svg"));
    for (const el of els) { const s = getComputedStyle(el); const key = [s.fontFamily.split(",")[0], s.fontSize, s.fontWeight, s.fontStyle, s.color, s.textTransform, s.textDecorationLine].join("|"); seen.set(key, (seen.get(key) || 0) + 1); }
    const kept = [...seen.values()].filter((n) => !(n === 1 && els.length >= 5));
    if (els.length) kinds[kind] = { count: els.length, looks: kept.length };
  }
  const headStyles = {};
  for (const kind of ["h1", "h2", "h3", "h4"]) {
    const el = all(kind, document).filter((e) => !e.closest("svg"))[0];
    if (el) { const s = getComputedStyle(el); headStyles[kind] = { size: parseFloat(s.fontSize), weight: parseInt(s.fontWeight, 10) || 400, italic: s.fontStyle === "italic", family: s.fontFamily.split(",")[0].replace(/["']/g, "").trim() }; }
  }
  const running = document.getAnimations ? document.getAnimations().filter((a) => a.playState === "running").length : 0;
  return { body, first, skim, emphasis, ties, edges, scent, figures: figureCensus, tables, way, kinds, headStyles, runningReduced: running };
}

// Runs in the page with motion allowed: what still moves, and how much of the window sticks.
function inMotion() {
  const live = document.getAnimations ? document.getAnimations().filter((a) => a.playState === "running") : [];
  const endless = live.filter((a) => { try { return a.effect.getComputedTiming().iterations === Infinity; } catch (e) { return false; } }).length;
  return { running: live.length, endless, autoplay: document.querySelectorAll("video[autoplay],audio[autoplay],marquee").length };
}

// Runs in a blank page: what a picture of the first screen holds, pixel by pixel.
function inPicture(dataUrl) {
  return new Promise((done) => {
    const img = new Image();
    img.onload = () => {
      const c = document.createElement("canvas");
      c.width = img.width; c.height = img.height;
      const g = c.getContext("2d", { willReadFrequently: true });
      g.drawImage(img, 0, 0);
      const { data } = g.getImageData(0, 0, c.width, c.height);
      const tally = new Map();
      for (let i = 0; i < data.length; i += 4 * 7) { const key = (data[i] >> 3) << 10 | (data[i + 1] >> 3) << 5 | (data[i + 2] >> 3); tally.set(key, (tally.get(key) || 0) + 1); }
      const [key] = [...tally.entries()].sort((a, b) => b[1] - a[1])[0];
      const bg = [((key >> 10) & 31) << 3, ((key >> 5) & 31) << 3, (key & 31) << 3];
      let ink = 0, vivid = 0;
      const rows = new Uint8Array(c.height), cols = new Uint8Array(c.width), hues = new Array(12).fill(0);
      for (let y = 0; y < c.height; y++) for (let x = 0; x < c.width; x++) {
        const i = (y * c.width + x) * 4, r = data[i], gr = data[i + 1], b = data[i + 2];
        if (Math.abs(r - bg[0]) + Math.abs(gr - bg[1]) + Math.abs(b - bg[2]) > 48) {
          ink++; rows[y] = 1; cols[x] = 1;
          const max = Math.max(r, gr, b), min = Math.min(r, gr, b);
          if (max - min > 70) { vivid++; const d = max - min; let h = max === r ? ((gr - b) / d) % 6 : max === gr ? (b - r) / d + 2 : (r - gr) / d + 4; h = (h * 60 + 360) % 360; hues[Math.floor(h / 30)]++; }
        }
      }
      let band = 0, longest = 0, firstInk = -1, lastInk = 0;
      for (let y = 0; y < c.height; y++) { if (rows[y]) { if (firstInk < 0) firstInk = y; lastInk = y; band = 0; } else { band++; longest = Math.max(longest, band); } }
      const total = c.width * c.height;
      done({ width: c.width, height: c.height, ground: bg, ink: ink / total, vivid: vivid / total,
        hues: hues.filter((n) => n / total > 0.0005).length, inkedRows: rows.reduce((a, b) => a + b, 0) / c.height,
        inkedCols: cols.reduce((a, b) => a + b, 0) / c.width, longestEmptyBand: longest / c.height,
        firstInk: firstInk / c.height, lastInk: lastInk / c.height });
    };
    img.src = dataUrl;
  });
}

(async () => {
  const [list, out] = process.argv.slice(2);
  fs.mkdirSync(path.join(out, "m"), { recursive: true });
  fs.mkdirSync(path.join(out, "shots"), { recursive: true });
  const pages = fs.readFileSync(list, "utf8").split("\n").map((l) => l.trim().split(/\s+/)).filter((l) => l.length === 2);
  const browser = await chromium.launch({ executablePath: CHROME, headless: true });
  for (const [name, root] of pages) {
    const file = path.join(out, "m", `${name}.json`);
    if (fs.existsSync(file) && !process.env.AGAIN) { console.log(name, "already measured"); continue; }
    if (!fs.existsSync(path.join(root, "index.html"))) { console.log(name, "no index.html"); continue; }
    const server = await serve(path.resolve(root));
    const url = `http://127.0.0.1:${server.address().port}/`;
    const got = { name, root, measured: new Date().toISOString(), windows: {} };
    try {
      for (const [label, win] of Object.entries(WINDOWS)) {
        const context = await browser.newContext({ viewport: { width: win.width, height: win.height }, deviceScaleFactor: win.scale,
          colorScheme: "dark", isMobile: label === "phone", hasTouch: label === "phone", reducedMotion: "reduce" });
        const page = await context.newPage();
        const errors = [];
        page.on("pageerror", (e) => errors.push(String(e).slice(0, 200)));
        page.on("requestfailed", (r) => errors.push("failed " + r.url().slice(0, 120)));
        await page.goto(url, { waitUntil: "networkidle", timeout: 45000 }).catch((e) => errors.push("goto " + String(e).slice(0, 120)));
        await page.evaluate(() => document.fonts && document.fonts.ready);
        await page.waitForTimeout(800);
        const first = path.join(out, "shots", `${name}-${label}-first.png`);
        await page.screenshot({ path: first });
        const loaded = await page.evaluate(inPage);
        loaded.extra = await page.evaluate(inExtra).catch((e) => ({ error: String(e).slice(0, 300) }));
        await page.screenshot({ path: path.join(out, "shots", `${name}-${label}-full.png`), fullPage: true }).catch((e) => errors.push("full " + String(e).slice(0, 120)));
        // The page's words with every fold opened, as the earlier measuring read them.
        await page.evaluate(() => document.querySelectorAll("details").forEach((d) => { d.open = true; }));
        await page.waitForTimeout(300);
        loaded.textOpened = await page.evaluate(() => document.body.innerText);
        const blank = await context.newPage();
        loaded.picture = await blank.evaluate(inPicture, "data:image/png;base64," + fs.readFileSync(first).toString("base64"));
        loaded.errors = errors;
        got.windows[label] = loaded;
        await context.close();
      }
      // Motion, at the desk, with no wish for less of it: what runs 2 s and 5 s after the page arrives.
      const context = await browser.newContext({ viewport: { width: WINDOWS.desk.width, height: WINDOWS.desk.height }, deviceScaleFactor: 1, colorScheme: "dark" });
      const page = await context.newPage();
      await page.addInitScript(() => { window.__cls = 0; try { new PerformanceObserver((list) => { for (const e of list.getEntries()) if (!e.hadRecentInput) window.__cls += e.value; }).observe({ type: "layout-shift", buffered: true }); } catch (e) { /* no layout-shift entries here */ } });
      await page.goto(url, { waitUntil: "load", timeout: 45000 }).catch(() => {});
      await page.waitForTimeout(2000);
      const motion = { at2: await page.evaluate(inMotion) };
      await page.waitForTimeout(3000);
      motion.at5 = await page.evaluate(inMotion);
      const one = await page.screenshot();
      await page.waitForTimeout(1000);
      const two = await page.screenshot();
      motion.still = one.equals(two);
      motion.cls = await page.evaluate(() => window.__cls);
      motion.stickyShare = await page.evaluate(() => {
        scrollTo(0, innerHeight);
        let tall = 0;
        for (const el of document.querySelectorAll("body *")) {
          const s = getComputedStyle(el);
          if ((s.position === "fixed" || s.position === "sticky") && el.checkVisibility && el.checkVisibility()) {
            const r = el.getBoundingClientRect();
            if (r.width > innerWidth * 0.5 && r.top < innerHeight && r.bottom > 0 && (s.position === "fixed" || r.top <= 1)) tall += Math.min(r.bottom, innerHeight) - Math.max(r.top, 0);
          }
        }
        return tall / innerHeight;
      });
      got.motion = motion;
      await context.close();
    } catch (error) { got.error = String(error).slice(0, 400); }
    server.close();
    fs.writeFileSync(file + ".tmp", JSON.stringify(got));
    fs.renameSync(file + ".tmp", file);
    const d = got.windows.desk || {};
    console.log(name, got.error || "ok", "runs", (d.runs || []).length, "height", d.height, "skim", (d.skim || []).length);
  }
  await browser.close();
})();
