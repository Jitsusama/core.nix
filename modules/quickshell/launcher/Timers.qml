// Joel's timers, a collection in Desktop beside the clipboard, and the
// typed command that starts one: "timer 10m tea" answers "Start Tea, a 10
// min Timer", its name first as its row reads, and Return starts it, the launcher staying while the answer turns
// into that timer counting down. The timers daemon keeps them and rings
// each as a notice itself (timers/src/main.rs), so a timer rings with the
// launcher closed and through a restart of the shell; HeldTimers.qml holds
// what it says, and Timing.js reads what's typed and words the time left.
//
// A timer's row says its time left as a clock reads it, counting each
// second while the launcher shows it, and how it stands below: what it
// counts and when it ends, paused, or when it rang. Return pauses a
// running one and resumes a paused one, the launcher staying, and sets a
// rung one going again, since that ends nothing; d ends it, as End
// does inside, and u sets it going again with what it had left. Inside
// are Pause or Resume, Start Again, Add a Minute, End and Copy the Time
// Left (Y2YBTS and VKCF3Z, 2026-11-07).
//
// The one stopwatch is listed last, counting up to the tenth while its row
// is shown, with how it stands and its laps below. Return starts or stops
// it. Inside are Start or Stop, Lap while it runs, its laps newest first,
// each copied by Return, Reset, which d carries and Return never runs, and
// Copy the Time.
pragma ComponentBehavior: Bound
import qs
import Quickshell
import QtQuick
import "../Fuzzy.js" as Fuzzy
import "KeysServed.js" as KeysServed
import "Timing.js" as Timing

