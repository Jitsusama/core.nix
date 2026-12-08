// What a row says of itself where a place tells the launcher its rows
// changed (Provider.qml's changedTo), and a place's keeping of it. Apart
// from Provider.qml so a place whose rows say the same while each is the
// row it was made as keeps their lines, and says only a new row's, as
// Quests does: tests/quests.qml holds it.
.pragma library

// Between a line's parts.
const BETWEEN = "\u241f";

// All a row shows but what it is: its key, name, verb, side, count, note,
// glyph and depth. A side that runs on by itself (`counts`, Launcher.qml)
// is said by the widest it reads until it grows a figure, since the
// launcher draws it afresh, so only its growing changes what the row says.
function rest(row) {
    const side = typeof row.counts === "function" ? row.sideWidest ?? "" : row.side ?? "";
    return [row.key ?? "", row.name ?? "", row.verb ?? "", side, row.count ?? "",
        row.note ?? "", row.glyph ?? "", row.depth ?? 0].join(BETWEEN);
}

// A row's own line: what it is, read as it's asked, then the rest, or
// `said` where a place kept it.
function own(row, said) {
    return `${row.is ?? ""}${BETWEEN}${said ?? rest(row)}`;
}

// Lines kept by their rows' keys, none yet, and how many keys it holds.
function none() {
    return { by: Object.create(null), count: 0 };
}

// The rest of `row`'s line as `keeping` holds it, or null where it holds
// none of the very row: one made again under its key is another row.
function held(keeping, row) {
    const was = keeping.by[row.key];
    return was !== undefined && was.row === row ? was.said : null;
}

// `said` kept as the rest of `row`'s line, and given back.
function keep(keeping, row, said) {
    if (keeping.by[row.key] === undefined) {
        keeping.count += 1;
    }
    keeping.by[row.key] = { row, said };
    return said;
}

// `keeping` with only the lines of `rows`, once it holds `slack` more keys
// than there are rows, since a row that went leaves its line behind, as do
// the rows inside a held one; itself until then.
function pruned(keeping, rows, slack) {
    if (keeping.count <= rows.length + slack) {
        return keeping;
    }
    const only = none();
    for (const row of rows) {
        const said = held(keeping, row);
        if (said !== null) {
            keep(only, row, said);
        }
    }
    return only;
}
