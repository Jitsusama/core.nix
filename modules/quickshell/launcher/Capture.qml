// Capture, a collection, and Print's: a picture or a video of the screen, a
// window, a region, or from the camera, so one key means capturing anything
// and the rest is chosen here, found by typing what it's of. A camera glyph
// says a picture comes of it and the recording glyph a video; the words say
// what of. The whole screen comes first, so Print then Return takes it,
// and Print twice always does. While anything records, stopping it comes
// first instead, so the gesture that started it stops it. Print over the
// launcher showing anything else takes the screen with the launcher in it
// and leaves it as it was (`pressedOver`). Each row shows its own chord
// where it has one, to learn by use and never to need.
//
// Typing a window's title finds it on any workspace, since niri takes a
// window's picture wherever it is. A region is picked by the keys
// (Picker.qml), and - there comes back here. The camera's rows open its
// viewfinder (modules/camera), and are left out where there's no camera.
// Each waits for the launcher to be gone, so it's never in the picture.
// Whether a camera is open, and each camera's parts, are the cameras' own
// (Cameras.qml). After its own rows comes its Recent: what was taken
// lately, screenshots, recordings and the camera's pictures and videos in
// one list, newest first, nine at most, each the file it is wherever it
// shows (Files.qml), a picture shown in the drawer, from the one reader of
// those folders (Taken.qml), read as the launcher opens and never
// otherwise (VKCF3Z and Y2YBTS, 2026-10-29). Typed into, Recent finds
// among everything taken, not only the nine: by its name, then a
// screenshot by the words in it, where screen-text reads them. At the top
// its matches are one row, Return stepping into Recent with the search
// kept, so what was taken keeps its one home, rather than a second list of
// the same kind of thing beside it.
//
// It holds nothing another program lodges: editing the newest screenshot
// and looking through them all are GIMP's and the picture viewer's own, in
// their programs (VKCF3Z, 2026-10-29), and a picture taken holds what each
// program that edits it gives (`fileActs`), as Edit in GIMP.
import Quickshell
import qs
import QtQuick
import "../FileFacts.js" as FileFacts
import "../Fuzzy.js" as Fuzzy
import "Captured.js" as Captured
import "HeldWindows.js" as HeldWindows
import "Recent.js" as Recent
import "Order.js" as Order

