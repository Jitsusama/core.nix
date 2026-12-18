// Drives the launcher's Asks (modules/secret-asks/Asks.qml) over the rows
// the secret-asks daemon itself serves, through Quickshell itself, with
// stand-ins for 1Password's op and logind's loginctl, as the daemon's own
// tests have (modules/secret-asks/tests/daemon.rs), and two asks put up
// before it starts, as an agent puts one up. Asks lists both as they're
// served, says how many wait in the daemon's words, and gives For You each
// as a thing to do that blocks its agent. Return on one is Release It, armed
// by a first Return as it waits and by nothing once it's answered, and r is
// Refuse It, the right arrow's verbs both: walked from outside the
// launcher, as its IPC's do and run walk it, the yes is never sent, told
// as Joel next opens it, and the ask still waits; while the screen is locked
// the yes is refused, said in the daemon's words, and op never runs;
// unlocked, it releases the item to the checker once, and For You lets
// that ask go, Asks saying it changed, so a launcher open on it draws the
// yes as ran. Refuse It on the other refuses it, op still having run
// once, and For You holds none. It exits 0 once every case holds, and
// otherwise 1, saying which didn't.
import Quickshell
import Quickshell.Io
import QtQuick
import "launcher" as Launcher
import "launcher/Catalogue.js" as Catalogue
import "launcher/Reached.js" as Reached

