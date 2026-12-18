// Joel's words in the launcher's talk fields, kept in the shell's state
// folder so a shell started again, as a switch does, gives them back
// (Joel, 2026-11-12 16:00: "had it disappear through a quickshell switch
// losing what i was typing"). launcher/Drafts.js says what each change
// makes of them; this holds them and writes them.
//
// The file is read once, as the shell starts, and written whole: a quarter
// of a second after the last change, so typing writes nothing per key; at
// once when words are sent or the field is put away; and, blocking, as the
// shell stops. Each write but the last is off the shell's thread, and one
// wanted while another is still going follows once that one is saved, so
// the last state is always the last written (Kept.js, which says why the
// one owed is asked for later and never from inside the first's saved:
// asked from there, as it was, the file forgot the new write as it began,
// so nothing said when it ended, the next change was written beside it
// rather than after it, and the older of the two could land last).
import Quickshell
import Quickshell.Io
import QtQuick
import "Kept.js" as Kept
import "launcher/Drafts.js" as Drafts
import "launcher/TalkSentOn.js" as TalkSentOn

Scope {
    id: root

    property var state: Drafts.empty()

    // What the field for `key` opens with: { text, caret }.
    function kept(key) {
        return Drafts.kept(state, key, Date.now());
    }

    // The field for `key` now reads `text`, its caret at `caret`.
    function typed(key, text, caret) {
        state = Drafts.typed(state, key, { text, caret }, Date.now());
        settling.restart();
    }

    // Return sent `text` to `key`: kept until his talk says it was delivered.
    function sent(key, text) {
        state = Drafts.sent(state, key, text, Date.now());
        write();
    }

    // Words Return sent to `key` went nowhere and stay in its field, which reads `text`
    // with its caret at `caret`: kept as typed again, waiting on no talk.
    function gaveBack(key, text, caret) {
        state = Drafts.gaveBack(state, key, { text, caret }, Date.now());
        write();
    }

    // `text` was sent to `key` from a row that is no field of its own, as Disk's talk
    // row is: kept until its talk says it was delivered, what's typed to it untouched.
    function saidBeside(key, text) {
        state = Drafts.saidBeside(state, key, text, Date.now());
        write();
    }

    // A talk's words to `key` were refused by its session's node, which came to live
    // where no words reach it (HeardOf.js): his draft again where nothing else is being
    // typed to it, else kept not delivered under what he typed since.
    function refused(key, text) {
        state = Drafts.refused(state, key, text, Date.now());
        write();
    }

    // The words kept for `key`, each piece whole, what's being typed first.
    function held(key) {
        return Drafts.held(state, key);
    }

    // He let go of every word kept for `key`, by his own key.
    function letGo(key) {
        state = Drafts.letGo(state, key);
        write();
    }

    // The sessions' rows as they stand, `lives` giving the machine the session at an
    // address lives on where this machine only hears of it, else "": each address words
    // are kept for that reads far is named so, written with them, and is never aged out
    // (Drafts.js's livesFar), and keeps the title its row gives, as `titled` says it.
    // Nothing is written where none moved.
    function livesFar(lives, titled) {
        const marked = Drafts.livesFar(state, lives, titled);
        if (marked !== state) {
            state = marked;
            write();
        }
    }

    // The sessions' rows as they stand once heard, `listed` saying whether a row holds
    // the session at an address: the words kept for an address named far that no row
    // holds stand with no row, written so, until one holds it again (Drafts.js's
    // rowsGone). Gives the addresses that came to stand so by this, each to be said
    // once; nothing is written where none moved.
    function rowsGone(listed) {
        const judged = Drafts.rowsGone(state, listed);
        if (judged === state)
            return [];
        const came = Drafts.cameGone(state, judged);
        state = judged;
        write();
        return came;
    }

    // The words that stand with no row, by the address each was kept for (Drafts.js's
    // standing).
    function standing() {
        return Drafts.standing(state);
    }

    // Return on the line (TalkLine.qml) sent `text` to `to`: the line empties for the next thing
    // said, and the words wait on that talk, as the session's own field's do.
    function handed(from, to, text) {
        const now = Date.now();
        state = Drafts.sent(Drafts.typed(state, from, { text: "", caret: 0 }, now), to, text, now);
        write();
    }

    // What each talk has reached (Orchestrators' talks, by address); words
    // delivered go, and nothing is written when none did.
    function settle(talks) {
        const settled = Drafts.settled(state, talks ?? {});
        if (settled !== state) {
            state = settled;
            write();
        }
    }

    // The field put away: anything still waiting on the quarter second is
    // written now.
    function flush() {
        if (settling.running) {
            settling.stop();
            write();
        }
    }

    // Long enough that a word typed at his pace is one write, short enough
    // that a switch a moment after he stops typing still finds it.
    Timer {
        id: settling
        interval: 250
        onTriggered: root.write()
    }

    // Whether a write is going and whether one is owed after it (Kept.js).
    property var keeping: Kept.idle()
    function write() {
        // What the file already holds is never written again: FileView says no saved for
        // it, which left every write after it waiting (Quickshell 0.3.2, tried 2026-11-12).
        const text = JSON.stringify(state);
        const asked = Kept.asked(keeping, text, file.text());
        keeping = asked.state;
        if (asked.write)
            file.setText(text);
    }
    function written() {
        const ended = Kept.ended(keeping);
        keeping = ended.state;
        if (ended.again)
            Qt.callLater(() => root.write());
    }

    // Said once a shell, since every change would say it again.
    property bool failSaid: false

    FileView {
        id: file
        path: Quickshell.statePath("launcher-drafts.json")
        blockLoading: true
        blockWrites: false
        printErrors: false
        onSaved: root.written()
        onSaveFailed: error => {
            if (!root.failSaid) {
                root.failSaid = true;
                console.warn(`launcher: couldn't keep what's typed to talk: ${FileViewError.toString(error)}`);
            }
            root.written();
        }
    }

    // His words kept from a refusal unheard (launcher/Now.qml's refusedKeep) are among
    // the drafts, and go as any draft a week old does: each is said as it goes, since no
    // answer of his let it go, and the file is written again at once, so the next start
    // finds none to say twice.
    Component.onCompleted: {
        const text = file.text();
        const now = Date.now();
        state = Drafts.read(text, now);
        const aged = Drafts.agedOut(text, now).map(key => TalkSentOn.keptAddress(key))
            .filter(address => address !== "");
        for (const address of aged)
            console.info(TalkSentOn.agedSaid(address));
        if (aged.length > 0)
            settling.restart();
    }

    // As the shell stops, what's still waiting, going or owed is written
    // before it goes.
    Component.onDestruction: {
        if (settling.running || Kept.owedAtStop(keeping)) {
            settling.stop();
            file.blockWrites = true;
            file.setText(JSON.stringify(state));
        }
    }
}
