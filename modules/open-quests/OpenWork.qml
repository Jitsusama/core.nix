// The record of open work, opened from the launcher: one row typing finds,
// whose Return shuts the launcher and opens the record's page among the
// account's local sites (home.nix lays the page, and says where it is as
// `page`). It is the press that reaches the record: its command says the
// same in a terminal, which has to be typed (Joel, 2026-12-06: "why are
// you telling me to type commands in windows?").
//
// It reads nothing and asks nothing: the page says how much is open, what
// no cell is carrying and how old the record is, so none of that is said
// a second time here. Told no page, it makes no row, so no row leads
// nowhere; home.nix lays it only with its page, so that is a fault in
// what laid it, said once on the shell's log.
import qs
import QtQuick

Provider {
    id: provider

    what: "page"

    readonly property string words: "open-work:page"
    // Where the page is, as the account's sites serve it, or "".
    readonly property string page: String(settings.page ?? "")

    readonly property var opening: page === "" ? null : thing({
        key: provider.words,
        name: Words.name(provider.words),
        verb: Words.verb(provider.words),
        glyph: Words.glyph(provider.words),
        keywords: (Words.of(provider.words).words ?? []).join(" "),
        note: String(Words.of(provider.words).said?.note ?? ""),
        hue: "action",
        // Its one act opens a page, which the launcher would stand over,
        // so it's gone first, as a caught change's is (to-do's Caught.qml).
        later: true,
        run: () => Niri.spawn(["xdg-open", provider.page])
    })

    things: opening ? [opening] : []

    // How many times it has said it was told no page, for its check.
    property int unledSaid: 0
    Component.onCompleted: {
        if (provider.page !== "")
            return;
        provider.unledSaid += 1;
        console.warn("launcher: Open Work was laid with no page to open, so it makes no row");
    }
}
