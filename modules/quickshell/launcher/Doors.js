.pragma library
// What the doors into Agents from the launcher's other places read of the
// rows the agents daemon serves (Doors.qml): which of them a host's row
// leads to, and how its own rows stand with the door among them; and
// two rules the launcher keeps for every door, Agents' own too: how much
// of a walk he already stands on (along), and whether an act only goes
// somewhere (goesOnly). Kept apart from Doors.qml so Qt's own engine
// runs its cases (tests/doors.qml), with no daemon and no launcher.

// The shape the node gives a repository's network (networks_place.rs).
const REPOSITORY = "repository";

// The row of the network a repository's cells stand in, among `rows`, the
// rows of Networks and of its fold of repositories at rest as served: the
// one that says the key Code keys the repository by (`held.repository`),
// which only the daemon ties to a network's name. None for no key, and
// none where no row says it, which is a repository no cell works in, so
// no rule here ever makes a network's name of a repository's.
function networkOf(rows, key) {
    const wanted = String(key ?? "");
    if (wanted === "") {
        return null;
    }
    return rows.find(row => row?.held?.shape === REPOSITORY && row.held.repository === wanted
        && String(row.held.name ?? "") !== "") ?? null;
}

// This machine's row among `rows`, Machines' as served, where it holds a
// cell: the one the node says is here, by the name it calls the machine,
// never the hostname. None until the node has said which machine this
// is, and none for a machine holding no cell, since a door with nothing
// behind it isn't drawn.
function hereOf(rows) {
    return rows.find(row => row?.held?.here === true && String(row.held.name ?? "") !== ""
        && Number(row.held.cells ?? 0) > 0) ?? null;
}

// Whether a network's `row` as served says its cells all rest: it says
// when it was last heard from, or nothing, and never a tally of them
// (networks_place.rs's row). Read from the row, not from the place that
// served it: the fold of those at rest also holds a moving network that
// Networks' fifty rows had no room for.
function rests(row) {
    return (row?.side ?? []).every(item => item?.said === undefined);
}

// How many of a walk's `trail`, its steps' steady ids from home, the
// `steps` held already stand on, counted from home: a door pressed inside
// Agents walks on from there, so nothing above where the two part ways
// is made again. None where he stands elsewhere, the walk then from home.
// The last one kept must offer the trail's next as it stands
// (`offers`, of a step and an id), since its rows are those made when it
// was stepped into: where it doesn't, the walk goes on from the step
// above it, which makes it anew.
function along(steps, trail, offers) {
    let kept = 0;
    while (kept < steps.length && kept < trail.length && stoodOn(steps[kept]) === trail[kept]) {
        kept += 1;
    }
    while (kept > 0 && kept < trail.length && !offers(steps[kept - 1], trail[kept])) {
        kept -= 1;
    }
    return kept;
}

// The steady id a held `step` stands on: its own, or its collection's
// where the place was opened straight into, as Agents is by its chord.
// That step's row is the collection itself with no key, and its own key
// is whatever was selected where it opened (the launcher's placeStep),
// so its key says nothing of where it stands.
function stoodOn(step) {
    const place = step?.row?.from?.settings?.name;
    if (place && (step.row.key ?? "") === "") {
        return `collection:${place}`;
    }
    return step?.key ?? "";
}

// Whether an act that keeps the launcher only goes somewhere: a row that
// lands where it leads, or a door gone through, which says so. A row
// lands by saying `lands` itself, as a door's row, a cell found and the
// find's rows that step into a part or a thing's acts do, each a walk
// and nothing more; the launcher's own lands(), which reads whether
// Return lands on a row, is no part of this. It changed no row, so the
// launcher shows nothing again for it, as it does after an act that may
// have.
function goesOnly(row) {
    return row?.lands === true || row?.through === true;
}

// A host's own `rows` with its `door` after them, or as they are where
// there's none. The door comes last so the rows above it keep their
// places when it joins a moment after them.
function withDoor(rows, door) {
    return door === null ? rows : rows.concat([door]);
}

// What a row of AI Spend is among its budgets, read of `row` as served
// under `key`: the name spend-watch keys a budget with
// (`row:<place>:budget:<name>`) for one that stands under the row holding
// the budgets (`row:<place>:budgets`), "" for that row itself, and null
// for any other, an allowance behind a budget among them, which stands
// under its budget, and the whole's row beside them, which is no budget.
function budgetOf(row, key) {
    const parent = String(row?.parent ?? "");
    const said = String(key ?? "");
    if (parent === "") {
        return said.endsWith(":budgets") ? "" : null;
    }
    const lead = `${parent.slice(0, -1)}:`;
    const names = parent.endsWith(":budgets") && said.startsWith(lead);
    return names && said.length > lead.length ? said.slice(lead.length) : null;
}

// A folder without the slashes it ends on, which name no other folder:
// counted off its end, since a pattern for them is tried from every
// slash of a run and the path is one a session's own record says.
function plain(path) {
    const said = String(path ?? "");
    let end = said.length;
    while (end > 0 && said[end - 1] === "/") {
        end -= 1;
    }
    return said.slice(0, end);
}

// The one of `sessions` at work in the tree at `tree`, its folder as git
// names it, as Code holds it of a branch another tree has out: the
// session on this machine whose folder is that tree, letter for letter.
// None where none is there, and none where more than one is, since a
// door that could open either of two says nothing true of which.
function inTree(sessions, tree) {
    const folder = plain(tree);
    if (folder === "") {
        return null;
    }
    const there = sessions
        .filter(one => one?.here !== false && plain(one?.presence?.cwd) === folder);
    return there.length === 1 ? there[0] : null;
}

// A host's `acts` with `act`, the door to the cell its row is of, where
// it's second once the launcher leads a step with what Return does
// (Catalogue.js's leading and closingFirst): after what Return does
// there, never in its place. That's after the first of them where the
// first is Return's, as it is where `verb`, the verb the row itself says,
// is the first's, or where none is given; and first of them where it
// isn't, since the launcher then moves or adds Return's act ahead of it.
// As they are where there's no such act.
function withAct(acts, act, verb) {
    if (act === null) {
        return acts;
    }
    const returns = verb === undefined ? 0 : acts.findIndex(one => one.verb === verb);
    const at = returns === 0 ? 1 : 0;
    return acts.slice(0, at).concat([act], acts.slice(at));
}