Provider {
    id: provider
    searchedThrough: ready

    what: "capture"

    // What it captures are others' things, a window found by its title
    // among them, so the search lists them where they're their own: here
    // they'd be the same window twice (Joel, 2026-10-23).
    collection: Words.collection("capture", { searched: false })

    readonly property string picture: Theme.glyph.capture

    // The desktop's bind that runs what a row runs. A niri action's command
    // ends its options with --, which says nothing here.
    function bind(run) {
        return Shortcuts.actions.find(action => {
            const words = action.run[action.run.length - 1] === "--" ? action.run.slice(0, -1)
                : action.run;
            return words.join(" ") === run;
        });
    }

    // A row's chord, from its bind.
    function chord(run) {
        const found = bind(run);
        return found ? found.chord : [];
    }

    // Its rows that have a key stand for those actions, so a screenshot's
    // chord is found here, once.
    draws: ["niri msg action screenshot-screen", "niri msg action screenshot-window",
        "qs ipc call recording screen", "qs ipc call recording window"]
        .map(run => bind(run)).filter(found => !!found).map(found => found.does)

    // What it says beside the window it was asked of, shortened where a
    // title runs long.
    function titled(window) {
        const title = window.title || window.app_id || "untitled";
        return title.length > 48 ? `${title.slice(0, 47)}\u2026` : title;
    }

    // Comes back here from the picker, as - there goes up a level.
    function back() {
        provider.launcher.into(provider.settings.name);
    }

    function shoot(window) {
        Niri.act({ ScreenshotWindow: { id: window.id, write_to_disk: true, show_pointer: false } });
    }

    // The window the keys were in, and every other, as the windows daemon
    // says them (modules/windows), heard only while Capture's rows are
    // wanted: each event niri sent once made the seven fixed rows again
    // and walked every window, shut too (2026-11-10). Shut, it hears
    // nothing and keeps what it last made.
    readonly property var windowsDaemon: daemon

    Daemon {
        id: daemon

        socket: `${Quickshell.env("XDG_RUNTIME_DIR")}/daemons/windows.sock`
        kind: ["window", "desktop"]
        // Watched while the launcher is open too, as Windows' are, so a
        // step home asks for no window again (Windows.qml).
        live: provider.wanted || provider.launcherOpen
        paced: provider.launcher
        answersWhole: true
        onHeard: (changed, gone) => provider.hear(changed, gone)
    }

    // The window the keys were in, as the desktop record says it: its id,
    // title, app id and program, or null.
    property var focused: null

    // The window This Window and Record This Window both take. Until this
    // watch's first answer, or with the daemon down, the desktop record is
    // the last opening's, and a window picked as the launcher closed moved
    // the keys unheard; so niri's own word holds until then, or a quick
    // Print then Return shot the window left under its old title. Only
    // where the keys are is read of niri, so its other events remake no
    // row here. With the launcher shut nothing is watched and nothing
    // read of niri either, so the keys moving remake no row then.
    readonly property var here: daemon.answeredThisWatch || !daemon.live ? focused
        : Niri.current === null ? null : Niri.windows[Niri.current] ?? null
    // What the acts say of it, "" for none. niri's record and the desktop's
    // are two objects for one window, and here moved from one to the other
    // at each opening, so the acts read its title alone, which notifies
    // only when it says another: each of Joel's openings made them again
    // (2026-11-12). They read here itself as they're run.
    readonly property string hereTitle: here === null ? "" : titled(here)

    // Takes what the daemon said: the window the keys are in, when that
    // reads otherwise, and each window's row whose program or title
    // changed, so a whole answer as the launcher opens makes nothing anew
    // that reads the same. How many it heard of is counted (Provider.qml's
    // tally), for the check that a change is heard only of what it moved.
    function hear(changed, gone) {
        provider.tally.looked += changed.length + gone.length;
        let moved = false;
        for (const key of gone) {
            const id = key.slice("window:".length);
            if (id in provider.keptWindows) {
                delete provider.keptWindows[id];
                moved = true;
            }
        }
        for (const key of changed) {
            const record = daemon.held[key];
            if (key === "desktop") {
                const window = record.window ?? null;
                const was = provider.focused;
                if (window === null ? was !== null : was === null || !HeldWindows.same(window, was)) {
                    provider.focused = window;
                    moved = true;
                }
                continue;
            }
            const from = `${record.app_id}\n${provider.titled(record)}\n${record.entry ?? ""}`;
            const before = provider.keptWindows[record.id];
            if (before && before.from === from)
                continue;
            provider.keptWindows[record.id] = { from: from, row: provider.takingRow(record) };
            moved = true;
        }
        if (moved)
            provider.windows = Object.keys(provider.keptWindows)
                .filter(id => provider.focused === null || Number(id) !== provider.focused.id)
                .map(id => provider.keptWindows[id].row);
    }

    // One of its acts, with a drawer saying what it does, its key, where
    // what it takes lands and the last one there (Captured.js's act), as
    // every act but a bare verb inside a thing has (VKCF3Z, 37e49991; Joel,
    // 2026-11-11 22:00: every row has a drawer). A thing, so it's drawn.
    // `made` is what a terminal types to do the same, and the format of
    // what it takes, which its drawer folds with the folder's path.
    function acting(fields, folder, made) {
        const row = member(Object.assign(fields, {
            thing: true,
            drawer: () => provider.actDrawer(fields, folder, made),
            verbs: () => provider.actVerbs(row, folder)
        }));
        return row;
    }

    // An act's own, then what follows from it, Open the Folder where it
    // lands (the Act kind's acts, VKCF3Z's 37e49991), so its drawer lists
    // both and a step into it holds them. Its own is made here rather than
    // left to the launcher's, which would take a picture with the launcher
    // still in it, since it isn't `later`. The folder is made first, as a
    // camera's is only once it has taken something.
    function actVerbs(row, folder) {
        const key = "verb:capture:folder";
        return [thing({
            key: `${row.key}:own`,
            name: provider.ownAct(row.verb),
            verb: row.verb,
            glyph: row.glyph,
            hue: "action",
            later: row.later,
            changes: row.changes,
            run: () => row.run()
        }), thing({
            key: `${key}:${folder}`,
            name: Words.name(key),
            verb: Words.verb(key),
            glyph: Words.glyph(key),
            hue: "action",
            run: () => Niri.spawn(["sh", "-c", 'mkdir -p "$1" && exec xdg-open "$1"', "folder",
                folder])
        })];
    }

    // An act's own by its verb, as Take, so its drawer and its step say it
    // alike.
    function ownAct(verb) {
        return verb.charAt(0).toUpperCase() + verb.slice(1);
    }

    function actDrawer(fields, folder, made) {
        // Where it lands is its folder by name, and the clipboard beside it
        // where it's copied (Captured.js's landsIn).
        const words = Words.of(fields.key);
        const lands = Captured.landsIn(folder, (words.said ?? {}).also ?? "");
        return Captured.act({ title: fields.name, does: (words.tells ?? {}).does ?? "",
            lands: lands, command: made.command, path: folder, format: made.format,
            acts: [provider.ownAct(fields.verb), Words.name("verb:capture:folder")] },
        provider.launcher?.chordText(fields.chord ?? []) ?? "",
        Captured.newest(Taken.files, folder), {
            now: Date.now(),
            named: id => Words.name(`capture:${id}`),
            eyebrow: Words.name("capture"),
            days: provider.factWords.days
        });
    }

    // Where each act's picture or recording lands (modules/niri's
    // screenshot-path, Recorder.qml, modules/camera).
    readonly property string shots: `${home}/Pictures/Screenshots`
    // What each writes, by the name its format goes by: niri's and the
    // region's pictures are PNG (config.kdl's screenshot-path, Recorder's
    // screenshot), the camera's photos JPEG and every recording MP4
    // (Recorder.qml, modules/camera).
    readonly property string shot: "PNG"
    readonly property string recorded: "MP4"

    readonly property var stop: acting({
        key: "capture:stop",
        verb: "stop",
        name: Words.name("capture:stop"),
        keywords: "end finish video",
        side: Recorder.what,
        // The vocabulary's Stop recording wears recording's mark, so this
        // one, the same act, does too.
        glyph: Theme.glyph.recording,
        hue: "action",
        chord: chord("qs ipc call recording screen"),
        run: () => Recorder.stop()
    }, Recorder.folder, { command: "qs ipc call recording stop", format: provider.recorded })

    function shootScreen() {
        Niri.act({ ScreenshotScreen: { write_to_disk: true, show_pointer: false } });
    }

    // The shortest chord that opens Capture, Print rather than Super+P.
    // Pressed here it takes the whole screen (`pressedOver`), so that row
    // shows it: a row's chord is the key that does it from where Joel
    // stands, and Shift+Print is longer here (VKCF3Z, 2026-11-03).
    readonly property var opening: (Shortcuts.layers.find(layer => layer.name === "desktop")
        ?.binds ?? [])
        .filter(found => found.run.join(" ") === `launcher-say collection ${settings.name}`)
        .map(found => found.chord)
        .reduce((shortest, one) => shortest === null || one.length < shortest.length ? one
            : shortest, null)

    // Each picture's row says it changes nothing, so Return takes it from
    // the find too, as a picture is only added: the key language's :take
    // takes a line back from the void, and changes things, so a row
    // whose verb is take would otherwise be landed on (Catalogue.js's
    // changesState; #4004 broke three captures walks so).
    readonly property var wholeScreen: acting({
        key: "capture:screen",
        verb: "take",
        changes: false,
        name: Words.name("capture:screen"),
        keywords: "screenshot picture",
        glyph: picture,
        hue: "action",
        chord: opening ?? chord("niri msg action screenshot-screen"),
        later: true,
        run: () => provider.shootScreen()
    }, shots, { command: "niri msg action screenshot-screen", format: provider.shot })

    // Print or Super+P, pressed while the launcher shows, never changes
    // what's on the screen first (VKCF3Z, Joel's yes of 2026-11-03). Here
    // in Capture it's pressed twice, so it takes the work underneath, as
    // Return on the whole screen does, the launcher gone first. Over
    // anything else it takes the screen as it is, the launcher in it, and
    // leaves the launcher as it was, the keys on the same row: Joel pressed
    // it to capture what the launcher showed and found it gone. niri's
    // notice says it was taken, kept out of the next picture (config.kdl).
    function pressedOver(inside) {
        if (inside)
            provider.launcher.run(provider.wholeScreen, false, false);
        else
            provider.shootScreen();
        return true;
    }

    // Its rows, in order, each act made by a binding of its own, so what
    // changes one makes only that one again: an opening on another window
    // remakes the two that name it, never those that don't, each with the
    // chord it looked up among every bind. Joel's step into Capture took
    // 123 ms making its seven (2026-11-13 16:10).
    readonly property var fixed: (Recorder.recording ? [stop] : []).concat([wholeScreen],
        thisWindow, [region],
        Recorder.recording ? [] : [recordScreen],
        Recorder.recording ? [] : recordThisWindow,
        Recorder.recording ? [] : [recordRegion],
        !provider.settings.camera ? [] : [cameraPicture, cameraVideo])

    // Takes a picture of the window the keys were in, named by its title.
    readonly property var thisWindow: hereTitle === "" ? [] : [
        acting({
            key: "capture:window",
            verb: "take",
            changes: false,
            name: Words.name("capture:window", "", { title: hereTitle }),
            keywords: "screenshot picture focused",
            glyph: picture,
            hue: "action",
            chord: chord("niri msg action screenshot-window"),
            later: true,
            run: () => provider.shoot(provider.here)
        }, shots, { command: "niri msg action screenshot-window", format: provider.shot })
    ]

    readonly property var region: acting({
        key: "capture:region",
        verb: "pick",
        name: Words.name("capture:region"),
        keywords: "screenshot picture area part selection",
        glyph: picture,
        hue: "action",
        later: true,
        run: () => Recorder.screenshot(provider.back)
    }, shots, { command: "qs ipc call screenshot region", format: provider.shot })

    readonly property var recordScreen: acting({
        key: "capture:record-screen",
        verb: "record",
        name: Words.name("capture:record-screen"),
        keywords: "video recording screencast",
        glyph: Theme.glyph.recording,
        hue: "action",
        chord: chord("qs ipc call recording screen"),
        later: true,
        run: () => Recorder.screen()
    }, Recorder.folder, { command: "qs ipc call recording screen", format: provider.recorded })

    // Records the window the keys were in, named by its title.
    readonly property var recordThisWindow: hereTitle === "" ? [] : [
        acting({
            key: "capture:record-window",
            verb: "record",
            name: Words.name("capture:record-window", "", { title: hereTitle }),
            keywords: "video recording screencast focused",
            glyph: Theme.glyph.recording,
            hue: "action",
            chord: chord("qs ipc call recording window"),
            later: true,
            // The window its title names, as niri describes it, since the
            // recorder reads its size.
            run: () => Recorder.window(Niri.windows[provider.here.id] ?? null)
        }, Recorder.folder, { command: "qs ipc call recording window", format: provider.recorded })
    ]

    readonly property var recordRegion: acting({
        key: "capture:record-region",
        verb: "pick",
        name: Words.name("capture:record-region"),
        keywords: "video recording screencast area part selection",
        glyph: Theme.glyph.recording,
        hue: "action",
        later: true,
        run: () => Recorder.region(provider.back)
    }, Recorder.folder, { command: "qs ipc call recording region", format: provider.recorded })

    // The camera's two, where the machine has one.
    readonly property var cameraPicture: acting({
        key: "capture:camera-picture",
        verb: "open",
        name: Words.name("capture:camera-picture"),
        keywords: "picture selfie webcam photograph",
        glyph: picture,
        hue: "action",
        later: true,
        run: () => Niri.spawn(["camera", "picture"])
    }, `${home}/Pictures/Camera`, { command: "camera picture", format: "JPEG" })

    readonly property var cameraVideo: acting({
        key: "capture:camera-video",
        verb: "open",
        name: Words.name("capture:camera-video"),
        keywords: "record recording webcam film movie",
        glyph: Theme.glyph.recording,
        hue: "action",
        later: true,
        run: () => Niri.spawn(["camera", "video"])
    }, `${home}/Videos/Camera`, { command: "camera video", format: provider.recorded })

    // Every other window, found only by typing its title or program, since
    // listing them all would bury the rest, by id as niri numbers them. A
    // window's row is kept by its id while its program and title read the
    // same. A plain object, so keeping one notifies nothing.
    readonly property var keptWindows: ({})
    property var windows: []

    // The row that takes a picture of another window, from its record.
    function takingRow(window) {
        const id = window.id;
        return member({
            key: `capture:window:${window.app_id}`,
            verb: "take",
            changes: false,
            name: provider.titled(window),
            // Its program by the name Joel knows, never its app id, so
            // one with no entry says none.
            side: window.entry ? window.program : "",
            glyph: provider.picture,
            hue: "action",
            later: true,
            run: () => provider.shoot({ id: id })
        });
    }

    onFixedChanged: changed()

    // Where what's taken goes: niri's screenshots (modules/niri), the
    // recordings (Recorder.qml), and the camera's (modules/camera).
    readonly property string home: Quickshell.env("HOME")
    readonly property var takenIn: [`${home}/Pictures/Screenshots`, `${home}/Videos/Recordings`]
        .concat(settings.camera ? [`${home}/Pictures/Camera`, `${home}/Videos/Camera`] : [])
    // What was taken lately, newest first, nine at most, as the programs
    // daemon serves them ready (modules/programs/src/taken_rows.rs): it
    // watches these folders and tells of each change, so nothing here
    // reads, sorts or words them. Each row's drawer is served whole, its
    // picture's dimensions or recording's length too, while it's the one
    // ahead (`takenWanted`).
    ReadyRows {
        id: ready
        socket: `${Quickshell.env("XDG_RUNTIME_DIR")}/daemons/programs.sock`
        place: "taken"
        settings: ({ folders: provider.takenIn })
        ahead: provider.takenWanted !== "" ? [provider.takenWanted] : []
        make: (row, key) => provider.servedTaken(row, key)
        drawn: provider.launcherOpen
        // The answer to what's typed takes its place where Recent's found
        // rows are shown, inside it in its order and at the top kept
        // steady, the selection staying on its row (Launcher.qml's reshow).
        onSearched: words => {
            const launcher = provider.launcher;
            const depth = launcher?.held.length ?? 0;
            const step = launcher?.held[depth - 1];
            if (launcher?.open && launcher.typed === words
                && (depth === 0 || step?.row.from === provider))
                launcher.reshow(depth, depth > 0);
        }
    }
    readonly property var takenRows: ready.rows()
    readonly property var taken: takenRows.map(row => row.path)

    onTakenChanged: changed()

    // The key of the row whose drawer shows, named just after it first
    // asks, as Agents' drawer is, so the daemon reads what file-preview
    // says of that one file alone.
    property string takenWanted: ""

    // A served row as Recent draws it: its words, side and drawer as
    // served, and what's done with it made by its path, as a found one's
    // is (`takenRow`), since its acts are other providers' too.
    function servedTaken(served, key) {
        const path = served.held?.path ?? key.slice("row:taken:".length);
        const row = provider.takenRow(path, "");
        return Object.assign(row, {
            path,
            name: served.name ?? row.name,
            glyph: Theme.glyph[served.glyph ?? ""] ?? row.glyph,
            side: ready.sideOf(served),
            drawer: () => {
                if (key !== provider.takenWanted)
                    Qt.callLater(() => {
                        provider.takenWanted = key;
                    });
                return ready.drawerOf(served);
            }
        });
    }

    // When each thing taken was, by its path, so its row says it. Qt's
    // engine has no Object.fromEntries.
    readonly property var takenAt: Taken.files.reduce((at, file) => {
        at[file.path] = file.at;
        return at;
    }, {})
    // When is said as a file's row says it (FileFacts.js), in the
    // launcher's words and the locale's days, as everywhere (Y2YBTS,
    // 2026-11-03).
    readonly property var factWords: FileFacts.wordsOf(id => Words.of(id),
        (at, format) => Qt.formatDate(at, format))

    // These folders are read here too (Taken.qml), for when each thing was
    // taken as a row found by its words says it, and for Recent to find by
    // name should the daemon not search.
    Component.onCompleted: {
        for (const folder of provider.takenIn)
            Taken.want(folder);
    }

    Connections {
        target: provider.launcher

        // Shut, no drawer shows, so none is read ahead.
        function onOpenChanged() {
            if (!provider.launcher.open)
                provider.takenWanted = "";
        }
    }
    onLauncherFollowed: {
        if (provider.launcherOpen)
            provider.feltOpening(() => Taken.read());
    }

    // Capture's Recent: a part stepped into, as a program's Recent is
    // (Applications.qml). It always stands, saying none while nothing's
    // taken, since a row that came once the first capture was read would
    // go below the rows already drawn (Steady.kept), after the screenshot's
    // own rows rather than before them. With nothing typed it holds the
    // newest nine, laid out as every Recent is (Recent.js); typed into, it
    // finds among everything taken (`finds`).
    readonly property var stands: Recent.said(taken.map(path => path.slice(path.lastIndexOf("/")
        + 1)), false, Words.of("capture:recent").said)
    readonly property var recent: [Object.assign(entering(member({
            key: "capture:recent",
            name: Words.name("capture:recent"),
            glyph: Words.glyph("capture:recent"),
            hue: "program",
            // How many at its right, where a row's figure stands (VKCF3Z,
            // 2026-11-05: one place for each kind of fact), and their names
            // in its drawer, as every Recent says (VKCF3Z, dafc2199).
            side: stands.side,
            heldNames: stands.held,
            ask: "which?",
            empty: Words.of("capture:recent").empty
        }), () => provider.takenRows), {
            finds: letters => provider.found(letters, true)
        })]

    // Everything taken that what's typed finds, not only the nine Recent
    // shows: each file whose name matches, newest first, then each
    // screenshot whose words hold every word typed, the line that holds
    // them below it, as a source that reads them says (`takenByText`,
    // modules/screen-text). A screenshot found both ways is listed once,
    // by its name, among the names, even when its words were answered
    // first (Captured.js's readFound): shown rows are held still once the
    // names come, so one listed by its words would stay below the rest.
    // What's read comes a moment later, when the source says it found
    // more. Inside Recent (`looking`), below them all come the
    // few pictures that look like what's typed, as a source that sees them
    // says (`takenBySight`, modules/meaning), each saying only that it was
    // found by its meaning; never at the top, where Recent gathered by a
    // guess would stand above what typing found.
    function found(letters, looking) {
        if (Fuzzy.words(letters).length === 0)
            return [];
        const rows = provider.named(letters);
        const listed = new Set(rows.map(row => row.path));
        const readers = (launcher?.sources ?? [])
            .filter(other => other !== provider && typeof other.takenByText === "function");
        for (const reader of readers)
            for (const record of Captured.readFound(reader.takenByText(letters) ?? [], listed,
                path => Taken.finds(path, letters), provider.most * 2 - rows.length))
                rows.push(provider.takenRow(record.path, record.line));
        const seers = !looking ? [] : (launcher?.sources ?? [])
            .filter(other => other !== provider && typeof other.takenBySight === "function");
        for (const seer of seers)
            for (const path of seer.takenBySight(letters, listed) ?? []) {
                listed.add(path);
                rows.push(provider.takenRow(path, Words.field.byMeaning ?? ""));
            }
        return rows;
    }

    // How many files Recent finds by name, and as many again by their
    // words: more than a screen holds are never seen, and each is a row
    // made on every key.
    readonly property int most: 50

    // The things taken whose names what's typed finds, newest first, as
    // the programs daemon finds them among everything taken (taken.rs's
    // search), so a key matches nothing here. While its answer is asked,
    // the rows that still hold every letter typed stand: the last
    // answer's when what's typed goes on from it, else Recent's own, so a
    // key takes rows away and never puts one in a place of its own; the
    // answer, a moment later, takes its place (ReadyRows' searched). A
    // daemon that can't search leaves them found here as they were, by
    // the folders as Taken read them, saying so once. It's searched all
    // the same, as Programs' is, and the rows decide whether that asks
    // it: turned away here by its refusal alone, it was asked again by
    // nothing but a hello, however long ago it refused (a council,
    // 2026-12-09).
    function named(letters) {
        const answer = ready.search(letters, provider.most);
        if (answer !== null)
            return ready.foundRows(answer);
        if (ready.searchless)
            return Taken.named(letters, provider.takenIn, provider.most)
                .map(path => provider.takenRow(path, ""));
        const words = Fuzzy.words(letters);
        const need = Fuzzy.letters(words);
        const last = ready.found.words !== null
            && words.join(" ").startsWith(Fuzzy.words(ready.found.words).join(" "))
            ? ready.foundRows(ready.found) : ready.rows();
        return last.filter(row => (Fuzzy.letters(Fuzzy.words(row.name)) & need) === need);
    }

    // Recent's matches gathered at the top as one row, though Capture's
    // own rows are searched only inside it, since what was taken is
    // Capture's alone: Return steps into Recent with what's typed kept.
    function gathers(letters) {
        return { into: provider.recent[0], rows: provider.found(letters) };
    }

    // One thing taken: Return opens it in its program, the picture viewer
    // or mpv, and a picture is shown in the drawer. After Open come what
    // other providers give it (`fileActs(path)`), as GIMP gives Edit in
    // GIMP, then Copy the Path. One found by its words says below it the
    // line that holds them (`line`). Each says when it was taken at its
    // right, and its folder only where it's not Screenshots; a picture's
    // folder is said once, in its drawer's eyebrow, with what it is
    // (VKCF3Z, 2026-11-08).
    function takenRow(path, line) {
        const key = "verb:path:file:open";
        const act = thing({
            key: `${key}:${path}`,
            name: Words.name(key),
            verb: Words.verb(key),
            glyph: Words.glyph(key),
            hue: "action",
            run: () => Niri.spawn(["xdg-open", path])
        });
        const given = (launcher?.sources ?? [])
            .filter(other => other !== provider && typeof other.fileActs === "function")
            .reduce((acts, other) => acts.concat(other.fileActs(path)), []);
        const row = Files.file(path, thing, [act].concat(given));
        const at = provider.takenAt[path];
        const folder = Files.within(path);
        const shots = Files.shown(`${provider.home}/Pictures/Screenshots`);
        row.side = Recent.takenSide(at === undefined ? ""
            : FileFacts.when(at, Date.now(), provider.factWords), folder, shots);
        // A picture's mark or a video's, as files wear them, rather than a
        // file's (VKCF3Z, 2026-11-08).
        const mark = Captured.mark(path);
        if (mark !== "")
            row.glyph = Theme.glyph[mark];
        row.drawer = () => provider.takenDrawer(path, row.name);
        if (line)
            row.note = line;
        return row;
    }

    // The drawer under one thing taken (Captured.js): where and what it is,
    // the picture, when it was taken and its size, as Taken read them, then
    // its dimensions or length once file-preview has said, which is asked
    // a frame later, never while the drawer's binding reads, since that
    // would change what it reads; asked again once the file has changed,
    // by the change time Taken read.
    function takenDrawer(path, name) {
        const read = Taken.files.find(file => file.path === path) ?? { path };
        const shown = previewing.shown(path, read.at);
        return Captured.drawer({
            path,
            name,
            where: Files.within(path),
            at: read.at,
            size: read.size
        }, shown ?? null, {
            now: Date.now(),
            named: id => Words.name(id === "size" ? "file-chooser:size" : `capture:${id}`),
            said: Words.of("capture:recent").said ?? {},
            days: provider.factWords.days,
            silent: previewing.silent
        });
    }

    // What file-preview said of each thing taken, from the one the
    // programs daemon keeps.
    readonly property var previews: previewing
    Previewer {
        id: previewing

        can: provider.settings.preview === true
    }

    // A row's words, its name's and those beside it, made ready once.
    property var said: ({})

    function matched(row, words) {
        const name = Fuzzy.match(row.prepared, words, false);
        if (name.score >= 0 || !row.keywords)
            return name;
        const key = row.key + row.keywords;
        const prepared = said[key] ?? (said[key] = Fuzzy.prepare(`${row.name} ${row.keywords}`));
        const words_ = Fuzzy.match(prepared, words, false);
        // A keyword's match counts for less than the name's.
        return words_.score < 0 ? words_ : { score: words_.score / 2, grade: words_.grade };
    }

    function search(typed) {
        const words = Fuzzy.words(typed);
        const found = [];
        for (const row of fixed.concat(windows, recent)) {
            const m = matched(row, words);
            if (m.score >= 0)
                found.push({ score: m.score, grade: m.grade, row: row });
        }
        let finest = 3;
        for (const f of found)
            finest = Math.min(finest, f.grade);
        const kept = Order.sorted(found.filter(f => f.grade === finest),
            (a, b) => b.score - a.score);
        return { rows: kept.map(f => f.row), grade: finest };
    }

    // What it captures, then what it took lately (collection-order.md).
    function everything() {
        return fixed.concat(recent);
    }

    // Its rows' keys for a pick (Launcher.qml's knowing), with those of the
    // rows that take a window read from niri, no row made: unwanted, they
    // stand as last made, or not at all, and a pick would forget them.
    function keysKnown() {
        const windows = Niri.current === null ? []
            : [{ key: "capture:window" }, { key: "capture:record-window" }];
        return everything().concat(windows, Object.values(Niri.windows)
            .map(window => ({ key: `capture:window:${window.app_id}` })));
    }

    function counted() {
        return Recorder.recording ? "recording" : "";
    }
}
