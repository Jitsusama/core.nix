// The record of open work, opened from the launcher: one row typing finds,
// whose Return shuts the launcher and opens the record's page among the
// account's local sites (home.nix lays the page, and says where it is as
// `page`). It is the press that reaches the record: its command says the
// same in a terminal, which has to be typed (Joel, 2026-12-06: "why are
// you telling me to type commands in windows?").
//
// Its side says the one figure he asked for first, how many items no live
// cell holds, so the count is read without opening anything. The row reads
// no record and starts no program: the pass that lays the page writes the
// count beside the record it keeps (open-work-page.py; home.nix says where
// as `count`), and the row hears that file as it's written, as the margin
// hears a watcher's status. The pass gives a figure only of a record the
// page shows with no word against it; one that stopped coming is said as
// that and not counted, since a figure that old reads as true. Each pass
// dates what it writes, a quarter of an hour apart, so once none has for
// forty minutes the side says only that the count stopped coming:
// whatever stopped the passes, the last figure isn't vouched for. Those
// forty minutes are of the machine running, as the piece counts them: a
// sleep stops the passes too, and the timer runs the one slept through
// as the machine wakes. A file that isn't there, or doesn't read as
// this, says nothing.
//
// Told no page, it makes no row, so no row is declared that leads
// nowhere; home.nix lays it only with its page, so that is a fault in
// what laid it, said once on the shell's log.
import qs
import QtQuick
import "../pieces"

Provider {
    id: provider

    what: "page"

    readonly property string words: "open-work:page"
    // Where the page is, as the account's sites serve it, or "".
    readonly property string page: String(settings.page ?? "")

    function said(key) {
        return String(Words.of(provider.words).said?.[key] ?? "");
    }

    // What a pass wrote, as the row takes it: when the pass ran and either
    // that the record stopped coming or how many items it counts, a whole
    // number the row can say exactly. Anything else is nothing said.
    function written(text) {
        let told = null;
        try {
            told = JSON.parse(text);
        } catch (error) {
            return null;
        }
        if (typeof told !== "object" || told === null || !Number.isFinite(told.heartbeat))
            return null;
        if (told.stopped === true)
            return { heartbeat: told.heartbeat, stopped: true, items: null };
        if (told.stopped === false && Number.isSafeInteger(told.items) && told.items >= 0)
            return { heartbeat: told.heartbeat, stopped: false, items: told.items };
        return null;
    }

    // The count's file, heard whether the launcher is open or shut, so a
    // row read with it shut (`launcher find`) says what one opened would;
    // it is written four times an hour.
    StatusFile {
        id: count

        path: String(provider.settings.count ?? "")
        silence: 40 * 60
        parse: text => provider.written(text)
    }

    readonly property string side: {
        if (provider.page === "" || count.said === null)
            return "";
        if (count.silent)
            return provider.said("silent");
        if (count.said.stopped)
            return provider.said("stopped");
        return provider.said("count").replace("{count}", count.said.items);
    }

    readonly property var opening: page === "" ? null : thing({
        key: provider.words,
        name: Words.name(provider.words),
        verb: Words.verb(provider.words),
        glyph: Words.glyph(provider.words),
        keywords: (Words.of(provider.words).words ?? []).join(" "),
        note: provider.said("note"),
        side: provider.side,
        hue: "action",
        // Its one act opens a page, which the launcher would stand over,
        // so it's gone first, as a caught change's is (to-do's Caught.qml).
        later: true,
        run: () => Niri.spawn(["xdg-open", provider.page])
    })

    things: opening ? [opening] : []
    // A count that moves under an open list is drawn there, as a tab's
    // title is (chrome's Tabs.qml).
    onThingsChanged: changedTo(things)

    // The count's file as it's heard, for its check.
    readonly property alias countFile: count
    // How many times it has said it was told no page, for its check.
    property int unledSaid: 0
    Component.onCompleted: {
        if (provider.page !== "")
            return;
        provider.unledSaid += 1;
        console.warn("launcher: Open Work was laid with no page to open, so it makes no row");
    }
}
