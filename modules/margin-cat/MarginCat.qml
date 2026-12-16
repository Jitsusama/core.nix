// The margin's cat, drawn in fine pixels and in shades (the theme's
// `pixels`, each letter a shade of the voice) and the one cat the empty
// places show too (modules/quickshell/PixelMark.qml), sitting
// on the top edge of the column Joel is in, in the gap the windows leave
// above them, where MarginCat.js says (VKCF3Z's fun for Joel, 2026-11-12:
// "something that crawls around the screen, unobtrusive and cute"). It
// lives on a layer of its own that takes no keys, takes the pointer only over
// its own cells, to be petted, and moves no window, gone while the screen is shared, and gone where the
// gap can't hold it, as in fullscreen or the overview. Once the keys rest
// a third of a second on another column it goes there, running where it's
// far, a frame each time the screen draws, with the beats MarginCat.js
// gives it; otherwise it draws a
// frame only as the column under it changes, and none at rest, so the
// closed shell draws nothing for it. After three minutes with
// no keys it curls up asleep, one frame, and wakes as they come again; as
// the screen unlocks it stretches, then sits. Between, it's livelier the
// less Joel is engaged (MarginCat.js's level): while he types, one small
// move held a moment, a quiet lick or scratch, or a stroll along its
// window's top and back, one in three over the gap onto the top next
// door, about twice a minute;
// ten seconds with no keys, gentle plays in place every few seconds, at
// random; a minute, as often a move: hops, a dash, a butterfly to chase, a
// wander and back or a trip next door, on the same walk. Each wait is one
// timer, never a poll, a key ends any play at once but a wander, which
// walks on there and back whether he types or stops, and it keeps still in
// Do Not Disturb, on a call, locked, and where no screen draws it; while
// the launcher's card is up, a walk under way holds where it got to, too,
// but for what Joel's hand sets off, a drop, fetch or chase, which runs on
// beside the card (MarginCatScreen.qml). This is
// the scene every screen shares; each screen's cat, where it sits and how
// it moves and is drawn, is MarginCatScreen.qml's.
pragma ComponentBehavior: Bound
import qs
import Quickshell
import Quickshell.Io
import Quickshell.Wayland
import QtQuick
import "MarginCatPlays.js" as Plays