PlaceCase {
    id: root

    readonly property string folder: Quickshell.env("FOLDER")
    readonly property string item: Quickshell.env("ITEM")
    // The two asks, as `secret-asks ask` named them.
    readonly property string yes: Quickshell.env("ASK_YES")
    readonly property string no: Quickshell.env("ASK_NO")

    // How many times Asks said its rows changed, which is what has the
    // launcher search an open collection again (Launcher.qml's refreshed),
    // and how many it had said as the yes went.
    property int changes: 0
    property int changesAtYes: 0
    Connections {
        target: asks

        function onChanged() {
            root.changes += 1;
        }
    }

    Launcher.Asks {
        id: asks
        settings: ({ name: "asks" })
        launcher: root.launcher
    }

    // The daemon, serving the asks folder over its socket, as its unit
    // runs it; what it says of itself goes on the check's log.
    Process {
        running: true
        command: [Quickshell.env("SECRET_ASKS"), "serve",
            "--socket", `${root.runtime}/daemons/secret-asks.sock`,
            "--asks", `${root.runtime}/secret-asks`,
            "--vocabulary", Quickshell.env("WORDS"), "--item", root.item,
            "--op", `${root.folder}/op`, "--git", Quickshell.env("GIT"),
            "--loginctl", `${root.folder}/loginctl`]
        stderr: SplitParser {
            onRead: line => console.warn(`secret-asks serve: ${line}`)
        }
    }

    // The key language's commands by their whole names, each with its flags,
    // as the shell's Options.commands holds them, which the check writes
    // beside this file.
    FileView {
        id: commands
        path: `${Quickshell.shellDir}/commands.json`
        blockLoading: true
    }

    // What the stand-in loginctl says of the session's lock.
    // Written before the yes that reads it is sent.
    FileView {
        id: locked
        path: `${root.folder}/locked`
        blockWrites: true
    }

    // Each time op ran, a line.
    FileView {
        id: opRan
        path: `${root.folder}/op-ran`
        blockLoading: true
        printErrors: false
    }

    // What the daemon answered the agent, once it has.
    FileView {
        id: answered
        path: `${root.runtime}/secret-asks/${root.no}.answer.json`
        blockLoading: true
        printErrors: false
    }

    FileView {
        id: ran
        path: `${root.runtime}/secret-asks/${root.yes}.answer.json`
        blockLoading: true
        printErrors: false
    }

    // A view handed here is read as its file is now: its reload's load is
    // waited for, where a read alone would say what the load before held.
    function lines(view) {
        view.reload();
        view.waitForJob();
        return view.text().split("\n").filter(line => line !== "").length;
    }

    function answerOf(view) {
        view.reload();
        view.waitForJob();
        try {
            return JSON.parse(view.text());
        } catch (_unread) {
            return null;
        }
    }

    function rowOf(id) {
        return asks.everything().find(row => row.key === `ask:${id}`) ?? null;
    }

    // Each wait for the daemon, as the test library waits.
    Until {
        id: waits
    }

    Component.onCompleted: waits.until("both asks served",
        () => rowOf(root.yes) !== null && rowOf(root.no) !== null, listed)

    function listed() {
        const row = rowOf(root.yes);
        same("an ask's row names its item", [row.name, rowOf(root.no).name],
            [root.item, root.item]);
        same("Asks says how many wait as the daemon does", asks.counted(), "2 waiting");
        same("For You holds each waiting ask as a thing to do that blocks its agent",
            asks.forYou.map(one => [one.row.key, one.row.forYou.source, one.thing.kind,
                one.thing.blocks, typeof one.thing.since]).sort(),
            [[`ask:${root.no}`, "asks", "todo", 1, "number"],
                [`ask:${root.yes}`, "asks", "todo", 1, "number"]].sort());
        same("Return releases, and the verbs are Release It and Refuse It",
            [row.verb, row.verbs().map(one => one.name)],
            ["release", ["Release It", "Refuse It"]]);
        same("a waiting ask's first Return arms it, saying a second releases", row.arms,
            "releases");
        same("r refuses, and Release It is Return's alone",
            row.verbs().map(one => one.actKey), ["", "r"]);
        // What a walk from outside reads before every other ground
        // (launcher/Reached.js's hisAlone): the ask's own row does on Return the
        // yes its Release It does, so each says it refuses a walk itself, and is
        // run and withheld rather than offered on his screen; a no says nothing
        // of the kind. The row was left unmarked, and so offered (a council,
        // 2026-12-14).
        same("the ask's row and its Release It refuse a walk themselves, and Refuse It doesn't",
            [(row.returns ?? row).refusesWalks === true].concat(
                row.verbs().map(one => one.refusesWalks === true)),
            [true, true, false]);
        // The rule itself, asked of the served rows as the launcher's walk asks
        // it (Launcher.qml's onlyHis), each under the command its words name:
        // the mark was held here and the rule over made-up rows, so the two
        // met only by spelling one read alike (a council, 2026-12-14).
        const table = JSON.parse(commands.text());
        const his = (one, id) => Reached.hisAlone(one,
            Catalogue.named(Words.of(id).command, "", table), { table, off: false });
        same("by the rule a walk asks, the row and Release It run, and Refuse It is his alone",
            [his(row, "verb:release"), his(row.verbs()[0], "verb:release"),
                his(row.verbs()[1], "verb:refuse")], [false, false, true]);
        same("and it is the mark that leaves the row to run: without it, it is his alone",
            his(Object.assign({}, row, { refusesWalks: false }), "verb:release"), true);
        same("the row For You holds of each ask carries the mark too",
            asks.forYou.map(one => (one.row.returns ?? one.row).refusesWalks === true),
            [true, true]);
        root.launcher.cataloguing = true;
        row.run();
        root.launcher.cataloguing = false;
        same("a yes walked from outside the launcher is told as not done, without a key press",
            root.launcher.toldNots, [`${root.item} release not without your own key press`]);
        same("and is never sent, so it isn't refused by the daemon", root.launcher.refusals, []);
        same("op never ran for it", lines(opRan), 0);
        same("and it still waits", asks.counted(), "2 waiting");
        locked.setText("yes");
        row.run();
        waits.until("a locked yes refused", () => root.launcher.refusals.length > 0, lockedOut);
    }

    function lockedOut() {
        same("a yes while locked is refused in the daemon's words", root.launcher.refusals,
            [`ask:${root.yes} not while the screen is locked`]);
        same("op never ran for it", lines(opRan), 0);
        locked.setText("no");
        root.changesAtYes = root.changes;
        rowOf(root.yes).run();
        waits.until("the yes answered", () => answerOf(ran)?.state === "ran"
            && asks.forYou.length === 1, released);
    }

    function released() {
        same("the yes ran the checker", answerOf(ran).exit, 0);
        same("op ran once", lines(opRan), 1);
        same("an answered ask arms nothing", rowOf(root.yes).arms, "");
        same("Asks says its rows changed as the yes ran, so an open launcher draws it",
            root.changes > root.changesAtYes, true);
        same("For You holds only the ask still waiting",
            asks.forYou.map(one => one.row.key), [`ask:${root.no}`]);
        rowOf(root.no).verbs()[1].run();
        waits.until("the no answered", () => answerOf(answered)?.why === "refused by Joel"
            && asks.forYou.length === 0, refused);
    }

    function refused() {
        same("op didn't run for the no", lines(opRan), 1);
        waits.until("none said waiting", () => asks.counted() === "none waiting", () => {
            console.info("every case held");
            Qt.callLater(() => Qt.exit(0));
        });
    }
}
