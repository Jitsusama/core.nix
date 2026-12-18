.pragma library

// Where a step of Agents goes, by the place its row names (`to`), as the
// seam says it (modules/agents/contract/README.md's The Places and What
// the Shell Does). Agents.qml draws what the agents daemon serves and
// chooses nothing, so the one thing the shell does decide, which watch or
// which place of the launcher's a step opens, is said here, where
// tests/mycelium.qml holds it in Qt's own engine.
//
// A place's name holds no colon: its parts join by "/", each written with
// "%", ":" and "/" as "%25", "%3A" and "%2F", so a tree's network is
// `network/tree.kelp%3Ajitsusama%2Ftides`. A thing keeps its colon:
// `cell:TIDE01`, `network:<name>`, `machine:<name>`.

// A name as one part of a place.
function part(name) {
    return String(name ?? "").replace(/%/gu, "%25").replace(/:/gu, "%3A").replace(/\//gu, "%2F");
}

// The Cells of the network the node calls `name`, the part of its page a
// door from outside walks to: the page, the key the daemon keys that
// part's row by there, and the place it steps to. The walked row gives
// way to the served one only where the two keys are the same, so the
// spelling is held here to the seam's own (tests/mycelium-places.qml).
function networkCells(name) {
    const page = `network/${part(name)}`;
    return { page, key: `row:${page}:cells`, to: `lens/${page}` };
}

// The node's own cost, the one part of Footprint a link from outside walks to,
// said as networkCells says a network's Cells: its key is the seam's row's.
function nodeCost() {
    return { page: "footprint", key: "row:footprint:node", to: "footprint/node" };
}

// The name one part of a place was written from. The escape of "%" is read
// last, so a name that held "%3A" itself comes back as it was.
function unpart(written) {
    return String(written ?? "").replace(/%3A/gu, ":").replace(/%2F/gu, "/").replace(/%25/gu, "%");
}

// The parts of a place, as written.
function partsOf(place) {
    const text = String(place ?? "");
    return text === "" ? [] : text.split("/");
}

// What is looked up by a word the daemon serves, held by no name every
// object has: a kind a newer daemon serves, were it "constructor" or
// "toString", is then no place this shell knows, where a plain object
// answered it with a function of its own.
function byWord(held) {
    return Object.assign(Object.create(null), held);
}

// The kinds of thing that have a page of their own, each by the part of
// the top its page sits under.
const PAGES = byWord({ cell: "cells", network: "networks", machine: "machines" });

// How many parts the longest of each has: a lens, as
// `lens/network/<name>/rest`; a fold of Networks, `networks/rest/<shape>`;
// a page's list, `network/<name>/machines`; and a link to a cell's page,
// `cell/<ADDRESS>/page`.
const LENS_LONGEST = 4;
const FOLD_PARTS = 3;
const LIST_PARTS = 3;
const PAGE_LINK_PARTS = 3;

// The places under each of the daemon's lists that stand alone, by the
// list's name: `footprint/disk`, `machines/idle`. Health has none: each of
// its checks steps to the place its trouble is in.
const UNDER = byWord({
    footprint: ["machines", "disk", "node"],
    health: [],
    machines: ["idle", "away", "holding"]
});

// The lists a page steps to, which can run past what a page holds, by the
// kind of thing the page is of: `network/<name>/networks`,
// `machine/<name>/machines`, and for a cell the networks holding it and
// the cells it started, `cell/<ADDRESS>/networks` and
// `cell/<ADDRESS>/started`.
const LISTS = byWord({
    cell: ["networks", "started"],
    machine: ["networks", "machines"],
    network: ["networks", "machines"]
});

// Whether `parts` name a thing's page, or a list of that page's: the
// thing's kind, its name and, for a list, which.
function ofPage(parts) {
    const [kind, name, list] = parts;
    if (!(kind in PAGES) || (name ?? "") === "") {
        return false;
    }
    return parts.length === 2 || (parts.length === LIST_PARTS && LISTS[kind].includes(list));
}

// The places of one name with nothing under them: the top, Cells, and the
// day's carries, which Health's check of them steps to.
const ALONE = ["mycelium", "cells", "carried"];

// Agents' own row at home, which the first step into Agents from there holds.
const OWN_ROW = "collection:agents";

// Whether the agents daemon serves `place`, so a step to it is a watch of
// its rows: the top, the lists, a thing's page, a lens and what a fold
// holds. A name the daemon would read as two places, one with an empty
// part, is none.
function served(place) {
    const parts = partsOf(place);
    if (parts.length === 0 || parts.some(one => one === "")) {
        return false;
    }
    const [first, second] = parts;
    if (first in PAGES) {
        return ofPage(parts);
    }
    if (first === "lens") {
        return parts.length >= 2 && parts.length <= LENS_LONGEST;
    }
    if (first === "networks") {
        return parts.length === 1 || (parts.length === FOLD_PARTS && second === "rest");
    }
    if (first in UNDER) {
        return parts.length === 1 || (parts.length === 2 && UNDER[first].includes(second));
    }
    return parts.length === 1 && ALONE.includes(first);
}

// The places the launcher serves itself, each by what holds it: a
// collection of the launcher's, by its source's name, or one of Agents'
// own rows. The queue is the source named for its jobs, and Spec is
// Agents' own row over cadence's axes, as Agents lists it today. Machine
// is no collection but the place of that name, which the launcher finds by
// its id as it does a collection whole and which no source changes.
const OURS = byWord({
    asked: { collection: "asked" },
    computer: { place: "computer" },
    landed: { own: "landed" },
    queue: { collection: "jobs" },
    receptors: { collection: "receptors" },
    runs: { collection: "runs" },
    spec: { own: "spec" },
    spend: { collection: "spend" },
    start: { own: "start" }
});

// The things of the launcher's a place names by an id of theirs, each by
// the collection that holds them and what the id is called there. A
// landing is held by no collection: it is one of Landed's own rows, by
// its key.
const OURS_BY = byWord({
    budget: { collection: "spend", names: "budget" },
    landing: { names: "landing" },
    quest: { collection: "quests", names: "quest" },
    repository: { collection: "code", names: "repository" }
});

// Where in the launcher a `to` it serves itself leads: `{ collection }`
// for one of its collections, with the `quest`, `repository` or `budget`
// the place names where it names one, `{ landing }` for one of Landed's
// rows by its key, `{ place }` for a place of its own, or `{ own }` for
// one of Agents' own rows; null for a place that isn't the launcher's.
function ours(place) {
    const parts = partsOf(place);
    if (parts.length === 1 && parts[0] in OURS) {
        return Object.assign({}, OURS[parts[0]]);
    }
    const by = parts.length === 2 && parts[1] !== "" ? OURS_BY[parts[0]] : undefined;
    if (by === undefined) {
        return null;
    }
    const named = { [by.names]: unpart(parts[1]) };
    return by.collection === undefined
        ? named : Object.assign({ collection: by.collection }, named);
}

// Each collection of the launcher's that holds a place it serves itself,
// by its source's name and once: what Agents hears change to learn that a
// row it stood in for has come.
function lenders() {
    const names = Object.values(OURS).concat(Object.values(OURS_BY))
        .map(one => one.collection).filter(name => name !== undefined);
    return names.filter((name, at) => names.indexOf(name) === at);
}

// Of the rows whose step holds only what the launcher itself has for them,
// `bare` by place and then key, each saying whether it was made a `line`:
// those served no act that hold what Agents lists under them, and those
// that stand on a row of the launcher's own. Those whose making no longer
// says what they hold are named, `nothing` answering of one, its place and
// its key whether nothing is there now, or null where its place serves it
// no more, which is named with them to be forgotten. Each place with any,
// beside their keys. A cell's row whose Return is the shell's to make of its
// session is kept the same way, its `line` what that Return was made of
// (answerMade), and `nothing` answering what it would be made of now.
function turned(bare, nothing) {
    return Object.keys(bare)
        .map(place => [place, Object.keys(bare[place]).filter(
            key => nothing(bare[place][key], place, key) !== bare[place][key].line)])
        .filter(one => one[1].length > 0);
}

// A row kept in `bare` by its place and key with what it was made as, so
// `turned` reads it. A place's rows have no prototype: a key is the daemon's
// word, and one every object has would otherwise be kept as no row.
function noted(bare, place, key, note) {
    bare[place] = bare[place] ?? Object.create(null);
    bare[place][key] = note;
}

// What `turned` names, each forgotten here before it's given, a place left
// with none going with it: forgotten before any is let go, since a row let
// go can be made again at once and note itself anew, which a forgetting
// after it would take.
function forgot(bare, nothing) {
    const told = turned(bare, nothing);
    for (const [place, keys] of told) {
        for (const key of keys) {
            delete bare[place][key];
        }
        if (Object.keys(bare[place]).length === 0) {
            delete bare[place];
        }
    }
    return told;
}

// What the Return of a cell that leads with its answer is made of (Agents.qml's
// placeAnswer): "unheard" where the shell holds no session of it yet, so it
// goes to the cell by its address; "goes" where it holds one whose ask his
// words here can't answer, or hasn't had come, so it goes to that session;
// and "answers" where they can. Each of the three comes to the shell apart
// from the row, so the row is made again whenever this reads otherwise than
// as it was made (`turned`).
function answerMade(heard, answerable) {
    if (!heard) {
        return "unheard";
    }
    return answerable ? "answers" : "goes";
}

// Whether what `ours` said, `lent`, is one thing of a collection's, by its id,
// rather than the collection whole or a row of Agents' own.
function oneOf(lent) {
    return Object.values(OURS_BY).some(by => lent?.[by.names] !== undefined);
}

// How the catalogue lists what a place holds (the seam's What the Shell
// Does): "whole" for Cells, whose cells are listed, each by its own
// Return, but not what each holds; "list" for a lens, listed only as a
// place; "" for any other, listed as deep as the catalogue goes.
function catalogued(place) {
    const parts = partsOf(place);
    if (parts[0] === "lens") {
        return "list";
    }
    return parts.length === 1 && parts[0] === PAGES.cell ? "whole" : "";
}

// The thing a place is of: a page's own, with the lists it steps to, and
// a lens's holder where that is a network or a machine, with the rest it
// folds. "" for a place of the whole, as `cells`, `networks/rest/group`
// or `lens/standing/moving`.
function thingOf(place) {
    const parts = partsOf(place);
    const at = parts[0] === "lens" ? 1 : 0;
    const kind = parts[at];
    const name = parts[at + 1] ?? "";
    return kind in PAGES && (at === 1 ? kind !== "cell" : ofPage(parts)) && name !== ""
        ? `${kind}:${unpart(name)}` : "";
}

// The place that is the page of `thing`, "" for what has none.
function pageOf(thing) {
    const text = String(thing ?? "");
    const colon = text.indexOf(":");
    const kind = colon < 0 ? "" : text.slice(0, colon);
    const name = text.slice(colon + 1);
    return kind in PAGES && name !== "" ? `${kind}/${part(name)}` : "";
}

// The place of the top's part a thing's page sits under, "" for none.
function partOf(thing) {
    const text = String(thing ?? "");
    return PAGES[text.slice(0, Math.max(0, text.indexOf(":")))] ?? "";
}

// The act of a row that steps to another place, or null: the first
// stepping into rows that names one.
function stepTo(acts) {
    return (acts ?? []).find(one => one?.step === "rows" && typeof one.to === "string"
        && one.to !== "") ?? null;
}

// The acts a cell's drawer names on its line, of those its row serves, in
// the order served: each by its name, Return's by ↵, as a session's
// drawer named its own (B3QV1X, 2026-12-14, of a cell's drawer naming
// none: "↵ Talk  Go To  Pause  Stop  Close"). The first served is
// Return's, unless it is the step to the cell's page or its drawer, and
// then the line marks none rather than one Return doesn't do. A step is
// left off: the page is the step in, and the drawer is where he is. One
// the words don't know says its key back (Words.qml's of), and is left
// off too, so the line names none by its raw key.
//
// `returns` is the key of the served act Return does where the shell does
// another than the first served, "" otherwise: a cell asking what his
// words here can't answer is gone to, so its line leads with Go To by ↵
// as its foot does, and names no Answer, which nothing there would do.
function drawerActs(acts, nameOf, returns) {
    const all = acts ?? [];
    const done = String(returns ?? "");
    const found = done === "" ? -1 : all.findIndex(one => one.key === done);
    return drawerNamed(found > 0
        ? [all[found]].concat(all.slice(1, found), all.slice(found + 1)) : all, nameOf);
}
function drawerNamed(acts, nameOf) {
    const page = stepTo(acts)?.to ?? "";
    const returned = one => one.step === undefined || (one.step === "rows" && one.to !== page);
    return acts
        .map((one, at) => ({ one, first: at === 0, name: String(nameOf(one) ?? "") }))
        .filter(each => (each.first ? returned(each.one) : each.one.step === undefined)
            && each.name !== "" && each.name !== each.one.key)
        .map(each => ({ name: each.name, key: each.first ? "\u21b5" : "" }));
}

// How a row's step to `to` is taken from the place `from`, where the row
// is of `thing`, "" for none:
//
// - "under", its rows open under the row, as a step in does;
// - "door", it is another thing's own page, met in a place that is some
//   thing's or on a row that is of something else, as a carry's step to
//   the cell carried, so it is followed as Ctrl+] is and the page stands
//   where that thing's pages do, under its part of the top;
// - "ours", a place the launcher serves itself;
// - "", a place nothing serves, which the row can't step to.
function taken(from, thing, to) {
    if (ours(to) !== null) {
        return "ours";
    }
    if (!served(to)) {
        return "";
    }
    const own = String(thing ?? "");
    const here = thingOf(from);
    if (own === "") {
        return "under";
    }
    if (pageOf(own) !== to) {
        return partsOf(to).length === 2 && partsOf(to)[0] in PAGES ? "door" : "under";
    }
    return here !== "" && here !== own ? "door" : "under";
}

// What the daemon's answer to `{"ask": "named", "network": name}` says of
// `name` (the seam's A Network by Its Name): the network's place where the
// node says one of that name; "" where it says none; and null where it
// can't be told, as with no daemon to ask, one that has heard no network
// yet or one too slow to answer, which is never taken as there being none.
function named(answer, name) {
    if (!answer || answer.error !== undefined) {
        return null;
    }
    if (answer.network === null) {
        return "";
    }
    return answer.network === name && typeof answer.place === "string" ? answer.place : null;
}

// The places the steps held open, in the order held: what each row held
// says it `watches`, once each. Not `opens`, which names a collection of the
// launcher's a row leads into.
function opened(rows) {
    const places = [];
    for (const row of rows ?? []) {
        const place = String(row?.watches ?? "");
        if (place !== "" && !places.includes(place)) {
            places.push(place);
        }
    }
    return places;
}

// Which of the places held lately is let go once they're too many, "" for
// none: never one watched `now`, the longest since held first. And none
// while a place is watched `ahead`: every other place kept is one he was
// in (`passedBy`), so a rest alone costs him none of them, and the place
// watched ahead is kept one past the most until the rest moves or a step
// takes it.
function letGo(lately, now, ahead) {
    if (ahead !== "") {
        return "";
    }
    return lately.find(place => !now.includes(place)) ?? "";
}

// Whether the place watched ahead until now, `was`, is let go with all it
// holds as the watch moves to `ahead`: one no step holds (`wanted`) and
// none held before (`kept`). Its watch is let go then, so what it holds
// goes stale unseen. Kept, it read as a place held from a step before:
// a later rest began no watch of it, and the step drew rows as old as
// his last pass over its row, the selection on one of them, with today's
// coming a round trip on. A closed orchestration's At Rest was missed so,
// under the row the selection stood on (a gate's desktop test, 2026-12-16).
function passedBy(was, ahead, wanted, kept) {
    return was !== "" && was !== ahead && !kept && !wanted.includes(was);
}

// The place a row's step leads to, which is watched ahead of that step
// while the selection rests on the row (MyceliumPlaces.qml's `ahead`): what
// the row `watches`, and "" for one that steps nowhere. By Return or by l
// and Tab alike: a cell's Return is an act of its own and its page is the
// step l takes, which filled as late as any (B3QV1X, d22b478b).
function rested(row) {
    return String(row?.watches ?? "");
}

// Which place is watched ahead as the selection rests on a row that steps
// to `rests`, "" for none. One whose rows are `held` from before, kept among
// the places held lately, needs none: a step into it draws them at once and
// its own watch brings them up to now. The one watched `ahead` already stays
// so though its rows have come, since the launcher says the rest again as
// the row under it is made again, and a watch let go then would be asked
// anew at the step (B3QV1X, c228b58e).
function aheadOf(rests, ahead, held) {
    return rests === ahead || !held ? rests : "";
}

// A place as the journal names it: its first part, which is a word of the
// daemon's own, `cell`, `network`, `machines`. What follows is a name
// someone else wrote, a network's or a machine's, which the journal is not
// told while reports are off (Presented.js's keyShown).
function kindOf(place) {
    return partsOf(place)[0] ?? "";
}

// What the journal is told as a step first shows `place`, so the steps
// whose rows stood in their first frame can be counted at home: `held`,
// whether any record of it was held as the step was taken, and `ahead`,
// whether it was the place watched ahead then. Not held, its rows come a
// round trip after the step's own frame: asked ahead and not yet answered,
// where the daemon was slower than his Return, or asked only at the step,
// where his Return was sooner than the rest.
function stepSaid(place, held, ahead) {
    const stood = ahead ? "held ahead" : "kept from before";
    const late = ahead ? "asked ahead and had not come" : "asked at the step";
    const how = held ? stood : late;
    return `launcher: a step into ${kindOf(place)} of agents: its rows were ${how}`;
}

// What the shell's report is told as the place watched ahead answers, which
// a test waits on before it steps. Never the journal: it would be a line
// for every row rested on.
function aheadSaid(place) {
    return `launcher: ${kindOf(place)} of agents is held ahead of a step`;
}

// Whether a step holds Agents, from the rows the steps hold: its own row
// from home, a row of `maker`, its provider, as the step of Agents opened
// straight into is, with no key (Launcher.qml's placeStep), or a row that
// leads to a place of its. Only then is a place watched ahead. Read by the
// key alone, Agents opened by its chord watched nothing ahead, and every
// step from its top filled late. At home each letter he types is answered
// between the daemon's servings, and a rest on a cell found there would
// begin a page's watch and end the last one's ahead of the next letter's
// finds, where typing is his commonest path by far (B3QV1X, 029167ce).
function within(rows, maker) {
    const own = row => row?.key === OWN_ROW || (maker !== null && row?.from === maker);
    return (rows ?? []).some(row => own(row) || rested(row) !== "");
}

// What the launcher shows, as the daemon is told it whole (the seam's
// `shown`): the place the last step holds while a step holds Agents
// (`inside`), its top where none names one, and the key of the `drawer`
// out, each left out where there is none.
function shownOf(inside, wanted, drawer) {
    const place = inside ? { place: wanted[wanted.length - 1] ?? "mycelium" } : {};
    return Object.assign({ ask: "shown" }, place, drawer === "" ? {} : { drawer });
}

// The places watched: those the steps hold, in the order held, then the one
// rested on where no step holds it.
function watchedWith(wanted, ahead) {
    return ahead === "" || wanted.includes(ahead) ? wanted : wanted.concat([ahead]);
}

// What a `mycelium:` link asks Agents to open, from what follows its
// scheme: the top for nothing, a part of the top by its name, the node's
// cost under Footprint, a cell's page, or a quest or a budget of the
// launcher's own, as mycelium-link's places.txt lists them. `{ place }` as a
// step would name it, or null for a link that names none of them. A
// cell's address is said in capitals, as the daemon keys it.
function linked(said) {
    const parts = partsOf(String(said ?? "").trim().replace(/^\/+|\/+$/gu, ""));
    if (parts.length === 0) {
        return { place: "mycelium" };
    }
    const [first, second, third] = parts;
    const whole = parts.join("/");
    if (whole === "health" || whole === "footprint" || whole === nodeCost().to) {
        return { place: whole };
    }
    if (first === "cell" && parts.length === PAGE_LINK_PARTS && third === "page"
        && second !== "") {
        return { place: `cell/${second.toUpperCase()}` };
    }
    if ((first === "quest" || first === "budget") && parts.length === 2 && second !== "") {
        return { place: `${first}/${second}` };
    }
    return null;
}
