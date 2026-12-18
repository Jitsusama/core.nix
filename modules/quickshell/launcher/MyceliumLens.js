.pragma library
.import "Mycelium.js" as Mycelium

// What a lens of cells is asked for, read from its place's name and written
// back into one, as the seam says it (modules/agents/contract/README.md's
// The Places and A Lens Filtered and Ordered). The agents daemon keeps and
// orders the cells; the shell only passes on the words he typed after
// `:filter` and `:sort`, as parts of the name of the place it watches, so
// that name is all it holds of what he asked, and it is read here, where
// tests/mycelium.qml holds it in Qt's own engine. Apart from Mycelium.js,
// which says where a step goes and is as long as a file here may be.

// The holders a lens names by two parts, its kind and its name, as
// `lens/standing/moving`; any other is named by one, as `lens/costliest`.
const HOLDERS = ["standing", "machine", "network", "budget"];

// What parts the words typed after `:filter`.
const SPACES = /\s+/u;

// A lens's name read as the seam writes it: its holder, then what it is
// asked to keep and to order by, then its fold, each of the three only
// where asked, as `lens/standing/moving/filter/heron kelp/sort/age!/rest`.
// `base` is the lens with nothing asked of it, `filter` the words it keeps
// by, `order` the figure it is ordered by with its ! where turned round,
// "" for its own order, and `folds` whether it is the fold. Null for a
// name that is no lens's, which the daemon answers with no row.
function of(place) {
    const parts = Mycelium.partsOf(place);
    const holder = HOLDERS.includes(parts[1]) ? 3 : 2;
    if (parts[0] !== "lens" || parts.length < holder || parts.some(one => one === "")) {
        return null;
    }
    const rest = parts.slice(holder);
    const read = { base: parts.slice(0, holder).join("/"), filter: [], order: "", folds: false };
    if (rest[0] === "filter") {
        read.filter = keptBy(Mycelium.unpart(rest[1]));
        if (read.filter.length === 0) {
            return null;
        }
        rest.splice(0, 2);
    }
    if (rest[0] === "sort") {
        read.order = String(rest[1] ?? "");
        if (read.order === "") {
            return null;
        }
        rest.splice(0, 2);
    }
    if (rest[0] === "rest") {
        read.folds = true;
        rest.shift();
    }
    return rest.length === 0 ? read : null;
}

// The words a filter keeps by, of what was typed: each once, in lower
// case, as the daemon reads them.
function keptBy(typed) {
    const words = String(typed ?? "").toLowerCase().split(SPACES).filter(one => one !== "");
    return words.filter((one, at) => words.indexOf(one) === at);
}

// The lens `base` asked to keep by `filter`'s words and to order by
// `order`, either left out where it is empty: the name `of` reads.
function asked(base, filter, order) {
    const words = keptBy((filter ?? []).join(" "));
    return [base].concat(words.length === 0 ? [] : ["filter", Mycelium.part(words.join(" "))],
        String(order ?? "") === "" ? [] : ["sort", Mycelium.part(order)]).join("/");
}

// What a lens asked for `order` is ordered by once :sort is typed with
// `word` and a ! or none (`bang`): the word, turned round by the !; with
// no word, its own order, or by the ! the order it has turned round. Null
// for a ! with no order to turn, which the line says as Vim's E471.
function ordered(order, word, bang) {
    const now = String(order ?? "");
    const typed = String(word ?? "").trim().toLowerCase();
    if (typed !== "") {
        return `${typed}${bang ? "!" : ""}`;
    }
    if (!bang) {
        return "";
    }
    if (now === "") {
        return null;
    }
    return now.endsWith("!") ? now.slice(0, -1) : `${now}!`;
}
