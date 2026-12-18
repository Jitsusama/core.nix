// The places of the launcher's own that a look may name by a link, and what
// a look naming one says of it. A look laid on this machine opens such a
// link by the desktop's handler (mycelium-link), which asks the launcher
// for the place from outside. A look a far session raised as its want, or
// says in its presence once that want is gone (LookStands.js's record), is
// read here instead, so its row goes to the place inside the launcher, as
// a door does (Doors.qml's toPlace): its Return runs with the launcher up,
// and a link from outside opens nothing over a launcher in use. Before,
// no row here read one, so the harness refused a look of a place wherever
// it was laid away from his machine (V668RG, 2026-12-18).
//
// Only a page is one, its target a place's link whole and untrimmed in its
// plainest writing, as the harness's looks/target.ts lets one through:
// the handler follows more links than these, one that talks to a cell,
// goes to it or starts work acting for him, and a look only shows.
// Apart from LookWants.js, which is full, and so tests/look-cells.qml
// holds it in Qt's own engine.
.pragma library

// The scheme of a link the desktop hands the launcher.
const LINK = "mycelium:";

// A name such a link carries, as the handler takes one: a letter or a digit
// first, so it is never read as an option, then letters, digits, dots,
// hyphens and underscores, 64 in all at most.
const NAME = "[A-Za-z0-9][A-Za-z0-9._-]{0,63}";

// The places a look may name, each as its link is written, ADDRESS, ID or
// NAME standing for the step that names which cell, hypha or budget: the
// lines of mycelium-link's places.txt, which tests/look-cells.qml holds
// this list equal to, as a check holds that file to the harness's own.
const PLACES = ["mycelium:", "mycelium:health", "mycelium:footprint", "mycelium:footprint/node",
    "mycelium:cell/ADDRESS/page", "mycelium:quest/ID", "mycelium:budget/NAME"];

// What a step that names which one may be: a cell's address in capitals
// and digits, twelve at most, and a hypha's id or a budget's name.
const NAMING = new Map([["ADDRESS", "[A-Z0-9]{1,12}"], ["ID", NAME], ["NAME", NAME]]);

// The whole links each place is opened by, one shape a place.
const LINKS = PLACES.map(place => new RegExp(`^${place.split("/")
    .map(step => NAMING.get(step) ?? step).join("/")}$`, "u"));

// The place `target` names, as what follows its scheme ("" for Agents
// itself), or null where it is no place's link, whole and untrimmed.
function placeOf(target) {
    const link = typeof target === "string" ? target : "";
    return LINKS.some(shape => shape.test(link)) ? link.slice(LINK.length) : null;
}

// The look a want's `given` is where it is a page naming a place: its
// title, the link as given and the place; null for any other.
function pointing(given) {
    const called = String(given?.title ?? "").trim();
    const place = given?.kind === "page" ? placeOf(given.target) : null;
    return called === "" || place === null ? null
        : { title: called, target: given.target, kind: "page", place };
}

// Whether look `one`'s row goes to a place inside the launcher: a want's,
// and one its session's presence says (`said`, LookStands.js's stood),
// whose record there held it to a place's link. Never a file's of the
// looks folder, whatever place it says: it is opened once the launcher is
// gone, by the desktop's handler.
function goesTo(one, said) {
    return (one?.want !== undefined || said === true) && one?.kind === "page"
        && typeof one.place === "string";
}

// Which kind of thing `place` names by a step of its link, "cell", "quest"
// or "budget", or "" for one of Agents' own parts.
function namingOf(place) {
    const kind = String(place).split("/")[0];
    return ["cell", "quest", "budget"].includes(kind) ? kind : "";
}

// The steps to `place` as he reads them, outermost first, each in the
// vocabulary's own word (`names`, by the step it names) but the last of a
// cell's, a hypha's or a budget's, which is the address, id or name its
// link gave.
function stepsOf(place, names) {
    const steps = String(place).split("/");
    const named = { cell: [names.agents, names.cells], quest: [names.quests],
        budget: [names.spend] }[namingOf(place)];
    return named === undefined
        ? [names.agents].concat(steps.filter(step => step !== "").map(step => names[step]))
        : named.concat([steps[1]]);
}

// `place` as a drawer says it, its steps joined as the launcher's crumbs
// are: "Agents \u203a Footprint".
function saidOf(place, names) {
    return stepsOf(place, names).join(" \u203a ");
}

// What the session of a look titled `title` is told, as the machine's own
// line, when his press couldn't show `place`: that he was shown nothing
// and the look stands unseen, why (`how`, as Doors.qml's toPlace says it
// went: "unlisted" for a place the launcher has none of now, "short" for
// a walk that stopped before it), and what the session can do, said only
// where its look can mend it: one whose cell has ended or whose name is
// another lays its look again, and a fault of his machine's is nothing of
// its look's. Worded as of his press, since a session mid-run reads a
// machine's line only as that run ends (LookCopies.js's unopenedTold).
// The address, id or name is said as given, held to a name's letters by
// the link's own shape.
function awayTold(title, place, how, names) {
    const opened = `The launcher couldn't show the place of your look ${JSON.stringify(
        String(title ?? ""))} when the person pressed it: `;
    const stands = "He was shown nothing at that press, and the look stayed on his list "
        + "unseen; a later press of his tries it again.";
    const his = "his machine's to mend and nothing of your look's: put it to the network "
        + "as a need, with what this line says.";
    const named = String(place).split("/")[1];
    const said = saidOf(place, names);
    if (how === "short") {
        return `${opened}it stopped on the way to ${said}. ${stands} That is ${his}`;
    }
    if (namingOf(place) === "cell") {
        return `${opened}no session his machine lists goes by ${named}. ${stands} Where that `
            + "cell has ended, no press shows it: lay the look at something that stands, "
            + "its hypha or a page on the web, or say it in your reply. Where it runs "
            + "still, his machine lists it again by itself, and a later press shows it.";
    }
    if (namingOf(place) === "quest") {
        return `${opened}its ${names.quests} lists no hypha ${named}, and one that has ended `
            + `is listed only once searched for. ${stands} Where the hypha has ended or its `
            + "id is another, no press shows it: lay the look at a hypha that grows or a "
            + "page on the web, or say it in your reply.";
    }
    if (namingOf(place) === "budget") {
        return `${opened}its ${names.spend} lists no budget ${named} just now. ${stands} `
            + `Where ${named} isn't a budget's name as ${names.spend} says it, no press shows `
            + "it: lay the look again with the budget's own name, or say it in your reply.";
    }
    // One of Agents' own parts, by its name there; Agents itself by its top.
    const part = stepsOf(place, names).slice(1).join(" \u203a ") || "its top";
    return `${opened}its ${names.agents} hasn't read ${part} from the agents daemon yet. `
        + `${stands} It reads it by itself, and then a press shows it with nothing done; if `
        + `none does, that is ${his}`;
}
