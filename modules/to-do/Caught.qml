// What the receptors caught and still keep, found by typing and nowhere
// else: each change a review is asked of Joel on, or a Slack message
// waiting on him links to, as the to-do daemon serves them from the
// receptors' folder, as its `caught` records. One row a change however
// many sources caught it, each worded from its repository, number and
// reason (Caught.js), saying at its side how it was caught and that no
// cell has it until the node can say which cell it fed. Return shuts the
// launcher and opens the change's page. Nothing here asks the daemon
// anything back. Until the daemon serves the kind, it refuses the watch
// and none is found.
//
// For You is given none of them, and so the bar's For You mark counts
// none. They were its rows at first, each at its top level with no way
// to remove it, and Joel: "top level demands my attention"
// (2026-12-06 21:17). Nothing is there by its kind alone; a kind comes
// to For You only by his word.
import qs
import Quickshell
import QtQuick
import "ForYou.js" as ForYou
import "Caught.js" as Caught

Provider {
    id: provider

    what: "caught"

    Daemon {
        id: daemon
        socket: `${Quickshell.env("XDG_RUNTIME_DIR")}/daemons/to-do.sock`
        kind: "caught"
        // Its watch is every record of its kind, so one held that it no
        // longer serves went while the shell wasn't hearing.
        answersWhole: true
    }

    // The changes caught, each once.
    readonly property var changes: {
        void daemon.revision;
        return Caught.changes(Object.values(daemon.held));
    }

    readonly property string words: "for-you:source:caught"

    function drawerOf(change) {
        const say = Object.assign({}, Words.of("on:waiting").said ?? {}, {
            clock: at => Qt.formatDateTime(new Date(at), "ddd d MMM, HH:mm")
        });
        const said = Words.of(words).said ?? {};
        const fact = (id, value) => ({ label: Words.name(id), value: String(value ?? "") });
        return {
            eyebrow: ForYou.filled(say.from, { from: Words.name(words), kind: say.todo }),
            eyebrowNames: true,
            title: Caught.named(change),
            facts: [
                fact("caught:fact:how", Caught.side(change, said)),
                fact("caught:fact:where", Caught.link(change)),
                fact("on:waiting:since", say.clock(change.since))
            ],
            body: String(Words.of(words).tells?.change ?? ""),
            acts: [{ name: Words.name("caught:act:open"), key: "\u21b5" }]
        };
    }

    function rowOf(change) {
        const said = Words.of(words).said ?? {};
        return thing({
            key: `caught:${change.key}`,
            what: String(said.what ?? ""),
            // "reviews" lists each, whichever way it was caught.
            keywords: (Words.of(words).words ?? []).join(" "),
            name: Words.name(words, Caught.asked(change), { change: Caught.named(change) }),
            side: Caught.side(change, said),
            verb: Words.verb(words),
            glyph: Words.glyph(words),
            hue: "action",
            // Its one act opens a page, which the launcher would stand
            // over, so it's gone first, as Passwords' links are.
            later: true,
            thing: true,
            drawer: () => provider.drawerOf(change),
            run: () => Niri.spawn(["xdg-open", Caught.link(change)])
        });
    }

    // Its rows, the longest waiting first, which typing finds: made as the
    // records change, but a row is kept while its change says the same, so
    // a line that changes nothing makes no row and one that changes a
    // change makes that row alone, and the launcher lays out nothing it had.
    readonly property var rowsKept: keeper()
    things: {
        provider.keepingBegun(provider.rowsKept);
        const rows = changes.map(change => provider.keptAlike(provider.rowsKept, change.key,
            [change.repo, change.reasons.join(" "), change.since, change.cell],
            () => provider.rowOf(change)));
        provider.keptOnly(provider.rowsKept);
        return rows;
    }
}