Scope {
    id: root

    // Her ledge lays the margin's letters (MarginCatLedge.qml), which the
    // margin is told here: without her it lays none, and what wants Joel
    // is worn in the launcher's foot instead (MarginSays.qml's ledge).
    Binding {
        target: MarginSays
        property: "ledge"
        value: true
    }
    // And whether she's drawn anywhere now, so they have somewhere to
    // lie: where she isn't, the margin stands what needs him now in its
    // corner (MarginSays.qml's laid).
    Binding {
        target: MarginSays
        property: "laid"
        value: root.placedOn > 0
    }

    // Asleep once nothing's been typed or moved for as long as its settings
    // say, three minutes on the laptop, since it's livelier the less Joel is
    // engaged ("mild movements when i'm active, increeeasing as I'm less
    // engaged", 2026-11-12) and plays about two minutes once he's gone,
    // then sleeps rather than playing for an empty room (VKCF3Z, eb64260b);
    // whatever keeps the screen awake, since a video playing is still no
    // keys.
    readonly property bool asleep: dozing.isIdle
    // Its settings, from its module (modules/margin-cat/home.nix), read once
    // as it starts.
    readonly property var settings: {
        try {
            return JSON.parse(settingsFile.text());
        } catch (_) {
            return {};
        }
    }
    // Stretching for a moment as the lock lets the screens go ("when you
    // unlock, it stretches"): she stands, bows into it, holds it and rises
    // the way she came, a drawing at a time (Plays.UNLOCKS; Joel,
    // 2026-12-14: "the current cat will sometimes go into a cat stretch and
    // it looks very unnatural"), then sits. `stretches` is what of it is
    // still to come, and `stretched` the drawing it's at.
    property bool stretching: false
    property var stretches: []
    property string stretched: "stretching"
    // What the lock last said it was, so only a lock let go stretches it,
    // never the shell starting unlocked.
    property string lockSaid: ""
    // Sitting, its tail curled up beside it, curled up alone asleep, a z
    // above it, or stretching: the theme's own poses, never copies of them.
    // Not For You's empty tray, which means nothing's for him (VKCF3Z
    // [a3b1144a]).
    readonly property var drawing: (stretching ? Theme.pixels[stretched] ?? Theme.pixels.stretching
        : asleep ? Theme.pixels.curled
        : posed !== "" ? Theme.pixels[posed] ?? Theme.pixels.sitting
        : Theme.pixels.sitting) ?? []
    // How lively it may be, from how engaged Joel is: typing, paused ten
    // seconds, idle a minute, or asleep; still in Do Not Disturb, on a
    // call, locked, drawn on no screen, or under the launcher's card.
    readonly property string lively: Plays.level({
        paused: pausing.isIdle,
        idle: idling.isIdle,
        asleep: root.asleep,
        quiet: Quiet.on,
        onCamera: root.onCamera,
        locked: root.lockSaid === "locked",
        unseen: root.placedOn === 0,
        launched: Launched.up
    })
    // How many screens draw it now, each window counting itself in and out.
    property int placedOn: 0
    // Whether a camera is in use, as on a call, from the machine daemon's
    // camera records, which it tells only as a program comes or goes, so
    // watching them wakes nothing in between.
    readonly property bool onCamera: {
        void cameras.revision;
        return Object.values(cameras.held).some(camera => (camera.programs ?? []).length > 0);
    }
    // The pose a scene holds now, by the theme's name, or "" for sitting.
    property string posed: ""
    // The play under way or last played, so none comes twice running.
    property string played: ""
    // The scene under way, by its name, or "" while it rests between two.
    property string under: ""
    // When each play that rests may next be drawn, by its name, on the
    // wall clock, so the yarn and the puppy come rarely (Plays.restsFor);
    // read only as a scene is drawn, so no timer.
    property var restsUntil: ({})
    // What's left of the scene under way, each beat as Plays.scene says,
    // and the scene waiting comes to, or null where none comes.
    property var beats: []
    property var coming: null
    // A wander's cells and way, and a play's kind and how long it thinks,
    // for the screen whose cat takes it.
    property var wandering: null
    property var playing: null
    // Where a stroll asks the cat to go, "wander", "play" or "column", or ""
    // when none is under way; and whether a screen's cat took it, so a
    // stroll nothing could take moves on rather than waiting.
    property string strollTo: ""
    property bool strollTaken: false
    // The play a test asks to come next, by its name, kept until a scene
    // drawn for it is under way; "" for one at random. Whether the scene
    // under way was drawn for it, until its first beat is handed out, and
    // when a cat first turned such a scene down, or null (Plays.handed).
    property string asked: ""
    property bool answers: false
    property var refusedAt: null
    // Whether a test holds every cat's rest on the keys from running out
    // (holdRests), so a case that must have the keys back before they rest
    // waits on what niri does rather than racing the rest.
    property bool restsHeld: false

    IpcHandler {
        target: "cat"

        // Asks that the next play be `play`, as a test watching it asks:
        // the scene waiting is drawn again with it, its rest left running.
        // Only a shell that reports, as a test's does, takes it, says its
        // level or says what it holds of the lock. Elsewhere the cat neither
        // lets another program steer it nor tells one how long he's been
        // away or whether his screen is locked, though niri and his session
        // may still say he's idle. Plays.ipcAsked, Plays.ipcLevel and
        // Plays.ipcLock hold the gate, where a Qt case reaches it.
        function next(play: string): void {
            const ask = Plays.ipcAsked(Options.reports,
                { asked: root.asked, refusedAt: root.refusedAt }, play);
            if (!ask.taken)
                return;
            root.asked = ask.asked;
            root.refusedAt = ask.refusedAt;
            // Drawn with the ask as Plays.ipcAsked leaves it, not `play`, so
            // the gate holds even without the return above; a shell that
            // reports is left asking `play`, so draws what it did before.
            if (root.coming !== null)
                root.coming = Plays.scene(root.lively, Math.random, root.played,
                    root.drawsWith(ask.asked));
        }

        // How lively it may be now, so a test leaving the keys asks for a
        // play only once the shell has heard the key: a scene asked for
        // while still idle can come up before, and the key cut it short.
        function level(): string {
            return Plays.ipcLevel(Options.reports, root.lively);
        }

        // What it holds of the lock and what the lock's file last read, so a
        // test waits on the word the cat read: its level is still for other
        // causes too, and says nothing of a read that found the file empty.
        // It asks and changes nothing: the screen is locked by the lock's own
        // `lock lock`, never from here.
        function lockHeld(): string {
            return Plays.ipcLock(Options.reports, root.lockSaid, root.lockRead);
        }

        // Holds the keys' rest from running out, or lets it run from its
        // start again, as a test asks; only a shell that reports takes it.
        function holdRests(held: bool): void {
            if (Options.reports)
                root.restsHeld = held;
        }
    }

    // What a scene is drawn with besides its level and last play: the play
    // `asked` for, whether it strolls while he types, by its settings, and
    // how long each play that rests rests yet, the puppy's visit for as
    // long as the puppy is beside the cat with the mail, which is while
    // any letter lies.
    function drawsWith(asked: string): var {
        return { asked, strolls: settings.strolls ?? true,
            restsIn: Plays.restsLeft(restsUntil, Date.now(), MarginSays.letters > 0) };
    }

    // Each level a fresh rest, so a key ends whatever scene was under way
    // and the cat sits at once; but a wander, which runs on through his
    // typing, pausing and leaving the keys (Plays.runsOn; Joel, 2026-12-14:
    // "she should feel free to move around even while i am typing"), and
    // rests afresh at the level it ends in.
    onLivelyChanged: {
        if (!Plays.runsOn(under, lively))
            begin();
    }

    function begin(): void {
        under = "";
        beating.stop();
        beats = [];
        posed = "";
        strollTo = "";
        const next = Plays.next(lively, Math.random, played, drawsWith(asked));
        coming = next?.scene ?? null;
        if (next === null) {
            waiting.stop();
        } else {
            // Sooner by its settings' pace, as a test asks to see scenes.
            waiting.interval = Math.max(1, Math.round(next.after / (settings.pace ?? 1)));
            waiting.restart();
        }
    }

    // The next beat of the scene, or a fresh rest once it's done. A walk's
    // beat goes to the screen whose cat takes it, which hands back the next
    // as it sits; one nothing takes moves straight on.
    function beat(): void {
        if (beats.length === 0) {
            begin();
            return;
        }
        const next = beats[0];
        beats = beats.slice(1);
        if (next.walk === true || next.play !== undefined) {
            posed = "";
            strollTaken = false;
            if (next.to === "wander")
                wandering = { cells: next.cells, way: next.way, across: next.across === true };
            if (next.play !== undefined)
                playing = { kind: next.play, pause: next.pause };
            strollTo = next.play !== undefined ? "play" : next.to;
            handed(next, strollTaken);
            if (!strollTaken)
                beat();
            return;
        }
        handed(next, true);
        posed = next.pose;
        beating.interval = next.ms;
        beating.restart();
    }

    // What handing out a beat leaves of the play asked for and the rests
    // of the plays that rest, as Plays.handed says, so a play a cat turned
    // down is neither spent nor rested from. An ask let go once its
    // refusals outlast REFUSED_FOR is said, so a case waiting on it reads
    // that it was dropped, not that the refusals cleared.
    function handed(beat: var, taken: bool): void {
        const left = Plays.handed({ answers, asked, refusedAt }, beat, taken, Date.now());
        if (Options.reports && !taken && asked !== "" && left.asked === "")
            Report.say(`let go cat ${JSON.stringify({ kind: asked })}`);
        answers = left.answers;
        asked = left.asked;
        refusedAt = left.refusedAt;
        if (left.rests !== "")
            restsUntil = Plays.restStarted(restsUntil, left.rests, Date.now(), Math.random());
    }

    Daemon {
        id: cameras

        socket: `${Quickshell.env("XDG_RUNTIME_DIR")}/daemons/machine.sock`
        kind: "camera"
        keptThroughGap: false
        answersWhole: true
    }

    IdleMonitor {
        id: pausing
        timeout: root.settings.pauses ?? 10
        respectInhibitors: false
    }

    IdleMonitor {
        id: idling
        timeout: root.settings.idles ?? 60
        respectInhibitors: false
    }

    Timer {
        id: waiting
        onTriggered: {
            if (root.coming === null)
                return;
            root.answers = root.coming.name === root.asked;
            root.played = root.coming.name;
            root.under = root.coming.name;
            root.beats = root.coming.beats;
            root.coming = null;
            root.beat();
        }
    }

    Timer {
        id: beating
        onTriggered: root.beat()
    }
    // While the screen is shared, as a call shares it through the portal,
    // the cat isn't there to be seen: a layer niri keeps from a capture is a
    // black square in it, so home.nix's layer rule only covers the moment
    // before the shell hears. A screencopy, as grim's screenshot or
    // wf-recorder's recording, is Joel's own picture, and shows it as it
    // shows the margin; each shot is a cast to niri, and leaving for one
    // would leave it out of every one.
    readonly property bool shared: Object.values(Niri.casts)
        .some(cast => cast.is_active && cast.kind === "PipeWire")
    // Counts niri's layout changes, since a window moving says so only
    // through layoutsChanged, not through its windows' revision.
    property int settled: 0

    // The windows daemon says where a tile is only while something wants
    // it, and the cat follows the one Joel's in, so it hears that tile
    // alone, and none while it's away for a share or the overview.
    readonly property var over: shared || Niri.overview ? null : Niri.current
    onOverChanged: Niri.wantTile("cat", over)
    Component.onCompleted: {
        Niri.wantTile("cat", over);
        begin();
    }
    Component.onDestruction: Niri.wantTile("cat", null)

    IdleMonitor {
        id: dozing
        timeout: root.settings.dozes ?? 180
        respectInhibitors: false
    }

    FileView {
        id: settingsFile
        path: Quickshell.shellPath("surfaces/MarginCat.json")
        blockAllReads: true
    }

    // What the lock's file last read, an empty read too, null until it's read.
    property var lockRead: null

    // Takes what the lock's file reads: a word is held, an empty read holds
    // what was held (Plays.lockHeard), and an unlock after a lock stretches.
    function heardLock(word: string): void {
        const heard = Plays.lockHeard(root.lockSaid, word);
        if (heard.stretches) {
            root.stretches = Plays.UNLOCKS;
            root.stretching = true;
            root.stretchesOn();
        }
        root.lockSaid = heard.said;
        root.lockRead = word;
    }

    // The lock's own word, written as it takes and lets go of the screens
    // (Lock.qml), watched rather than asked again, so it adds no wakes.
    FileView {
        id: lockWord
        path: `${Quickshell.env("XDG_RUNTIME_DIR")}/quickshell-locked`
        watchChanges: true
        blockAllReads: true
        printErrors: false
        onLoaded: root.heardLock(lockWord.text().trim())
        onFileChanged: {
            lockWord.reload();
            root.heardLock(lockWord.text().trim());
        }
    }

    // The next drawing of its stretch, held as long as it's given, or its
    // sitting again once none is left.
    function stretchesOn(): void {
        if (root.stretches.length === 0) {
            root.stretching = false;
            return;
        }
        const [pose, ms] = root.stretches[0];
        root.stretches = root.stretches.slice(1);
        root.stretched = pose;
        stretchHeld.interval = ms;
        stretchHeld.restart();
    }

    // About a second in all, long enough to be seen as a stretch and short
    // of his first words after the lock (XY9H5C's pose: "held about half a
    // second", which the stretch itself still is, between its way in and out).
    Timer {
        id: stretchHeld
        onTriggered: root.stretchesOn()
    }

    Connections {
        target: Niri

        function onLayoutsChanged() {
            root.settled++;
        }
    }

    Variants {
        model: Quickshell.screens.filter(screen => screen.name !== "")

        MarginCatScreen {
            scene: root
        }
    }
}
