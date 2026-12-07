// What Super+S's talk line sends and says, run in Qt's own JavaScript engine,
// the one the shell runs it in: the window a line goes with, the words sent
// with it attached, the quiet line naming who hears it, and the talk sent,
// answered, taken back, all in the line. The
// `the-talk-line-says-what-became-of-its-words` check copies
// modules/quickshell/TalkLine.js, SessionTalks.js, the Told.js they import and
// tests/lib/Expect.js beside this file and runs
// `qml -platform offscreen talk-line.qml`. Long because a line's thread, where it goes and
// how its room is shared are made from the same lines, events and words as the line's own
// cases, built once at the top here and read by both.
import QtQuick
import "Expect.js" as Expect
import "TalkLine.js" as Said
import "SessionTalks.js" as Session
import "TalkThread.js" as Thread

QtObject {
    Component.onCompleted: {
        try {
            // A window as Niri.qml holds it from the windows daemon, its title without the
            // program's name or pi's lead (`named`) and the program's own (ZINAWZ, core
            // #4242); the daemon's entries.rs holds how the lead is dropped.
            const kitty = { app_id: "kitty", title: "π - Tune the launcher",
                named: "Tune the launcher", untitled: false, program: "kitty" };
            const session = { to: "TESTQA", name: "Tune the launcher" };
            const rows = Said.attached({ window: kitty, session });
            Expect.same("a pi window attaches its window and its session, each with its mark "
                    + "and its note, the session noted as pi's (VKCF3Z, 2026-11-13 [00c78048])",
                rows.map(row => [row.kind, row.mark, row.text, row.note]),
                [["window", "windows", "Tune the launcher", "kitty"],
                    ["session", "agent", "Tune the launcher", "pi"]]);
            Expect.same("a pi window its session isn't known for yet shows the title the "
                    + "windows daemon names it by", Said.shownRows(Said.attached({ window: kitty }))
                    .map(row => row.text), ["Tune the launcher"]);
            const slack = { app_id: "slack", title: "Slack", named: "Slack", untitled: true,
                program: "Slack" };
            Expect.same("a window with no title of its own is said by its program alone, sent "
                    + "as before", Said.attached({ window: slack }).map(row =>
                    [row.text, row.note, row.sent]), [["Slack", "", "Slack · Slack"]]);
            const heard = { app_id: "foot", title: "htop - Foot", named: "htop - Foot",
                untitled: false, program: "" };
            Expect.same("a window niri's stream stands in for, no program said, goes by its "
                    + "app id", Said.attached({ window: heard }).map(row => [row.text, row.note]),
                [["htop - Foot", "foot"]]);
            Expect.same("a window with no title attaches only what else it has",
                Said.attached({ window: { app_id: "foot", title: "", named: "Foot",
                    untitled: true, program: "Foot" } }), []);
            Expect.same("none focused attaches nothing",
                Said.attached({ window: null }), []);
            // A document window's title can repeat, so the file it shows goes with it, as the
            // windows daemon reads it from its command line (Joel, 2026-11-14 17:03: "we need
            // the void to be more aware of what is on a window that i'm focused on").
            const reader = { id: 154, app_id: "reader", title: "Reader", named: "Reader",
                untitled: true, program: "Reader",
                file: "/home/joel/notes/QEST-1/research/light.md" };
            const read = Said.attached({ window: reader });
            Expect.same("a document window sends the file it shows after its window row",
                Said.said("do what's right", read), "do what's right\n\nAttached:\n"
                    + "- window: Reader \u00b7 Reader\n"
                    + "- file: /home/joel/notes/QEST-1/research/light.md");
            Expect.same("its file is shown by its name, noted by its folder from home, in the "
                    + "window's place", Said.shownRows(read).map(row =>
                    [row.kind, row.mark, row.text, row.note]),
                [["file", "document", "light.md", "~/notes/QEST-1/research"]]);
            Expect.same("a window showing no file sends none",
                Said.attached({ window: slack }).map(row => row.kind), ["window"]);
            Expect.same("his words go first, what's attached under the heading the void reads",
                Said.said("  is this the right fix? ", rows),
                "is this the right fix?\n\nAttached:\n- window: kitty · π - Tune the launcher\n"
                    + "- pi session: Tune the launcher · TESTQA");
            Expect.same("nothing attached sends his words alone",
                Said.said("hello", []), "hello");
            Expect.same("a pi window shows its session alone, its title saying the same",
                Said.shownRows(rows).map(row => row.kind), ["session"]);

            // Chrome's tab in front of the window it's said over (brief, slice C), as the
            // programs daemon serves it by niri's window id (FEH1HE, core #4190).
            const chrome = { id: 7, app_id: "google-chrome",
                title: "Pull requests - Google Chrome", named: "Pull requests", untitled: false,
                program: "Google Chrome" };
            Expect.same("the front tab is asked for by its browser and window",
                Said.tabKey("google-chrome", 7), "front:google-chrome:7");
            const tab = Said.tabFrom({ records: [{ key: "front:google-chrome:7", kind: "front",
                app: "google-chrome", window: 7, title: "Pull requests",
                address: "https://github.com/pulls" }] }, "google-chrome", 7);
            Expect.same("the tab its answer names is the window's tab", tab,
                { window: 7, title: "Pull requests", address: "https://github.com/pulls" });
            Expect.same("an answer naming none, as on a tie, gives none",
                Said.tabFrom({ records: [] }, "google-chrome", 7), null);
            Expect.same("an answer for another window gives none",
                Said.tabFrom({ records: [{ key: "front:google-chrome:8", title: "Inbox",
                    address: "https://mail.example" }] }, "google-chrome", 7), null);
            Expect.same("no answer, the daemon not there, gives none",
                Said.tabFrom(null, "google-chrome", 7), null);
            const browsed = Said.attached({ window: chrome, tab });
            Expect.same("a browser's window is titled without its program, and its tab shown "
                    + "in its place", [browsed[0].text, Said.shownRows(browsed).map(row =>
                    [row.mark, row.text, row.note])],
                ["Pull requests", [["web", "Pull requests", "github.com/pulls"]]]);
            Expect.same("the tab goes to the void by its title and address, the window as before",
                Said.said("merge which?", browsed), "merge which?\n\nAttached:\n"
                    + "- window: Google Chrome · Pull requests - Google Chrome\n"
                    + "- tab: Pull requests · https://github.com/pulls");

            // Ctrl+R * and + attach the selection and the clipboard, as Vim's registers.
            const registerWords = { selection: "selection", clipboard: "clipboard",
                lines: "{count} lines" };
            const selected = Said.registered([], "*", "  the beacon's key\n", registerWords);
            Expect.same("* attaches the selection, its words on the line and its kind noted",
                selected.map(row => [row.kind, row.mark, row.text, row.note]),
                [["selection", "lines", "the beacon's key", "selection"]]);
            const both = Said.registered(selected, "+", "\nfn main() {\n    run();\n}",
                registerWords);
            Expect.same("+ attaches the clipboard after it, its first line with words and how "
                + "many lines", both.map(row => [row.kind, row.text, row.note]),
                [["selection", "the beacon's key", "selection"],
                    ["clipboard", "fn main() {", "clipboard · 3 lines"]]);
            Expect.same("the same register again takes its row's place",
                Said.registered(both, "*", "another", registerWords).map(row => row.text),
                ["another", "fn main() {"]);
            Expect.same("an empty register lets go of what it held",
                Said.registered(both, "*", "  \n", registerWords).map(row => row.kind),
                ["clipboard"]);
            Expect.same("any other register attaches nothing",
                Said.registered(both, "a", "text", registerWords), both);
            Expect.same("a register's text goes whole, a line of many under its row, indented",
                Said.said("what's wrong here?", Said.attached({ window: null, registers: both })),
                "what's wrong here?\n\nAttached:\n- selection: the beacon's key\n"
                    + "- clipboard:\n  fn main() {\n      run();\n  }");
            const huge = Said.registered([], "+", "x".repeat(5000), registerWords)[0].sent;
            Expect.same("a huge copy is cut, saying where", [huge.length,
                huge.endsWith("[cut at 4000 characters]")], [4025, true]);

            const words = { sent: "sent", taking: "taking it back", taken: "taken back" };
            const since = Date.parse("2026-11-13T09:40:00.000Z");
            const sent = Said.said("file the beacon", rows);
            const talk = Said.begun("VOID", "file the beacon", sent, since);
            Expect.same("Return says it went, under his words", Said.standing(talk, words),
                "sent");
            const delivered = [{ words: sent, at: "2026-11-13T09:40:01.000Z", stage: "delivered",
                reply: "" }];
            Expect.same("a talk not yet replied to changes nothing",
                Said.followed(talk, delivered), null);
            const replied = [Object.assign({}, delivered[0], { stage: "replied",
                reply: "→ Delta · undo 04:58\nFiled as a to-do." })];
            const answered = Said.followed(talk, replied);
            Expect.same("the answer takes sent's place, where it went first, its undo an act",
                [answered.said, Said.standing(answered, words), answered.undo],
                ["answered", "→ Delta\nFiled as a to-do.", "04:58"]);
            Expect.same("the same reply again changes nothing", Said.followed(answered, replied),
                null);
            Expect.same("another talk's reply is never this one's",
                Said.followed(talk, [Object.assign({}, replied[0], { words: "other" })]), null);

            const asked = Said.taking(answered, since + 60000);
            Expect.same(":take tells the void to undo it by its time, and offers it no more",
                [asked.asked, asked.talk.undo, Said.standing(asked.talk, words)],
                ["undo 04:58", "", "taking it back"]);
            Expect.same("nothing to undo takes nothing back",
                Said.taking(Said.followed(talk, [Object.assign({}, replied[0],
                    { reply: "kept" })]), since), null);
            const undone = replied.concat([{ words: "undo 04:58", at: "2026-11-13T09:41:00.000Z",
                stage: "replied", reply: "undone" }]);
            const taken = Said.followed(asked.talk, undone);
            Expect.same("the void's undone reads taken back, in the line",
                [taken.said, Said.standing(taken, words)], ["taken", "taken back"]);
            Expect.same("taken back, it stays so", Said.followed(taken, undone), null);
            const refused = replied.concat([{ words: "undo 04:58",
                at: "2026-11-13T09:41:00.000Z", stage: "replied", reply: "Too late to undo." }]);
            Expect.same("any other answer is what it says, never silent",
                Said.standing(Said.followed(asked.talk, refused), words), "Too late to undo.");
            Expect.same("before any talk it says nothing", Said.standing(null, words), "");

            // Every answer to a line shows under it, the newest in place of one it
            // supersedes, and while someone has it the line says it waits on them
            // (WCJQSG [cf8639ab], Joel at 07:46 on 2026-11-13). The void writes each
            // event as it happens (8GYNJ6 [a9490eb0]).
            const told = { sent: "sent", taken: "taken back", waiting: "waiting on {who}",
                void: "the void", letGo: "{who} let it go" };
            const asking = Said.begun("VOID", "how is it going?", "how is it going?",
                new Date(2026, 10, 13, 7, 42, 10).getTime());
            Expect.same("sent, it waits on the void", Said.exchange(asking, [], told),
                { line: "how is it going?", answers: [], waiting: "waiting on the void",
                    stands: "", by: "", side: "07:42" });
            const routed = Said.followed(asking, [{ words: "how is it going?",
                at: new Date(2026, 10, 13, 7, 42, 20).toISOString(), stage: "replied",
                reply: "Your orchestrator has it \u00b7 undo 07:42" }]);
            Expect.same("its key in the void's day file is the day and the undo's time",
                Said.keyOf(routed), "2026-11-13 07:42");
            Expect.same("an undo's hour said in one figure keys in two",
                Said.keyOf(Object.assign({}, routed, { kept: "9:05" })), "2026-11-13 09:05");
            Expect.same("before the void writes, its answer says who has it, in words",
                Said.exchange(routed, [], told).waiting, "waiting on your orchestrator");
            const written = Said.eventsOf([
                { line: "2026-11-13 07:42", msg: "m1", who: "your orchestrator",
                    event: "routed", at: "07:42" },
                '{"line":"2026-11-13 07:4',
                '{"line":"2026-11-13 07:43","msg":"m2","who":"your orchestrator",'
                    + '"event":"routed","at":"07:43"}']);
            Expect.same("the node's lines are read whole or from their text, and a line half "
                + "written is left out", written.map(event => event.msg), ["m1", "m2"]);
            Expect.same("no lines served, no events", Said.eventsOf(undefined), []);
            Expect.same("routed, it waits on who has it", Said.exchange(routed, written, told)
                .waiting, "waiting on your orchestrator");
            const eleven = { line: "2026-11-13 07:42", msg: "m3", re: "m1",
                who: "your orchestrator", event: "answered", at: "07:44",
                text: "Eleven clean updates." };
            const answeredOnce = Said.exchange(routed, written.concat([eleven]), told);
            Expect.same("answered, the answer shows and the wait ends, who answered beside it, "
                    + "and the line still says when he said it",
                [answeredOnce.answers, answeredOnce.waiting, answeredOnce.by, answeredOnce.side],
                [["Eleven clean updates."], "", "your orchestrator", "07:42"]);
            const thirteen = Object.assign({}, eleven, { msg: "m4", supersedes: "m3",
                at: "07:45", text: "Thirteen clean updates." });
            const landed = { line: "2026-11-13 07:42", msg: "m5", who: "your orchestrator",
                event: "landed", at: "07:50", text: "Merged." };
            Expect.same("one that supersedes stands in its place, and a later one under it",
                Said.exchange(routed, written.concat([eleven, landed, thirteen]), told).answers,
                ["Thirteen clean updates.", "Merged."]);
            Expect.same("another line's answers are never this one's",
                Said.exchange(routed, [Object.assign({}, eleven, { line: "2026-11-13 07:43" })],
                    told).answers, []);
            Expect.same("taken up again after an answer, it waits once more",
                Said.exchange(routed, written.concat([eleven, { line: "2026-11-13 07:42",
                    msg: "m6", who: "Delta", event: "taken", at: "07:46" }]), told).waiting,
                "waiting on Delta");
            // Joel's 16:32 line on 13 November: his orchestrator took it up twice, saying what
            // it would do and then what it did, and the line showed neither (QCXZEB [203d9e2c]).
            const takenUp = [{ line: "2026-11-13 07:42", msg: "m8", who: "Your orchestrator",
                event: "routed", at: "07:42" }, { line: "2026-11-13 07:42", msg: "m9",
                who: "Your orchestrator", event: "taken", at: "07:46", text: "I have it." },
                { line: "2026-11-13 07:42", msg: "m10", who: "Your orchestrator",
                    event: "taken", at: "07:50", text: "Moved the windows back." }];
            const tookUp = Said.exchange(routed, takenUp, told);
            Expect.same("taken up with words, they show and it still waits on who has it, "
                    + "named as mid-sentence", [tookUp.answers, tookUp.waiting, tookUp.by],
                [["I have it.", "Moved the windows back."], "waiting on your orchestrator",
                    "your orchestrator"]);
            Expect.same("undone, it reads taken back",
                Said.exchange(routed, written.concat([{ line: "2026-11-13 07:42", msg: "m7",
                    event: "undone", at: "07:47" }]), told).stands, "taken back");
            const toDo = Said.followed(asking, [{ words: "how is it going?",
                at: new Date(2026, 10, 13, 7, 42, 20).toISOString(), stage: "replied",
                reply: "For you: call the bank" }]);
            Expect.same("what can't be undone is the answer itself",
                [Said.exchange(toDo, [], told).answers, Said.exchange(toDo, [], told).waiting],
                [["For you: call the bank"], ""]);
            Expect.same("said on an earlier day, its side says which",
                Said.exchange(routed, [], told, () => "yesterday").side, "yesterday 07:42");

            // The void keeps every talk on disk and the node serves them, so the line is made
            // from them and a restart, or a new day, hides nothing (WCJQSG [a2eb9575], Joel
            // at 18:05 on 2026-11-13: "now going in shows me nothing").
            const at = (hour, minute) => new Date(2026, 10, 13, hour, minute, 10).getTime();
            const served = (hour, minute, words, reply) => ({ id: `talk-${at(hour, minute)}`,
                at: new Date(at(hour, minute) + 500).toISOString(), words, stage: "over",
                reply: `Your orchestrator has it \u00b7 undo ${hour}:${minute}` + (reply ?? "") });
            const kept = Said.fromServed("VOID", served(16, 32,
                "windows everywhere\n\nAttached:\n- window: kitty \u00b7 pi"));
            Expect.same("a kept talk is his words, said when its id says, keyed by its undo",
                [kept.line, kept.since, Said.keyOf(kept), kept.said],
                ["windows everywhere", at(16, 32), "2026-11-13 16:32", "answered"]);
            const routedAt = (hour, minute) => ({ line: `2026-11-13 ${hour}:${minute}`,
                msg: `r${hour}${minute}`, who: "Your orchestrator", event: "routed",
                at: `${hour}:${minute}` });
            const answer = (hour, minute) => ({ line: `2026-11-13 ${hour}:${minute}`,
                msg: `a${hour}${minute}`, who: "Your orchestrator", event: "answered",
                at: `${hour}:${minute}`, text: "Done." });
            const lines = [[16, 32], [17, 45], [17, 46], [17, 48], [17, 49]]
                .map(([hour, minute]) => Said.fromServed("VOID",
                    served(hour, minute, `line ${hour}:${minute}`)));
            const allAnswered = lines.map(one => answer(...Said.keyOf(one).slice(11).split(":")
                .map(Number)));
            const events = lines.map(one => routedAt(...Said.keyOf(one).slice(11).split(":")
                .map(Number))).concat(allAnswered);
            const shown = shownLines => shownLines.map(one => one.line);
            Expect.same("five answered lines he hasn't seen all show, newest first",
                shown(Said.gathered([], lines, events, {})),
                ["line 17:49", "line 17:48", "line 17:46", "line 17:45", "line 16:32"]);
            const seen = Said.seenAfter({}, lines, events, at(18, 0));
            Expect.same("once seen, the newest three show",
                shown(Said.gathered([], lines, events, { seen })),
                ["line 17:49", "line 17:48", "line 17:46"]);
            // The line whose thread is open stays past them, so it never leaves under him
            // (our council, 2026-11-21, round 3).
            Expect.same("and the one whose thread is open, past them",
                shown(Said.gathered([], lines, events, { seen, keep: lines[0].since })),
                ["line 17:49", "line 17:48", "line 17:46", "line 16:32"]);
            const waiting = events.filter(event => event.msg !== "a1632");
            Expect.same("one still waiting shows first, seen or not",
                shown(Said.gathered([], lines, waiting, { seen })),
                ["line 16:32", "line 17:49", "line 17:48", "line 17:46"]);
            const later = events.concat([Object.assign(answer(17, 45), { msg: "b1745",
                text: "And merged." })]);
            Expect.same("a new answer to a seen line brings it back first",
                shown(Said.gathered([], lines, later, { seen })),
                ["line 17:45", "line 17:49", "line 17:48", "line 17:46"]);
            const yesterday = Said.fromServed("VOID", { id: `talk-${at(9, 5) - 86400000}`,
                words: "from yesterday", stage: "over",
                reply: "Your orchestrator has it \u00b7 undo 9:05" });
            Expect.same("an answer from an earlier day he hasn't seen still shows",
                shown(Said.gathered([], lines.concat([yesterday]), events.concat([
                    { line: "2026-11-12 09:05", msg: "y", who: "Delta", event: "answered",
                        at: "09:10", text: "Fixed." }]), { seen })),
                ["from yesterday", "line 17:49", "line 17:48", "line 17:46"]);
            const justSaid = Said.begun("VOID", "line 17:49", "line 17:49", at(17, 49) - 900);
            Expect.same("a line said here and kept by the void shows once",
                shown(Said.gathered([justSaid], lines, events, { seen })).length, 3);
            Expect.same("the same words said again later are a line of their own",
                shown(Said.gathered([Said.begun("VOID", "line 17:49", "line 17:49",
                    at(17, 52))], lines, events, { seen }))[0], "line 17:49");
            Expect.same("and wait while the one before is answered",
                Said.gathered([Said.begun("VOID", "line 17:49", "line 17:49", at(17, 52))],
                    lines, events, { seen }).length, 4);
            Expect.same("a line said here the void hasn't kept yet waits first",
                shown(Said.gathered([Said.begun("VOID", "new", "new", at(18, 1))], lines,
                    events, { seen }))[0], "new");
            // The steer inbox can file a later line's reply under an earlier one, which then
            // names the later line's key, and would show its answers (Joel at 23:39 on
            // 2026-11-13: "every entry is supposedly waiting on the same thing").
            const misfiled = [served(18, 56, "the to try view", ""),
                served(18, 58, "the cat drops", "")].map(one => Said.fromServed("VOID",
                Object.assign(one, { reply: "XY9H5C has it \u00b7 undo 18:59" })));
            const routings = [routedAt(18, 57), routedAt(18, 59)];
            Expect.same("each line keeps the void's own routing, never a later line's",
                Said.gathered([], misfiled, routings, {}).map(one => Said.keyOf(one)),
                ["2026-11-13 18:59", "2026-11-13 18:57"]);
            Expect.same("with no routings to read, a line keeps its reply's key",
                Said.gathered([], misfiled, [], {}).map(one => Said.keyOf(one)),
                ["2026-11-13 18:59", "2026-11-13 18:59"]);
            const pickedUp = waiting.concat([{ line: "2026-11-13 16:32", msg: "t1632",
                who: "Your orchestrator", event: "taken", at: "16:40", text: "On it." }]);
            Expect.same("a line taken up whose words he has seen no longer comes first",
                shown(Said.gathered([], lines, pickedUp, { seen })),
                ["line 17:49", "line 17:48", "line 17:46"]);
            Expect.same("a talk not delivered, failed without a word back, or :take's asking, "
                + "is no line", [Said.unanswered({ words: "", stage: "", reply: "" }),
                    Said.unanswered({ words: "hi", stage: "failed", reply: "" }),
                    Said.unanswered({ words: "hi", stage: "over", reply: "Kept." }),
                    Said.unanswered({ words: "undo 7:42", stage: "over", reply: "undone" })],
                [true, true, false, true]);
            Expect.same("seen is kept a month",
                Object.keys(Said.seenAfter({ "2026-10-01 09:00": 1, "2026-11-12 09:05": 2 }, [],
                    [], at(18, 0))), ["2026-11-12 09:05"]);
            Expect.same("a missing or broken file of what's seen is nothing seen",
                [Said.seenIn(""), Said.seenIn("{\"2026"), Said.seenIn("[1]")], [{}, {}, {}]);

            // Talk to It in the launcher shows the talk under the field as the line does,
            // from the session's own talk lines (Joel at 19:30 on 2026-11-13: "they need to
            // feel more like the void").
            // Once the session has it, it breathes the word its row says, so one talk is told
            // one way wherever Joel looks (VKCF3Z [2dbb1c2f]).
            const toIt = { sent: "sent", waiting: "waiting on {who}", unsent: "not delivered",
                stages: { delivered: "delivered", reading: "reading", replying: "replying" } };
            const when = (hour, minute, second) => new Date(2026, 10, 13, hour, minute,
                second ?? 0).getTime();
            const talkAt = (hour, minute, words, stage, reply) => ({ id: `talk-${when(hour,
                minute)}`, at: new Date(when(hour, minute, 1)).toISOString(), words, stage,
                reply: reply ?? "", why: "" });
            const justSent = Session.toSession("  is the fix in? ", when(20, 30));
            Expect.same("said here, it shows his words and sent, nothing breathing yet",
                Session.spoken(justSent, "Tune the launcher", toIt),
                { line: "is the fix in?", answers: [], waiting: "", stands: "sent", by: "",
                    side: "20:30" });
            Expect.same("delivered, and then read, it says so as its row does",
                ["delivered", "reading"].map(stage => Session.spoken(talkAt(20, 30,
                    "is the fix in?", stage), "Tune the launcher", toIt).waiting),
                ["delivered", "reading"]);
            Expect.same("a stage its row has no word for still waits on the session by name",
                Session.spoken(talkAt(20, 30, "is the fix in?", "delivered"), "Tune the launcher",
                    { waiting: "waiting on {who}" }).waiting, "waiting on Tune the launcher");
            const writing = Session.spoken(talkAt(20, 30, "is the fix in?", "replying", "Yes, "),
                "Tune the launcher", toIt);
            Expect.same("what it's writing shows as it writes, replying",
                [writing.answers, writing.waiting, writing.by], [["Yes,"], "replying", ""]);
            const itReplied = Session.spoken(talkAt(20, 30, "is the fix in?", "replied",
                "Yes, merged at 20:28."), "Tune the launcher", toIt);
            Expect.same("replied, the answer stands in place, who answered at its right",
                [itReplied.answers, itReplied.waiting, itReplied.stands, itReplied.by],
                [["Yes, merged at 20:28."], "", "", "Tune the launcher"]);
            Expect.same("never delivered, it says so and why",
                Session.spoken(Object.assign(talkAt(20, 30, "hi", "failed"), { why: "no inbox" }),
                    "Tune the launcher", toIt).stands, "not delivered \u00b7 no inbox");
            Expect.same("on an earlier day its side says which",
                Session.spoken(justSent, "x", toIt, () => "yesterday").side, "yesterday 20:30");
            const heardTalks = [talkAt(19, 0, "one", "read", "A."), talkAt(18, 0, "two", "read",
                "B."), talkAt(17, 0, "three", "over", "C."), talkAt(16, 0, "four", "read", "D."),
                talkAt(15, 0, "five", "replied", "E."), talkAt(14, 0, "six", "delivered")];
            const saidOf = shownTalks => shownTalks.map(one => one.words);
            Expect.same("those served show as the daemon picked and ordered them",
                saidOf(Session.sessionTalks([], heardTalks)),
                ["one", "two", "three", "four", "five", "six"]);
            Expect.same("one said here the daemon hasn't served yet shows first",
                saidOf(Session.sessionTalks([Session.toSession("six", when(20, 0))], heardTalks))[0],
                "six");
            Expect.same("one said here and served from its session's inbox shows once, as sent",
                Session.sessionTalks([Session.toSession("six", when(20, 0))],
                    [talkAt(20, 0, "six", "sent")]).map(one => one.id),
                [`talk-${when(20, 0)}`]);
            Expect.same("one said here and delivered shows once, as served",
                Session.sessionTalks([Session.toSession("six", when(20, 0))],
                    [talkAt(20, 0, "six", "delivered")]).map(one => one.stage), ["delivered"]);
            Expect.same("a reply not yet heard is to be told heard",
                [Session.unheard(heardTalks[4]), Session.unheard(heardTalks[0])], [true, false]);

            // A line opened as its thread: his words whole, then every event of its key in
            // the order written, superseded ones too, each with who and when, and the nerdy
            // bits for the fold (8GYNJ6 [851e94b2]).
            const threadWords = { has: "{who} has it", tookUp: "{who} took it up",
                letGo: "{who} let it go", taken: "taken back", sent: "sent",
                waiting: "waiting on {who}", void: "the void", picks: "picks a line",
                opens: "opens it", back: "back to the lines", began: "{who} began from it",
                follows: "follows it", onIt: "{who} is on it now",
                onItParked: "{who} is on it now, parked" };
            const threaded = Object.assign(Said.begun("VOID", "is the fix in?", "is the fix in?",
                when(20, 30)), { key: "2026-11-13 20:30" });
            const threadEvents = [
                { line: "2026-11-13 20:30", msg: "m1", owner: "WCJQSG",
                    who: "Your orchestrator", event: "routed", at: "20:30" },
                { line: "2026-11-13 20:29", msg: "x", who: "Elsewhere", event: "routed" },
                { line: "2026-11-13 20:30", msg: "m2", re: "m1", who: "Your orchestrator",
                    event: "taken", at: "20:31", text: "On it." },
                { line: "2026-11-13 20:30", msg: "m3", re: "m1", who: "Delta", event: "answered",
                    at: "20:40", text: "Not yet." },
                { line: "2026-11-13 20:30", msg: "m4", re: "m1", supersedes: "m3", who: "Delta",
                    event: "landed", at: "20:52", text: "Merged." },
                { line: "2026-11-13 20:30", msg: "m5", who: "Delta", event: "let-go",
                    at: "20:53" }
            ];
            const thread = Thread.threadOf(threaded, threadEvents, threadWords);
            Expect.same("a thread holds his words, when he said them, and every event of its key",
                [thread.line, thread.side, thread.steps.map(step => [step.text, step.by,
                    step.side, step.answer])],
                ["is the fix in?", "20:30", [
                    ["Your orchestrator has it", "", "20:30", false],
                    ["On it.", "Your orchestrator", "20:31", true],
                    ["Not yet.", "Delta", "20:40", true],
                    ["Merged.", "Delta", "20:52", true],
                    ["Delta let it go", "", "20:53", false]]]);
            Expect.same("its fold names the line's key, and each event's kind and messages",
                [thread.nerd, thread.steps[0].nerd, thread.steps[3].nerd],
                ["line 2026-11-13 20:30", "routed \u00b7 msg m1 \u00b7 to WCJQSG",
                    "landed \u00b7 msg m4 \u00b7 re m1 \u00b7 replaces m3"]);
            Expect.same("taken up with no words, it says who took it up",
                Thread.threadOf(threaded, [{ line: "2026-11-13 20:30", event: "taken",
                    who: "Delta", at: "20:31" }], threadWords).steps[0].text,
                "Delta took it up");
            Expect.same("a line the void hasn't written of holds only his words",
                [Thread.threadOf(Said.begun("VOID", "hi", "hi", when(21, 0)), threadEvents,
                    threadWords).steps, Thread.threadOf(Said.begun("VOID", "hi", "hi",
                    when(21, 0)), threadEvents, threadWords).nerd], [[], ""]);
            Expect.same("an earlier day's thread says which beside its time",
                Thread.threadOf(threaded, [], threadWords, { dayOf: () => "yesterday" }).side,
                "yesterday 20:30");
            // A reply typed in an open thread goes to the void as a line whose first line
            // names the thread by its key; the void writes it as `replied` on that key, which
            // the thread shows as his own words, as it does one said here until then (QCXZEB
            // [5eaea432], 8GYNJ6 [0543317b]).
            const replyKey = "2026-11-13 20:30";
            Expect.same("a reply goes as a line naming its thread first, and is known by it",
                [Thread.replying(replyKey, "and now?"),
                    Thread.threadKeyOf("reply 2026-11-13 20:30\nand now?"),
                    Thread.threadKeyOf("is the fix in?"),
                    Thread.threadKeyOf("reply to Delta\nplease")],
                ["reply 2026-11-13 20:30\nand now?", replyKey, "", ""]);
            const replyWritten = { line: replyKey, msg: "r1", re: "m4", owner: "WCJQSG",
                who: "Delta", event: "replied", at: "21:00", text: "and now?" };
            const repliedStep = Thread.threadOf(threaded, threadEvents.concat([replyWritten]),
                threadWords).steps[5];
            Expect.same("a reply the void wrote shows as his own words, its fold its messages",
                [repliedStep.text, repliedStep.mine, repliedStep.answer, repliedStep.by,
                    repliedStep.side, repliedStep.nerd],
                ["and now?", true, false, "", "21:00",
                    "replied \u00b7 msg r1 \u00b7 re m4 \u00b7 to WCJQSG"]);
            const replyHere = Said.begun("VOID", "and now?",
                Thread.replying(replyKey, "and now?"), when(21, 0));
            const replyServed = Said.begun("VOID", Thread.replying(replyKey, "and then?"),
                Thread.replying(replyKey, "and then?"), when(21, 5));
            const elsewhere = Said.begun("VOID", "hm",
                Thread.replying("2026-11-13 20:29", "hm"), when(21, 6));
            const pending = Thread.threadOf(threaded, threadEvents, threadWords,
                { replies: [replyHere, replyServed, elsewhere] }).steps.slice(5);
            Expect.same("replies to it not yet written show at once as his, without their key",
                pending.slice(0, 2).map(step => [step.text, step.mine, step.side]),
                [["and now?", true, "21:00"], ["and then?", true, "21:05"]]);
            // His last reply says how it stands while nothing has come of it: sent until
            // the void writes it, then whom it waits on, by name (Joel, 2026-11-21 10:27: "it
            // didn't indicate whether it was working on it").
            Expect.same("a reply not yet written stands as sent, in the voice, under it",
                pending.slice(2).map(step => [step.text, step.mine, step.answer, step.side]),
                [["sent", false, false, ""]]);
            // The void writes his reply under whom it sent it on to, the line's owner, or its
            // own route where nobody has answered, let go or not (8GYNJ6 [0543317b]), so that
            // name is whom it waits on, over whoever held the line before.
            const held = threadEvents.filter(event => event.event !== "let-go");
            const routedFirst = [{ line: replyKey, msg: "m1", owner: "WCJQSG",
                who: "Your orchestrator", event: "routed" }];
            Expect.same("a reply written waits on whom the void sent it to, by name, not address",
                [held, threadEvents, routedFirst].map(events => Thread.threadOf(threaded,
                    events.concat([replyWritten]), threadWords).steps.slice(-1)
                    .map(step => [step.text, step.mine])[0]),
                [["waiting on Delta", false], ["waiting on Delta", false],
                    ["waiting on Delta", false]]);
            // In the list his reply neither holds open nor leaves waiting a line whose
            // answers he has seen, or a thanks nobody answers would read as work left for
            // good (Joel, 2026-11-13 23:39: "tons of things still waiting"); the thread
            // says whom it waits on.
            const lineKey = Said.keyOf(threaded);
            const repliedTo = held.concat([replyWritten]);
            const seenAll = { [lineKey]: Said.past(repliedTo, lineKey).answers.length };
            Expect.same("his reply leaves an answered line as it was, waiting on nobody",
                [Said.open(threaded, held, seenAll), Said.open(threaded, repliedTo, seenAll),
                    Said.past(repliedTo, lineKey).waiting], [false, false, ""]);
            Expect.same("his reply to a line nobody has answered waits on whom it went to",
                Said.past(routedFirst.concat([replyWritten]), replyKey).waiting, "Delta");
            // The void may keep what was attached under his words (TalkLine.js's said).
            const withAttached = Object.assign({}, replyWritten,
                { text: Said.said("and now?", [{ kind: "clip", sent: "a note" }]) });
            Expect.same("a reply written with what was attached still counts as written",
                Thread.threadOf(threaded, threadEvents.concat([withAttached]), threadWords,
                    { replies: [replyHere] }).steps.slice(-1)[0].text, "waiting on Delta");
            Expect.same("a holder's name goes in as written, $ and all",
                Said.worded(threadWords, "waiting", "$& $'"), "waiting on $& $'");
            Expect.same("a reply written in a thread nobody has waits on the void",
                Thread.threadOf(threaded, [Object.assign({}, replyWritten, { who: "" })],
                    threadWords).steps.map(step => step.text),
                ["and now?", "waiting on the void"]);
            Expect.same("anything after his reply ends its standing",
                Thread.threadOf(threaded, threadEvents.concat([replyWritten, { line: replyKey,
                    msg: "r2", who: "Delta", event: "answered", at: "21:02",
                    text: "Now." }]), threadWords).steps.slice(-1).map(step => step.text),
                ["Now."]);
            Expect.same("a reply said here shows once when the void has written it",
                Thread.threadOf(threaded, threadEvents.concat([replyWritten]), threadWords,
                    { replies: [replyHere] }).steps.filter(step => step.text === "and now?")
                    .length, 1);
            // j and k pick a line in the list: the first j the newest, then on, never past
            // either end; k with none picked picks the newest too.
            Expect.same("j and k pick lines, never past either end",
                [Thread.picking(-1, 1, 4), Thread.picking(0, 1, 4), Thread.picking(2, 5, 4),
                    Thread.picking(1, -3, 4), Thread.picking(-1, -1, 4), Thread.picking(-1, 1, 0)],
                [0, 1, 3, 0, 0, -1]);
            // Return opens the line picked, and sends what's typed where none is picked or a
            // thread is open (Joel, 2026-11-21 10:27); the niri case holds it in insert.
            // Typing lets the pick go, but in the thread it opened, where typing is its reply,
            // so - comes back to it picked.
            Expect.same("typing lets a pick go, but not in its open thread",
                [Thread.afterTyping(2, false), Thread.afterTyping(2, true),
                    Thread.afterTyping(-1, true)], [-1, 2, -1]);
            const listed = [{ since: 30 }, { since: 20 }, { since: 10 }];
            Expect.same("Return opens the line picked, and only where no thread is open",
                [Thread.opening(1, listed, null), Thread.opening(-1, listed, null),
                    Thread.opening(0, listed, listed[2]), Thread.opening(5, listed, null)],
                [20, 0, 0, 0]);
            // Back from a thread, the line left is picked again by its key, wherever the list
            // moved it while it was open (our council, 2026-11-21, round 2).
            Expect.same("- comes back to the line left, by its key, and leaves a pick alone",
                [Thread.comingBack(1, listed, 10), Thread.comingBack(1, listed, 0),
                    Thread.comingBack(1, listed, 99)], [2, 1, -1]);
            // The foot says how to pick a line, that Return opens it, and how to come back,
            // by the keys of the mode he's in (Joel, 2026-11-21 10:23: "I have no clue how to
            // step into a thread").
            const footed = (asked) => Thread.footKeys(Object.assign({ listed: true, opens: false,
                threadOpen: false, typing: true, takes: "" }, asked), threadWords);
            Expect.same("the foot says how to pick a line, typing and in normal",
                [footed({}), footed({ typing: false }), footed({ listed: false })],
                [[["Tab", "picks a line"]], [["j", "picks a line"]], []]);
            Expect.same("with a line picked, the foot says Return opens it",
                footed({ opens: true }), [["\u21b5", "opens it"]]);
            Expect.same("in a thread, the foot says how to come back, typing and in normal",
                [footed({ threadOpen: true, opens: true }),
                    footed({ threadOpen: true, typing: false })],
                [[["Esc -", "back to the lines"]], [["-", "back to the lines"]]]);
            Expect.same("while the void can undo it, :take follows",
                footed({ takes: "Take It Back" }),
                [["Tab", "picks a line"], [":take", "take it back"]]);

            // Ctrl+] follows a thread to the cell the void began for it, else to whoever has
            // the line now, where either is a session Go To reaches, named by its own title;
            // a cell named may have ended, and the void says nothing of that (8GYNJ6
            // [d7c2c7b0]).
            const began = (cell, who) => ({ line: "2026-11-13 20:30", event: "spawned", cell,
                who, at: "20:35" });
            const spawning = threadEvents.concat([began("t1he7s", "Tern's fix"),
                began("FXLDGN", "Delta deploy"),
                { line: "2026-11-13 20:29", event: "spawned", cell: "OTHER1", who: "Other" }]);
            // Go To's reach as Agents answers it: the title of a session here, else nothing.
            const titles = { T1HE7S: "Tern", FXLDGN: "Delta Deploy", WCJQSG: "Orchestration",
                OTHER1: "Other", A1: "Alpha", B1: "Beta" };
            const hereAre = addresses => address => (addresses.includes(address)
                ? titles[address] : null);
            Expect.same("it goes to the newest cell begun for the line that's still here",
                [Thread.followed("2026-11-13 20:30", spawning,
                    hereAre(["T1HE7S", "FXLDGN", "WCJQSG", "OTHER1"])),
                Thread.followed("2026-11-13 20:30", spawning, hereAre(["T1HE7S", "WCJQSG"]))],
                [{ address: "FXLDGN", who: "Delta Deploy" },
                    { address: "T1HE7S", who: "Tern" }]);
            // A line as the void wrote one on 4 December, word for word.
            const wroteBegun = { line: "2026-12-04 16:34", event: "spawned", cell: "FXLDGN",
                who: "Delta deploy", at: "16:15", by: "WCJQSG",
                note: "backfilled from the owner's reply" };
            Expect.same("a cell is followed as the void writes its beginning",
                Thread.followed("2026-12-04 16:34", [wroteBegun], hereAre(["FXLDGN"])),
                { address: "FXLDGN", who: "Delta Deploy" });
            // Who has the line now, as the thread says it: the last routing, taking up or
            // reply names them, and nobody has it once it's let go or taken back.
            const onLine = (event, owner) => ({ line: "2026-11-13 20:30", event, owner,
                who: "Somebody" });
            const holding = events => [
                Thread.followed("2026-11-13 20:30", events, hereAre(["A1"])),
                Thread.followed("2026-11-13 20:30", events, hereAre(["A1", "B1"]))];
            const alpha = { address: "A1", who: "Alpha" };
            const beta = { address: "B1", who: "Beta" };
            Expect.same("with none begun still here, it goes to whoever has the line now",
                [holding([onLine("routed", "a1")]),
                    holding([onLine("routed", "A1"), onLine("routed", "B1")]),
                    holding([onLine("routed", "A1"), onLine("taken", "B1")]),
                    holding([onLine("routed", "A1"), onLine("replied", "B1")]),
                    holding([onLine("routed", "A1"), onLine("answered", "B1")]),
                    holding([onLine("routed", "A1"), onLine("let-go", "A1")]),
                    holding([onLine("routed", "A1"), onLine("undone")]),
                    holding([onLine("routed", "A1"), onLine("routed")]),
                    holding([onLine("let-go", "A1"), onLine("routed", "B1")]),
                    holding([onLine("routed", "A1"), onLine("taken", "A1"),
                        onLine("landed", "A1")]),
                    holding([onLine("routed", "A1"), onLine("answered", "A1"),
                        onLine("replied", "B1")])],
                [[alpha, alpha], [null, beta], [null, beta], [null, beta], [null, null],
                    [null, null], [null, null], [null, null], [null, beta], [null, null],
                    [null, beta]]);
            // A line taken up as the void writes one, its owner named, as each of the 196 on
            // Joel's machine is on 6 December; this one word for word, its text cut.
            const wroteTaken = { line: "2026-12-06 01:07", msg: "6bdc2d59", re: "08185cac",
                owner: "WCJQSG", who: "Your orchestrator", event: "taken", at: "01:08",
                text: "WCJQSG: taken up at 01:08 EST." };
            const ownedTaken = threadEvents.map(event => (event.event === "taken"
                ? Object.assign({}, event, { owner: "WCJQSG" }) : event));
            // Till its answer or its landing, after which the list says it waits on nobody.
            const untilOf = ending => Thread.followed("2026-11-13 20:30",
                ownedTaken.filter(event => !ending.includes(event.event)), hereAre(["WCJQSG"]));
            Expect.same("a line taken up is followed to whoever took it, until it's answered",
                [Thread.followed("2026-12-06 01:07", [wroteTaken], hereAre(["WCJQSG"])),
                    untilOf(["let-go", "answered", "landed"]), untilOf(["let-go", "landed"]),
                    untilOf(["let-go", "answered"]), untilOf([])],
                [{ address: "WCJQSG", who: "Orchestration" },
                    { address: "WCJQSG", who: "Orchestration" }, null, null, null]);
            Expect.same("a line let go since is followed only to a cell begun from it",
                [Thread.followed("2026-11-13 20:30", threadEvents, hereAre(["WCJQSG"])),
                    Thread.followed("2026-11-13 20:30", spawning, hereAre(["WCJQSG", "T1HE7S"]))],
                [null, { address: "T1HE7S", who: "Tern" }]);
            // Whichever of the newest cell still here and whoever has the line came last, so
            // it's the thread's last word of who is on it; a taking back ends only the holder.
            const lastOf = events => Thread.followed("2026-11-13 20:30", events,
                hereAre(["A1", "FXLDGN"]));
            Expect.same("it goes to whichever of a cell begun and whoever has it came last",
                [lastOf([onLine("routed", "A1"), began("FXLDGN", "Delta deploy"),
                    onLine("taken", "A1")]),
                    lastOf([onLine("routed", "A1"), began("FXLDGN", "Delta deploy")]),
                    lastOf([began("FXLDGN", "Delta deploy"), onLine("routed", "B1")]),
                    lastOf([began("FXLDGN", "Delta deploy"), onLine("routed", "A1"),
                        onLine("undone")]),
                    lastOf([onLine("routed", "A1"), began("FXLDGN", "Delta deploy"),
                        onLine("let-go", "A1")]),
                    lastOf([began("FXLDGN", "Delta deploy"), onLine("routed", "A1"),
                        began("GONE1", "Gone")])],
                [alpha, { address: "FXLDGN", who: "Delta Deploy" },
                    { address: "FXLDGN", who: "Delta Deploy" },
                    { address: "FXLDGN", who: "Delta Deploy" },
                    { address: "FXLDGN", who: "Delta Deploy" }, alpha]);
            Expect.same("and where Go To can't go, or there's no line, it goes nowhere",
                [Thread.followed("2026-11-13 20:30", spawning, hereAre(["OTHER1"])),
                    Thread.followed("2026-11-13 20:30", [onLine("routed", "A1")], () => ""),
                    Thread.followed("", spawning.concat([{ line: "", event: "routed",
                        owner: "WCJQSG", who: "Your orchestrator" }]), hereAre(["WCJQSG"])),
                    Thread.followed("2026-11-13 20:30", null, hereAre(["WCJQSG"])),
                    Thread.followed("2026-11-13 20:30", [began("", "Nobody"),
                        { line: "2026-11-13 20:30", event: "spawned", who: "Nobody" }],
                        () => "Anyone")],
                [null, null, null, null, null]);
            // Each asking walks every session, so it's asked once an address, a cell begun
            // and gone then routed to as often, and with no thread nothing is read at all
            // (0AC8C136 [804bd9fc]).
            const askedOf = [];
            const counting = address => {
                askedOf.push(address);
                return address === "WCJQSG" ? "Orchestration" : null;
            };
            const rerouted = [began("GONE1", "Gone")]
                .concat([0, 1, 2].map(() => onLine("routed", "gone1")),
                    [began("T1HE7S", "Tern's fix"), began("t1he7s", "Tern's fix")]);
            Thread.followed("2026-11-13 20:30", rerouted, counting);
            const unread = { filter: () => { throw new Error("the events were read"); } };
            Expect.same("each address is asked once, and with no thread none is, nor any event",
                [askedOf, Thread.followed("", unread, counting), askedOf.length],
                [["GONE1", "T1HE7S"], null, 2]);
            Expect.same("a cell begun from the line is said in the thread",
                Thread.threadOf(threaded, [began("FXLDGN", "Delta deploy")], threadWords)
                    .steps.map(step => [step.text, step.side, step.answer]),
                [["Delta deploy began from it", "20:35", false]]);
            // Go To's reach as Agents answers it, over a stand-in holding the void and two
            // sessions, one with no title.
            const heldHere = { VOID: { title: "Void Quest" },
                LISTEN: { title: "Listening Quest" }, BARE: { title: "" },
                BLANK: { title: " \t" } };
            const agents = { isVoid: address => address === "VOID",
                heldAt: address => heldHere[address] ?? null };
            Expect.same("Go To reaches a session still here by its title, never the void",
                [Thread.reachedBy(null, "LISTEN"), Thread.reachedBy(agents, "VOID"),
                    Thread.reachedBy(agents, "GONE"), Thread.reachedBy(agents, "BARE"),
                    Thread.reachedBy(agents, "BLANK"), Thread.reachedBy(agents, "LISTEN")],
                [null, null, null, "BARE", "BLANK", "Listening Quest"]);
            // Nowhere is null itself, as the view asks it, never undefined, each way out.
            Expect.same("a thread that goes nowhere gives null",
                [Thread.followed("2026-11-13 20:30", [], hereAre([])),
                    Thread.followed("", spawning, hereAre(["T1HE7S"])),
                    Thread.followed("2026-11-13 20:30", [onLine("routed", "A1")], () => ""),
                    Thread.followed("2026-11-13 20:30", spawning, hereAre([])),
                    Thread.followed("2026-11-13 20:30",
                        [Object.assign(onLine("routed", ""), { cell: "A1" })], hereAre(["A1"]))]
                    .map(String),
                ["null", "null", "null", "null", "null"]);
            // The thread's last step names where Ctrl+] goes by the session's own title, and
            // that it's parked, the address under the fold; none where it goes nowhere.
            const listening = { address: "LISTEN", who: "Listening Quest" };
            const onItSteps = (follows, parked) => Thread.drawnOf(Thread.threadOf(threaded,
                [began("listen", "Tern's fix")], threadWords),
                Thread.goingOf(Thread.goingSaid(follows, parked)), threadWords)
                .steps.map(step => [step.text, step.nerd, step.follows === true]);
            Expect.same("the thread's last step says who Ctrl+] goes to, and if parked",
                [onItSteps(listening, false), onItSteps(listening, true), onItSteps(null, true),
                    Thread.drawnOf(null, listening, threadWords)],
                [[["Tern's fix began from it", "spawned", false],
                    ["Listening Quest is on it now", "at LISTEN", true]],
                    [["Tern's fix began from it", "spawned", false],
                        ["Listening Quest is on it now, parked", "at LISTEN", true]],
                    [["Tern's fix began from it", "spawned", false]], null]);
            // What's scrolled and what's pinned, and how the room is shared between them, a
            // line and a gap of 1 apart: the pin whole, the scrolled steps the rest in whole
            // lines, at least one, scrolling to their end.
            const onItThread = Thread.drawnOf(Thread.threadOf(threaded,
                [began("listen", "Tern's fix")], threadWords), listening, threadWords);
            const splitSaid = split => [split.scrolled.map(step => step.text),
                split.pinned.map(step => step.text)];
            Expect.same("a thread's on-it step is pinned apart, his words first above",
                [splitSaid(Thread.splitOf(onItThread)), splitSaid(Thread.splitOf(null)),
                    splitSaid(Thread.splitOf(Thread.drawnOf(Thread.threadOf(threaded, [],
                        threadWords), null, threadWords)))],
                [[["is the fix in?", "Tern's fix began from it"],
                    ["Listening Quest is on it now"]], [[], []], [["is the fix in?"], []]]);
            const roomed = (whole, room, lines, nerdy) => Thread.roomsOf({ whole, room,
                pitch: 1, gap: 1, lines, nerdy });
            Expect.same("the pin takes its lines whole, and the scrolled steps the rest",
                [roomed(5, Infinity, 1, false), roomed(30, 10, 1, false), roomed(30, 10, 1, true),
                    roomed(30, 10, 2, false), roomed(30, 10, 0, false), roomed(30, 2.5, 1, false),
                    roomed(5, 10, 0, false)],
                [[2, 5, 0], [2, 8, 22], [3, 7, 23], [3, 7, 23], [0, 10, 20], [2, 1, 29], [0, 5, 0]]
                    .map(([pinned, scrolled, furthest]) => ({ pinned, scrolled, furthest })));
            // Where it goes is held as text, the same while it is, read back whole.
            Expect.same("where Ctrl+] goes is said the same while it is, and read back",
                [Thread.goingSaid(listening, false) === Thread.goingSaid(
                    { address: "LISTEN", who: "Listening Quest" }, false),
                    Thread.goingSaid(listening, true) === Thread.goingSaid(listening, false),
                    Thread.goingSaid(null, true), String(Thread.goingOf("")),
                    Thread.goingOf(Thread.goingSaid(listening, true))],
                [true, false, "", "null",
                    { address: "LISTEN", who: "Listening Quest", parked: true }]);
            // A title is named by its first line with words, as the step says it on one.
            const lined = { isVoid: () => false,
                heldAt: address => ({ L1: { title: "Tern\nYour orchestrator let it go" },
                    L2: { title: "\u2028Tern" }, L3: { title: "Tern \r\nmore" } })[address] };
            Expect.same("a session is named by its title's first line",
                ["L1", "L2", "L3"].map(address => Thread.reachedBy(lined, address)),
                ["Tern", "Tern", "Tern"]);
            // The journal says whether Go To took the key, by the address alone, and the
            // launcher says a session gone by the press is gone.
            Expect.same("the journal says the key went only where Go To took it",
                [Thread.wentFor({ went: true }, "LISTEN"), Thread.wentFor({ went: false }, "A1"),
                    Thread.wentFor(null, "B1")],
                [{ said: "talk line: went from a thread to LISTEN", gone: false },
                    { said: "talk line: couldn't go from a thread to A1", gone: false },
                    { said: "talk line: couldn't go from a thread to B1", gone: true }]);
            // Go To's telling waits while the launcher is up, so the key is offered only in
            // an open thread with the launcher neither open nor opening.
            const launcherAt = (open, opening) => ({ open, opening });
            Expect.same("Ctrl+] is offered only in an open thread with the launcher down",
                [Thread.followable(null, launcherAt(false, false)),
                    Thread.followable({ key: "k" }, launcherAt(true, false)),
                    Thread.followable({ key: "k" }, launcherAt(false, true)),
                    Thread.followable({ key: "k" }, launcherAt(false, false))],
                [false, false, false, true]);
            // Its word is the key's own, as every key's is: the thread above says who began
            // from the line or has it, and a name beside the other keys outgrows the foot.
            Expect.same("in a thread that follows somewhere, the foot says Ctrl+] follows it",
                [footed({ threadOpen: true, typing: false, follows: true }),
                    footed({ threadOpen: true, follows: true }),
                    footed({ threadOpen: true, follows: false }),
                    footed({ threadOpen: false, opens: true, follows: true })],
                [[["-", "back to the lines"], ["Ctrl+]", "follows it"]],
                    [["Esc -", "back to the lines"], ["Esc Ctrl+]", "follows it"]],
                    [["Esc -", "back to the lines"]], [["\u21b5", "opens it"]]]);
            // The widest foot, all three, in order, typing and in normal.
            const widest = typing => footed({ threadOpen: true, typing, follows: true,
                takes: "Take It Back" });
            Expect.same("in a thread with :take, the foot says all three in order",
                [widest(true), widest(false)],
                [[["Esc -", "back to the lines"], ["Esc Ctrl+]", "follows it"],
                    [":take", "take it back"]],
                    [["-", "back to the lines"], ["Ctrl+]", "follows it"],
                        [":take", "take it back"]]]);
            // A foot short of room gives way by whole hints from its end, measured as KeyHints
            // measures them, here a letter a unit and a mark of 1 between key and word.
            const lettered = (key, word) => key.length + 1 + word.length;
            const fitIn = room => Thread.fittedKeys(widest(true), room, lettered, 2).length;
            Expect.same("the foot keeps as many whole hints as fit, from its start",
                [fitIn(1000), fitIn(23 + 2 + 21 + 2 + 18), fitIn(23 + 2 + 21 + 2 + 17),
                    fitIn(23 + 2 + 21), fitIn(23), fitIn(22), fitIn(0)],
                [3, 3, 2, 2, 1, 0, 0]);
            Qt.exit(0);
        } catch (error) {
            Expect.fail(error.message);
        }
    }
}
