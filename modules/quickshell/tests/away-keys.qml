// When his keys back in use say the person back over a mark that he is
// away, as pieces/AwayKeys.js works it out, and what the journal says
// of their ask, which pieces/AwayMark.js words, run in Qt's own
// JavaScript engine, the one the shell runs them in. The
// `marked-away-says-a-mark-and-a-press` check copies the two beside this
// file and runs `qml -platform offscreen away-keys.qml` after the mark's
// own cases (tests/away-mark.qml), where these stood until that file had
// room for no more. It exits 0 once every case holds, and otherwise 1,
// saying which didn't.
import QtQuick
import "Expect.js" as Expect
import "pieces/AwayKeys.js" as AwayKeys
import "pieces/AwayMark.js" as AwayMark

QtObject {
    Component.onCompleted: Expect.run(cases)

    // His keys say him back by themselves (Joel, 2026-12-11: "we need to
    // have logic to auto-discover when i am back, and it can't be tied
    // simply to agentic use"). A mark said one night stood through most
    // of his first hour at the desk the next day, the bell held with it,
    // until he had typed to a session for ten minutes (2026-12-13). What
    // the shell keeps of his keys (Stillness.js) says since when they have
    // been back in use after ten minutes still; ten minutes on, with no
    // such stillness between, a key says him back over a mark said before
    // they came back. Keys in use from before he said it never do, since
    // saying he's away and typing on is no coming back.
    function awayKeys() {
        const minute = 60000;
        const said = Date.UTC(2026, 11, 13, 5, 25, 36);
        const came = Date.UTC(2026, 11, 13, 19, 19, 0);
        const here = { word: "here", since: came, stillFrom: said + 10 * minute };
        const hour = came + 60 * minute;
        // A tally of keys heard in minutes that lie so many (`ago`) before
        // `now`, and a key heard in each of the five up to `now` unless a
        // case says another tally.
        const minuteOf = at => Math.floor(at / minute);
        const keyedAgo = (since, now, ago) => ({ since,
            keyed: (ago ?? [4, 3, 2, 1, 0]).map(one => minuteOf(now) - one) });
        const back = (still, marked, now, tally) => AwayKeys.back(still,
            tally === undefined ? keyedAgo(still?.since, now) : tally, marked, now);
        Expect.same("keys back in use ten minutes after a stillness say him back over a "
            + "mark said before they came back, from the tenth minute on and not before",
            [back(here, said, came + 10 * minute - 1), back(here, said, came + 10 * minute),
                back(here, said, came + 300 * minute)], [0, came, came]);
        Expect.same("keys still, keys in use from before he said he's away or from as he "
            + "said it, and a coming back that bears no time say nothing of him back",
            [back({ word: "still", since: came, stillFrom: 0 }, said, came + 60 * minute),
                back({ word: "here", since: said - minute, stillFrom: said - 30 * minute }, said,
                    came),
                back({ word: "here", since: said, stillFrom: said - 30 * minute }, said, came),
                back({ word: "here", since: 0, stillFrom: 0 }, said, came)], [0, 0, 0, 0]);
        Expect.same("a mark that bears no time, a word of his keys that is none, and a time "
            + "that is none or is written as words say nothing of him back",
            [back(here, 0, came + 60 * minute), back(here, Number.NaN, came + 60 * minute),
                back(here, undefined, came + 60 * minute), back(null, said, came + 60 * minute),
                back(undefined, said, came + 60 * minute), back({}, said, came + 60 * minute),
                back({ word: "here", since: "soon" }, said, came + 60 * minute),
                back(here, said, Number.NaN), back(here, said, undefined),
                back(here, String(said), came + 60 * minute),
                back({ word: "here", since: String(came) }, said, came + 60 * minute),
                back(here, said, String(came + 60 * minute))],
            [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        // A shell that found no line kept says him here from its start
        // with no stillness beside it. It was taken for a coming back
        // whenever it came after the mark, so a machine started again
        // five minutes after he said he's away, and ten more minutes of
        // finishing up, took the mark off as he left (a council,
        // 2026-12-14). A stillness the shell saw needs no such wait.
        const started = at => ({ word: "here", since: at, stillFrom: 0 });
        const soon = said + 10 * minute - 1;
        Expect.same("a start that found no line kept is a coming back only where it came "
            + "ten minutes or more after the mark, a coming back with a stillness seen "
            + "beside it from any time after the mark, and one that says no stillness at "
            + "all as a start does",
            [back(started(soon), said, soon + 60 * minute),
                back(started(soon + 1), said, soon + 60 * minute),
                back({ word: "here", since: said + 1, stillFrom: said - minute }, said, hour),
                back({ word: "here", since: soon }, said, soon + 60 * minute),
                back({ word: "here", since: soon + 1 }, said, soon + 60 * minute)],
            [0, soon + 1, said + 1, 0, soon + 1]);
        // "Here since" ten minutes old is no ten minutes of keys: one touch
        // after a stillness, one inside ten minutes of it and one past the
        // tenth minute made it, so a mouse nudged three times in a night
        // took the mark off, and every bell rang until morning (HBZALA,
        // 2026-12-13). So a key must have come in five minutes, which hands
        // at the keys give and a nudge doesn't. How the five must lie is
        // the next case's.
        Expect.same("keys heard in fewer than five minutes up to this one, or heard only "
            + "of another coming back or of none, say nothing of him back",
            [back(here, said, hour, keyedAgo(came, hour, [3, 2, 1, 0])),
                back(here, said, hour, keyedAgo(came, hour, [3, 2, 1, 0, -1])),
                back(here, said, hour, keyedAgo(came - minute, hour)),
                back(here, said, hour, { since: came, keyed: 5 }),
                back(here, said, hour, { since: came, minutes: 5, last: 0 }),
                back(here, said, hour, null), back(here, said, hour, {})],
            [0, 0, 0, 0, 0, 0, 0]);
        // Counted over all the minutes since they came back, six touches
        // nine minutes apart gave five, and so did five minutes of his
        // own keys with one stray touch ten minutes after he left (a
        // council, 2026-12-13).
        // The key that asks is itself one of the five, so five minutes of
        // his own keys and one stray touch five or six minutes after he
        // left still took the mark off (a council, 2026-12-14). Asked for
        // one more key in the two minutes before the newest, two touches
        // a minute or two apart did the same, six or seven minutes after
        // three of his own (the council on that). So the five newest
        // minutes with a key in them must follow one another, each within
        // two of the next, and the newest be this minute or, as a tick
        // counts, the last. Minutes older than those five weigh nothing.
        Expect.same("keys say him back only where the five newest minutes with a key in "
            + "them follow one another, each within two of the next, and the newest is "
            + "this minute or the one before",
            [back(here, said, hour, keyedAgo(came, hour, [9, 8, 7, 6, 5, 0])),
                back(here, said, hour, keyedAgo(came, hour, [9, 8, 7, 6, 3, 0])),
                back(here, said, hour, keyedAgo(came, hour, [9, 8, 7, 6, 2, 0])),
                back(here, said, hour, keyedAgo(came, hour, [9, 8, 7, 6, 1, 0])),
                back(here, said, hour, keyedAgo(came, hour, [9, 8, 7, 1, 0])),
                back(here, said, hour, keyedAgo(came, hour, [9, 7, 5, 2, 0])),
                back(here, said, hour, keyedAgo(came, hour, [7, 6, 5, 3, 1])),
                back(here, said, hour, keyedAgo(came, hour, [9, 4, 3, 2, 1, 0])),
                back(here, said, hour, keyedAgo(came, hour, [5, 4, 3, 2, 1])),
                back(here, said, hour, keyedAgo(came, hour, [8, 7, 6, 5, 4, 1])),
                back(here, said, hour, keyedAgo(came, hour, [6, 5, 4, 3, 2])),
                back(here, said, hour, keyedAgo(came, hour, [8, 6, 4, 2, 0])),
                back(here, said, hour, keyedAgo(came, hour, [10, 6, 4, 2, 0])),
                back(here, said, hour, keyedAgo(came, hour, [45, 36, 27, 18, 9, 0])),
                back(here, said, hour, keyedAgo(came, hour, [15, 14, 13, 12, 11, 0]))],
            [0, 0, 0, 0, 0, 0, came, came, came, 0, 0, came, 0, 0, 0]);
        // His keys are read at the clock's time with every step it was
        // set back by added back, so no step makes their reading go
        // back. Read at the clock's own, a clock set back left the
        // minutes kept reading nearer than they were: eight minutes of
        // his keys, the clock set back seven, and one touch eight
        // minutes after he left followed them as the tenth minute. The
        // tally was dropped whole for that at any step back, with a
        // line in the journal and rules for when it was owed, which
        // three councils found wrong in turn (2026-12-14). A step is
        // what the steady time ran on by that the clock's did not; one
        // under a second is let by, the two being read a moment apart.
        const read = (wall, steady) => ({ wall, steady });
        const stepped = (last, now) => AwayKeys.stepped(last, now);
        Expect.same("a clock is set back by as far as the steady time ran on that the "
            + "clock's did not, a second or more: five minutes back as five minutes, an "
            + "hour back over a minute gone by as an hour, a second as a second; and by "
            + "nothing under a second, where the two ran on alike, where the clock was "
            + "set on, through a sleep the steady time didn't run in, with no reading "
            + "before, or with a time that is none or is written as words",
            [stepped(read(hour, 1000), read(hour - 5 * minute + 20, 1020)),
                stepped(read(hour, 1000), read(hour - 59 * minute, 1000 + minute)),
                stepped(read(hour, 1000), read(hour - 1000, 1000)),
                stepped(read(hour, 1000), read(hour - 999, 1000)),
                stepped(read(hour, 1000), read(hour + minute, 1000 + minute)),
                stepped(read(hour, 1000), read(hour + 60 * minute, 1000 + minute)),
                stepped(read(hour, 1000), read(hour + 480 * minute, 1005)),
                stepped(null, read(hour, 1000)),
                stepped(read(hour, Number.NaN), read(hour - minute, 1000)),
                stepped(read(hour, 1000), read(undefined, 2000)),
                stepped(read(hour, 1000), read(hour - minute, "1000"))],
            [5 * minute, 60 * minute, 1000, 0, 0, 0, 0, 0, 0, 0, 0]);
        // A time the clock gave, a coming back's or a mark's, is kept
        // with how far the clock had been set back as his keys first
        // read it, and read with that added: read bare, a coming back
        // first seen after a step read that much older to keys read
        // that much on, and the ten minutes back were no rule at all
        // for the rest of the shell's day.
        const seen = AwayKeys.sighted(null, came, 0);
        const later = AwayKeys.sighted(seen, came, 5 * minute);
        const next = AwayKeys.sighted(later, came + 90 * minute, 5 * minute);
        Expect.same("a time is kept with how far the clock had been set back as his keys "
            + "first read it, the same through a step after it, and another time is "
            + "kept anew with the steps before it",
            [seen, later, next],
            [{ stamp: came, behind: 0 }, { stamp: came, behind: 0 },
                { stamp: came + 90 * minute, behind: 5 * minute }]);
        Expect.same("a time so kept reads with the steps before its sighting added; no "
            + "time, one that is none, one before 1970 and none kept stay as they are",
            [AwayKeys.slid(seen), AwayKeys.slid(next),
                AwayKeys.slid({ stamp: 0, behind: minute }),
                Number.isNaN(AwayKeys.slid({ stamp: Number.NaN, behind: minute })),
                AwayKeys.slid({ stamp: -1, behind: minute }), AwayKeys.slid(null)],
            [came, came + 95 * minute, 0, true, -1, 0]);
        Expect.same("what the shell keeps of his keys bears the coming back's time as "
            + "his keys read it where they are here, with all else it keeps, and is as "
            + "it was where they are still or nothing is kept",
            [AwayKeys.came(here, came + 5 * minute),
                AwayKeys.came({ word: "still", since: came }, came + 5 * minute),
                AwayKeys.came(null, 0)],
            [{ word: "here", since: came + 5 * minute, stillFrom: said + 10 * minute },
                { word: "still", since: came }, null]);
        const heard = (before, still, now) => AwayKeys.heard(before, still, now);
        const first = heard(null, here, came + minute);
        const second = heard(first, here, came + 2 * minute);
        const none = { since: 0, keyed: [] };
        // A minute after the one heard is one a clock since set back
        // left. Kept, it counted again with no key once the clock reached
        // it (a council, 2026-12-14).
        Expect.same("a key is counted once for the minute it comes in, from the first since "
            + "his keys came back, only the minutes of the last ten are kept and none "
            + "after the one heard, and all begin anew once they come back again",
            [first, heard(first, here, came + minute + 59999), second.keyed,
                heard(second, here, came + minute + 30000), heard(second, here, came).keyed,
                heard(second, here, came + 11 * minute).keyed,
                heard(second, here, came + 12 * minute).keyed,
                heard(second, { word: "here", since: came + 90 * minute }, came + 91 * minute)],
            [{ since: came, keyed: [minuteOf(came + minute)] }, first,
                [minuteOf(came + minute), minuteOf(came + 2 * minute)], first,
                [minuteOf(came)],
                [minuteOf(came + 2 * minute), minuteOf(came + 11 * minute)],
                [minuteOf(came + 12 * minute)],
                { since: came + 90 * minute, keyed: [minuteOf(came + 91 * minute)] }]);
        // Which minute a tick counts and whether a coming back asks again
        // stood in the piece, where only a door stood in and three waits
        // reached their edges (a council, 2026-12-14).
        const at = came + 10 * minute;
        Expect.same("a key come is counted at its own time, and a tick a second before "
            + "its own, only for keys in use by then",
            [AwayKeys.counts(false, at, at), AwayKeys.counts(undefined, 0, at),
                AwayKeys.counts(true, at - 1000, at), AwayKeys.counts(true, at - 999, at),
                AwayKeys.counts(true, 0, at)],
            [at, at, at - 1000, 0, at - 1000]);
        Expect.same("his keys ask the door once for each coming back, and again for the "
            + "same one only from the time it was left to, never where they don't say "
            + "him back",
            [AwayKeys.asks(came, 0, 0, at), AwayKeys.asks(came, came - minute, 0, at),
                AwayKeys.asks(came, came, 0, at), AwayKeys.asks(came, came, at + 1, at),
                AwayKeys.asks(came, came, at, at), AwayKeys.asks(0, 0, 0, at),
                AwayKeys.asks(0, came, at, at)],
            [true, true, false, false, true, false, false]);
        // What his keys tell the door beyond a press's words, which of the
        // door's ends lets a coming back ask again, and how long each ask
        // in a row that ended so leaves it: a mark said since came off
        // by keys back before it, the door's two later refusals read as
        // faults and were asked again, and a door broken for good was
        // asked each minute (a council, 2026-12-14).
        const became = (code, err) => AwayMark.pressed(code, "", err, false);
        const ends = [became(23, "pi-here: nobody is at the keys"),
            became(22, "pi-here: a mark said since stands"), became(20, "pi-here: nobody"),
            became(1, "Node.js v22"),
            became(69, "say-back: this machine's pi has no door for a press yet"),
            became(0, ""), became(21, "pi-here: a cloud machine")];
        const press = ["say-back", "door"];
        Expect.same("his keys' ask says a press's words and then the time of the mark "
            + "they were read over, whole milliseconds as digits alone, and changes "
            + "nothing of the press's own",
            [AwayKeys.over(press, 1797139536000.7), press, AwayKeys.over([], 5)],
            [["say-back", "door", "--marked", "1797139536000"], ["say-back", "door"],
                ["--marked", "5"]]);
        Expect.same("a door that found nobody at the keys, or a mark said since, is a "
            + "refusal whose line is the door's; and only a program that failed and a "
            + "door gone let the same coming back ask again",
            [ends.map(one => `${one.kind} | ${one.line}`).slice(0, 2),
                ends.map(one => AwayKeys.retries(one))],
            [["refused | nobody is at the keys", "refused | a mark said since stands"],
                [false, false, false, true, true, false, false]]);
        // A 2 the door says under its name is the door asked wrongly: a
        // fault of ours, and one that asking again doesn't change. Read
        // as any fault it was asked again by the same coming back, a
        // minute on and then later, for as long as he typed (a council,
        // 2026-12-14).
        const wrong = [became(2, "pi-here: that time is none this door knows"),
            became(2, "bash: no such option"), became(2, ""),
            AwayMark.pressed(2, "", "pi-here: asked wrongly", true),
            became(9, "pi-here: asked wrongly")];
        Expect.same("a 2 the door says under its name is a fault that lets the same coming "
            + "back ask no more; a 2 under no name of the door's, one a signal ended, or "
            + "another exit under its name is a program that failed, and may",
            wrong.map(one => `${one.kind} | ${AwayKeys.retries(one)}`),
            ["fault | false", "fault | true", "fault | true", "fault | true", "fault | true"]);
        Expect.same("the same coming back may ask again a minute after the minute's "
            + "start nearest its ask's end, then two, four and so on, an hour at most, "
            + "however many ended so",
            [1, 2, 3, 6, 7, 8, 5000, 0].map(tries => AwayKeys.leftTo(at + 30, tries) - at),
            [minute, 2 * minute, 4 * minute, 32 * minute, 60 * minute, 60 * minute,
                60 * minute, minute]);
        // The time it is left runs from the minute's start nearest the
        // ask's end. Run from the ask to the millisecond, a tick's ask
        // was asked again at the next tick only where that one was
        // handled no sooner in its minute, and a door slower to fail
        // than it was left was asked again the moment it ended. Run
        // from the start of the minute it ended in, a door that failed
        // in a minute's last second was asked again by the next key,
        // and a tick handled a moment before its minute was left to
        // the very minute it asked for (two councils, 2026-12-14).
        Expect.same("an ask that ended thirty milliseconds into a minute, or one short "
            + "of its half, is left to that minute's start and a minute on; one that "
            + "ended at its half or one short of its end, or five short of the "
            + "minute before's, is left a minute from the next minute's start; and "
            + "one that ended five minutes after it was asked, the second in a row, "
            + "is left two minutes from the minute's start nearest its end, not from "
            + "its ask",
            [AwayKeys.leftTo(at + 30, 1) - at, AwayKeys.leftTo(at + minute / 2 - 1, 1) - at,
                AwayKeys.leftTo(at + minute / 2, 1) - at,
                AwayKeys.leftTo(at + minute - 1, 1) - at, AwayKeys.leftTo(at - 5, 1) - at,
                AwayKeys.leftTo(at + 5 * minute + 5, 2) - at],
            [minute, minute, 2 * minute, 2 * minute, minute, 7 * minute]);
        // Another coming back starts the count of asks that ended so
        // anew, which only the order of the piece's cases held (a
        // council, 2026-12-14).
        Expect.same("the asks in a row that ended by a fault or a door gone are counted "
            + "on for the coming back last asked for, and from none for another",
            [AwayKeys.tried(3, came, came), AwayKeys.tried(3, came + minute, came),
                AwayKeys.tried(0, came, 0)],
            [3, 0, 0]);
        Expect.same("a key while his keys are said still, with a coming back that bears "
            + "no time, or at a time that is none is counted for no coming back",
            [heard(first, { word: "still", since: came, stillFrom: 0 }, came + minute),
                heard(first, { word: "here", since: 0, stillFrom: 0 }, came + minute),
                heard(first, null, came + minute), heard(first, here, Number.NaN)],
            [none, none, none, none]);
        // His keys' word is written apart from a press's, so the journal
        // tells which took a mark off, and a door that refused his keys is
        // never said as a press that he didn't make.
        const written = (code, kind, line) => {
            const one = AwayMark.written(code, { kind, line }, true);
            return `${one.warns} | ${one.text}`;
        };
        const ended = "launcher: saying he's back by his keys ended";
        Expect.same("what the journal says of his keys saying him back names them, and "
            + "never a press",
            [written(0, "back", "marked here"), written(0, "back", ""),
                written(20, "refused", "nobody is there"), written(9, "fault", "x")],
            ["false | launcher: said back by keys in use ten minutes: \"marked here\"",
                "false | launcher: said back by keys in use ten minutes: it said no line",
                `true | ${ended} 20: "nobody is there"`, `true | ${ended} 9 by a fault: "x"`]);
        // say-back says under its name that a door took no mark's time
        // and was asked as a press asks (../say-back.sh): the journal's
        // line for a mark taken off so read as one a weighed ask left,
        // so nothing told afterwards which it had been (a council,
        // 2026-12-14). The journal says it beside the exit, whatever the
        // door then answered.
        const bare = "say-back: this door takes no mark's time, so it is asked as a press asks";
        const noted = "(the door takes no mark's time, so it was asked as a press asks)";
        const barely = (code, out, err) => AwayMark.written(code,
            AwayMark.pressed(code, out, err, false), true, AwayKeys.bare(err)).text;
        Expect.same("the journal says his keys' ask was asked bare where say-back's line of "
            + "that stands on stderr, a tab after its name or a space or two, or under "
            + "a line say-back said before it, whatever "
            + "the door then answered, and never where it doesn't, under say-back's other "
            + "line, a line that opens otherwise, one whose word runs on past the "
            + "mark's time or one that only holds it",
            [barely(0, "pi-here: marked here", bare),
                barely(20, "", `${bare}\npi-here: nobody is there`),
                barely(1, "", `${bare}\nNode.js v22`),
                barely(0, "pi-here: marked here", bare.replace(": ", ":\t")),
                barely(0, "pi-here: marked here", bare.replace(": ", ":  ")),
                barely(0, "pi-here: marked here", `say-back: couldn't mark\n${bare}`),
                barely(0, "pi-here: marked here", "say-back: couldn't mark"),
                barely(0, "pi-here: marked here", "say-back: this door takes no marks"),
                barely(0, "pi-here: marked here", bare.replace("time,", "timetable,")),
                barely(0, "pi-here: marked here", `pi-here: it said ${bare}`),
                barely(0, "pi-here: marked here", undefined)],
            [`launcher: said back by keys in use ten minutes ${noted}: "marked here"`,
                `${ended} 20 ${noted}: "nobody is there"`,
                `${ended} 1 by a fault ${noted}: "${bare} | Node.js v22"`,
                `launcher: said back by keys in use ten minutes ${noted}: "marked here"`,
                `launcher: said back by keys in use ten minutes ${noted}: "marked here"`,
                `launcher: said back by keys in use ten minutes ${noted}: "marked here"`,
                "launcher: said back by keys in use ten minutes: \"marked here\"",
                "launcher: said back by keys in use ten minutes: \"marked here\"",
                "launcher: said back by keys in use ten minutes: \"marked here\"",
                "launcher: said back by keys in use ten minutes: \"marked here\"",
                "launcher: said back by keys in use ten minutes: \"marked here\""]);
    }

    // What a tick's time is weighed as, which press ends his keys'
    // asking, and which coming back it ends it for: each stood in the
    // piece or nowhere, where a tick handled before its minute missed
    // the ask it was left to, a press asked wrongly ended a retry the
    // words said it left, and a press before his keys' first ask ended
    // nothing (a council, 2026-12-14).
    function leftAndAnswered() {
        const minute = 60000;
        const said = Date.UTC(2026, 11, 13, 5, 25, 36);
        const came = Date.UTC(2026, 11, 13, 19, 19, 0);
        const at = came + 10 * minute;
        Expect.same("a tick is weighed at the clock's minute where it is handled before "
            + "it, and as it is handled where that is later or the clock gives no "
            + "time; a key is weighed as it comes",
            [AwayKeys.weighed(true, at, at - 5), AwayKeys.weighed(true, at, at + 30),
                AwayKeys.weighed(true, Number.NaN, at - 5), AwayKeys.weighed(false, at, at - 5),
                AwayKeys.weighed(undefined, at, at - 5)],
            [at, at + 30, at - 5, at - 5, at - 5]);
        const became = (code, err) => AwayMark.pressed(code, "", err, false);
        const presses = [became(0, ""), became(20, "pi-here: nobody"),
            became(21, "pi-here: a cloud machine"),
            became(23, "pi-here: nobody is at the keys"),
            became(69, "say-back: this machine's pi has no door for a press yet"),
            became(2, "pi-here: back takes nothing after it"), became(1, "Node.js v22"),
            AwayMark.pressed(-1, "", "", true)];
        Expect.same("a press the door answered, taking the mark off or refusing, is its "
            + "word for his keys too; one that found no door, one asked wrongly, a "
            + "program that failed and one a signal ended are no answer of the door's",
            presses.map(one => `${one.kind} | ${AwayKeys.answered(one)}`),
            ["back | true", "refused | true", "never | true", "refused | true",
                "refused | false", "fault | false", "fault | false", "fault | false"]);
        const standing = (still, marked) => AwayKeys.standing(still, marked);
        const here = { word: "here", since: came, stillFrom: said + 10 * minute };
        Expect.same("the coming back that stands over a mark is the one his keys are "
            + "here since, where that is after the mark, and none where they came "
            + "back before it or as it was said, are still, or a time is none",
            [standing(here, said), standing(here, came), standing(here, came + 1),
                standing({ word: "still", since: came }, said), standing(here, 0),
                standing(here, Number.NaN), standing(null, said),
                standing({ word: "here", since: Number.NaN }, said)],
            [came, 0, 0, 0, 0, 0, 0, 0]);
    }

    function cases() {
        awayKeys();
        leftAndAnswered();
    }
}