Provider {
    id: provider

    what: "timer"

    collection: Words.collection("timers")

    examples: ["timer 10m tea"]

    // What a timer's rows say, in the vocabulary's words.
    readonly property var said: Words.of("timer").said ?? {}
    readonly property var units: ({
        hours: said.hours ?? "h",
        minutes: said.minutes ?? "min",
        seconds: said.seconds ?? "s"
    })
    readonly property string start: Words.command("command:timer").start ?? "timer "

    // Every timer's row as it reads now, made afresh each time, since
    // what each says counts on.
    function rows() {
        const watch = HeldTimers.stopwatch;
        return HeldTimers.timers.map(record => provider.made(record))
            .concat(watch === null ? [] : [provider.watchRow(watch)]);
    }

    // A clock's time of day, as the launcher says one: "20:42".
    function clockAt(at) {
        return Timing.timeOfDay(at);
    }

    // A timer's name, its own or the vocabulary's for one with none. Its
    // own starts with a capital, as a row's name does, however it was
    // typed (VKCF3Z, 2026-11-07: "Start Tea").
    function named(record) {
        return record.name !== "" ? capitalised(record.name) : Words.name("timer");
    }

    function capitalised(name) {
        return name.charAt(0).toUpperCase() + name.slice(1);
    }

    // What it says at its right, now, where every row says how it stands,
    // so it's read on every row: the time left, held and said so while
    // paused, or when it rang (Timing.js), as Now says it too.
    function side(record, now) {
        return Timing.side(record, now, said);
    }

    // What it says below, now: what it counts and when it ends, that it's
    // paused, or when it rang.
    function note(record, now) {
        const span = Timing.said(record.span, units);
        switch (record.state) {
        case "running":
            return (said.running ?? "").replace("{span}", span)
                .replace("{clock}", clockAt(record.ends));
        case "paused":
            return (said.paused ?? "").replace("{span}", span);
        default:
            // Its side says it all.
            return "";
        }
    }

    // What Return does to it: pause one running, resume one paused, and
    // set one rung going again.
    function returned(record) {
        if (record.state === "running")
            return { verb: Words.verb("verb:timer:pause"), run: () => provider.ask("pause", record) };
        if (record.state === "paused")
            return { verb: Words.verb("verb:timer:pause", "paused"),
                run: () => provider.ask("resume", record) };
        return { verb: Words.verb("verb:timer:again"), run: () => provider.ask("again", record) };
    }

    // A timer's asks by the act a refusal says wasn't done, where the ask's
    // own word would say another's: Add is a minute given, not an add.
    readonly property var timerDid: ({ add: "addMinute" })

    // Why the daemon didn't do what was asked, given its `answer`, in
    // `words`, or null for an act taken. No answer at all means the daemon
    // is away only while it isn't answering, as a timer ended is answered
    // with none.
    function refusedBy(answer, words) {
        if ((answer ?? null) === null)
            return HeldTimers.answering ? null : said.away ?? "";
        if (answer.error === undefined)
            return null;
        // Only the words' own reasons: a reason such as constructor is no
        // word of theirs (Qt's engine has no Object.hasOwn).
        return Object.keys(words).includes(answer.reason) ? words[answer.reason] : answer.error;
    }

    // Why the daemon didn't start a timer, given what it answered, or null
    // for one started: a start always answers with its record, so none at
    // all is the daemon away.
    function startRefusedBy(record) {
        return (record ?? null) === null ? said.away ?? "" : refusedBy(record, said);
    }

    // Asks the daemon to change it by its own key, saying in the foot why
    // when it won't. The refusal goes by its row's key, which the launcher
    // would take back were it holding the row becoming, and otherwise is
    // said by the timer's name and the act, as nothing holds a timer's row
    // drawn ahead of its daemon (Provider.qml's refused).
    function ask(act, record) {
        const then = answer => {
            const why = provider.refusedBy(answer, said);
            if (why !== null)
                provider.refused(KeysServed.keyServed(record.key), why,
                    { name: provider.named(record), act: provider.timerDid[act] ?? act });
        };
        switch (act) {
        case "pause":
            HeldTimers.pause(record.key, then);
            break;
        case "resume":
            HeldTimers.resume(record.key, then);
            break;
        case "again":
            HeldTimers.again(record.key, then);
            break;
        case "add":
            HeldTimers.add(record.key, 60 * 1000, then);
            break;
        default:
            HeldTimers.end(record.key, then);
        }
    }

    // A timer's row.
    function made(record) {
        const now = Date.now();
        const back = returned(record);
        const row = member({
            thing: true,
            key: KeysServed.keyServed(record.key),
            name: named(record),
            glyph: Words.glyph("timer"),
            // A clock's hue on its mark, as Time's rows wear, muted while
            // it's paused, and an alert's once rung.
            hue: { rung: "alert", paused: "muted" }[record.state] ?? "action",
            side: side(record, now),
            note: note(record, now),
            at: record.set,
            record: record,
            verb: back.verb,
            stays: true,
            run: back.run
        });
        row.verbs = () => provider.acts(record);
        row.operands = () => provider.operands(record);
        return row;
    }

    // One of a timer's acts, by its id, as the vocabulary names it.
    function act(id, state, fields) {
        return thing(Object.assign({
            key: id,
            what: "",
            name: Words.name(id, state),
            verb: Words.verb(id, state),
            glyph: Words.glyph(id, state),
            hue: "action",
            stays: true
        }, Words.ending(id), fields));
    }

    // Inside a timer, in the one order acts take: what Return does first,
    // then what changes it, then what ends it, then Copy.
    function acts(record) {
        const rows = [];
        if (record.state !== "rung")
            rows.push(act("verb:timer:pause", record.state === "paused" ? "paused" : "",
                { run: () => provider.ask(record.state === "paused" ? "resume" : "pause", record) }));
        rows.push(act("verb:timer:again", "", { run: () => provider.ask("again", record) }));
        rows.push(act("verb:timer:add", "", { run: () => provider.ask("add", record) }));
        rows.push(act("verb:timer:end", "", {
            stays: false,
            run: () => provider.ask("end", record)
        }));
        rows.push(copyRow({
            key: "verb:timer:copy",
            name: Words.name("verb:timer:copy"),
            glyph: Words.glyph("verb:timer:copy"),
            figure: false,
            hue: "action",
            copy: provider.side(record, Date.now())
        }));
        return rows;
    }

    // What d and y take of a timer, as plain fields: End, which u takes
    // back by setting it going again with what it had left, and Copy the
    // Time Left.
    function operands(record) {
        const left = Timing.left(record, Date.now());
        const end = Object.assign({ key: "verb:timer:end", verb: Words.verb("verb:timer:end") },
            Words.ending("verb:timer:end"), {
            run: () => provider.ask("end", record),
            undo: record.state === "rung" ? null : () => HeldTimers.start(left, record.name,
                started => {
                    const why = provider.startRefusedBy(started);
                    if (why !== null)
                        provider.refused("command:timer", why,
                            { name: provider.named(record), act: "start" });
                    else if (record.state === "paused")
                        provider.ask("pause", started);
                })
        });
        return [end, copyOperand("verb:timer:copy", provider.side(record, Date.now()))];
    }

    // What the stopwatch's rows say, in the vocabulary's words.
    readonly property var watchSaid: Words.of("stopwatch").said ?? {}
    // The stopwatch's ask by the act its row names, as a refusal says what
    // wasn't done: Run is Start, or Resume once it's paused, as
    // stopwatch.json's stopped state words it, and Stop is Pause.
    function watchDid(act, watch) {
        if (act === "run" && watch?.state === "stopped")
            return "resume";
        return ({ run: "start", stop: "pause" })[act] ?? act;
    }

    // The stopwatch's count now, as it shows it.
    function watchCount(watch) {
        return Timing.tenths(Timing.counted(watch, Date.now()));
    }

    // How it stands, and how many laps it holds once it has one.
    function watchNote(watch) {
        const state = watchSaid[watch.state] ?? "";
        const count = (watch.laps ?? []).length;
        if (count === 0)
            return state;
        return ((count === 1 ? watchSaid.lapsOne : watchSaid.laps) ?? "")
            .replace("{state}", state).replace("{count}", String(count));
    }

    // Asks the daemon to change the stopwatch, saying in the foot why when
    // it won't, by its name and what was asked, as a timer's refusal is: its
    // Stop is the Pause its row says.
    function watchAsk(act, watch) {
        const then = answer => {
            const why = provider.refusedBy(answer, watchSaid);
            if (why !== null)
                provider.refused("stopwatch", why,
                    { name: Words.name("stopwatch"), act: provider.watchDid(act, watch) });
        };
        switch (act) {
        case "run":
            HeldTimers.run(then);
            break;
        case "stop":
            HeldTimers.stop(then);
            break;
        case "lap":
            HeldTimers.lap(then);
            break;
        default:
            HeldTimers.reset(then);
        }
    }

    // Which of Start, Pause and Resume the stopwatch's Return is, by how
    // it stands: one word for halting a count, as the timers' Pause is
    // (VKCF3Z, 2026-11-08).
    function watchState(watch) {
        return watch.state === "unstarted" ? "" : watch.state;
    }

    // The stopwatch's row: its count at its right, how it stands below,
    // and Return starting, pausing or resuming it, the launcher staying.
    function watchRow(watch) {
        const running = watch.state === "running";
        const row = member({
            thing: true,
            key: "stopwatch",
            name: Words.name("stopwatch"),
            glyph: Words.glyph("stopwatch"),
            // Time's hue while it counts, muted while it doesn't, as a
            // paused timer is.
            hue: running ? "action" : "muted",
            side: watchCount(watch),
            // While it runs, the launcher draws its count afresh each tenth
            // of a second, its rows made again only when the daemon says
            // it changed (Launcher.qml's counts).
            counts: running ? now => Timing.tenths(Timing.counted(watch, now)) : undefined,
            sideWidest: running ? Timing.widest(Timing.counted(watch, Date.now())) : undefined,
            note: watchNote(watch),
            record: watch,
            verb: Words.verb("verb:stopwatch:run", watchState(watch)),
            stays: true,
            run: () => provider.watchAsk(running ? "stop" : "run", watch)
        });
        row.verbs = () => provider.watchActs(watch);
        row.operands = () => provider.watchOperands(watch);
        return row;
    }

    // Inside the stopwatch: Start, Pause or Resume, Lap while it runs, its
    // laps newest first, Reset once it has counted, then Copy the Time.
    function watchActs(watch) {
        // Made once for each record the daemon sends, so a laps' list as
        // long as 999 isn't made again each time the rows are.
        if (watchMade.watch === watch)
            return watchMade.rows;
        const rows = watchActsOf(watch);
        watchMade = { watch: watch, rows: rows };
        return rows;
    }

    property var watchMade: ({ watch: null, rows: [] })

    function watchActsOf(watch) {
        const running = watch.state === "running";
        const rows = [act("verb:stopwatch:run", watchState(watch),
            { run: () => provider.watchAsk(running ? "stop" : "run", watch) })];
        if (running)
            rows.push(act("verb:stopwatch:lap", "", { run: () => provider.watchAsk("lap") }));
        for (const lap of Timing.laps(watch))
            rows.push(copyRow({
                key: `lap:${lap.number}`,
                name: Words.name("lap", "numbered", { number: lap.number }),
                // Lap's flag, muted, so the marks' column runs on unbroken
                // below the act that makes them, as a mail's rows do below
                // Write a Mail. A figure wears its mark only when marked
                // (Choice.qml).
                glyph: Words.glyph("lap"),
                hue: "muted",
                marked: true,
                side: Timing.tenths(lap.lap),
                note: (watchSaid.at ?? "").replace("{count}", Timing.tenths(lap.at)),
                copy: Timing.tenths(lap.lap)
            }));
        if (watch.state !== "unstarted")
            rows.push(act("verb:stopwatch:reset", "", {
                stays: false,
                run: () => provider.watchAsk("reset")
            }));
        rows.push(copyRow({
            key: "verb:stopwatch:copy",
            name: Words.name("verb:stopwatch:copy"),
            glyph: Words.glyph("verb:stopwatch:copy"),
            figure: false,
            hue: "action",
            copy: provider.watchCount(watch),
            // The count as it is when Return copies it, since it runs on
            // while the row is shown.
            copies: () => provider.watchCount(HeldTimers.stopwatch ?? watch),
            run: () => {
                Quickshell.clipboardText = provider.watchCount(HeldTimers.stopwatch ?? watch);
            }
        }));
        return rows;
    }

    // What d and y take of the stopwatch: Reset, which nothing takes back,
    // and Copy the Time.
    function watchOperands(watch) {
        const reset = Object.assign({ key: "verb:stopwatch:reset",
            verb: Words.verb("verb:stopwatch:reset") }, Words.ending("verb:stopwatch:reset"), {
            run: () => provider.watchAsk("reset"),
            undo: null
        });
        return [reset, copyOperand("verb:stopwatch:copy", provider.watchCount(watch))];
    }

    function search(typed) {
        const words = Fuzzy.words(typed);
        const found = [];
        for (const row of rows()) {
            const m = Fuzzy.match(row.prepared, words, false);
            if (m.score >= 0)
                found.push({ score: m.score, grade: m.grade, row: row });
        }
        let finest = 3;
        for (const f of found)
            finest = Math.min(finest, f.grade);
        return {
            rows: found.filter(f => f.grade === finest).map(f => f.row),
            grade: finest
        };
    }

    function everything() {
        return rows();
    }

    function counted() {
        return countedAs(HeldTimers.timers.length);
    }

    // What's typed after "timer", read, or null for anything else.
    function typedTimer(typed) {
        const text = String(typed ?? "");
        if (!text.toLowerCase().startsWith(start))
            return null;
        return Timing.read(text.slice(start.length));
    }

    // The timer started from what's typed, by what was typed, so while it
    // stays typed the answer is that timer as it stands rather than
    // another start.
    property var started: ({ typed: "", key: "" })

    function answer(typed) {
        const asking = typedTimer(typed);
        if (asking === null)
            return null;
        const kept = started.typed === typed ? HeldTimers.timer(started.key) : null;
        if (kept !== null)
            return counting(kept);
        if (asking.unfit)
            return { headline: said.unfit ?? "", copy: "", rows: [], missed: true };
        const span = Timing.said(asking.span, units);
        return {
            headline: Words.name("timer", asking.name !== "" ? "starting" : "startingUnnamed",
                { name: capitalised(asking.name), span: span }),
            verb: Words.command("command:timer").verb,
            stays: true,
            copy: "",
            rows: [],
            note: said.from ?? "",
            run: () => HeldTimers.start(asking.span, asking.name, record => {
                const why = provider.startRefusedBy(record);
                if (why !== null) {
                    provider.refused("command:timer", why,
                        { name: provider.named(asking), act: "start" });
                    return;
                }
                provider.started = { typed: typed, key: record.key };
                provider.answered();
            })
        };
    }

    // The answer once its timer is going: the timer as its row says it,
    // counting, Return doing what the row's Return does.
    function counting(record) {
        const row = made(record);
        return {
            headline: `${row.name} \u00b7 ${row.side}`,
            verb: row.verb,
            stays: true,
            copy: "",
            rows: [],
            note: row.note,
            run: row.run,
            live: provider
        };
    }

    // A change the daemon says is shown wherever its rows are.
    Connections {
        target: HeldTimers

        function onHeard() {
            provider.changedTo(provider.rows());
            provider.answered();
        }
    }

    // While the launcher is open over a timer counting, its rows are made
    // again each second, so what they say counts down; never while it's
    // closed, nor while every timer is paused or rung.
    readonly property bool counts: launcher !== null && launcher.open
        && HeldTimers.timers.some(record => record.state === "running")

    // While the stopwatch runs and the launcher is open, its rows are made
    // again as its count grows a figure, at ten minutes, an hour and on, so
    // the room its side keeps grows with it (Timing.widest).
    readonly property bool widens: launcher !== null && launcher.open
        && HeldTimers.stopwatch?.state === "running"

    function untilWider() {
        const count = Timing.counted(HeldTimers.stopwatch, Date.now());
        return Math.max(1, Timing.grows(count) - count);
    }

    Timer {
        repeat: true
        running: provider.widens
        onRunningChanged: {
            if (running)
                interval = provider.untilWider();
        }
        onTriggered: {
            provider.changedTo(provider.rows());
            interval = provider.untilWider();
        }
    }

    Timer {
        interval: 1000
        repeat: true
        running: provider.counts
        onTriggered: {
            provider.changedTo(provider.rows());
            if (provider.launcher?.answer?.live === provider)
                provider.answered();
        }
    }
}
