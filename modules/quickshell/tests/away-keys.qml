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
        // A clock set back leaves the minutes kept reading nearer than
        // they were: eight minutes of his keys, the clock set back seven,
        // and one touch eight minutes after he left followed them as
        // the tenth minute (a council, 2026-12-14). So the tally is
        // dropped whole whenever the clock reads behind the last time it
        // was read at, by a millisecond as by an hour. A time that is
        // none drops it too: kept through one, as it was, the guard that
        // decides whether a tally stands was the one of this file that
        // didn't default shut (a council, 2026-12-14). One that is null
        // is held apart, since it compares as no time at all would not:
        // as 0, which every clock reads on from.
        const kept = keyedAgo(came, hour);
        Expect.same("a tally is kept while the clock reads on from the last time it was "
            + "read at, or the same, and is none once it reads behind it, or where "
            + "either time is none",
            [AwayKeys.clocked(kept, hour, hour + 1), AwayKeys.clocked(kept, hour, hour),
                AwayKeys.clocked(kept, 0, hour), AwayKeys.clocked(kept, hour, hour - 1),
                AwayKeys.clocked(kept, hour, hour - 60 * minute),
                AwayKeys.clocked(null, hour, hour + 1),
                AwayKeys.clocked(kept, hour, Number.NaN),
                AwayKeys.clocked(kept, Number.NaN, hour),
                AwayKeys.clocked(kept, undefined, hour),
                AwayKeys.clocked(kept, null, hour)],
            [kept, kept, kept, null, null, null, null, null, null, null]);
        // A tally dropped so was told to nobody, so a mark that stood
        // longer had no line saying why, where every other place his
        // keys are held back writes one (a council, 2026-12-14). Only
        // a tally that holds minutes is told of. The line promises no
        // count of minutes: it said five more were waited for, where a
        // clock set back an hour holds his keys off about an hour, the
        // coming back's own time staying under the old reading (a
        // council, 2026-12-14). A last reading that is words is held
        // apart: the two that are no number compare as behind nothing
        // whatever guards them, so no case told the guard from none.
        const behind = "launcher: the clock reads behind where it was last read, so the "
            + "minutes his keys were heard in count for nothing and are asked for anew, "
            + "the longer the further it was set back: Say You're Back takes the mark off";
        Expect.same("the journal is told where a tally that holds minutes is dropped for a "
            + "clock read behind, ending on what takes the mark off, and nothing where "
            + "the clock reads on, where either time is none and so reads behind "
            + "nothing, where no tally stands or where it holds no minute",
            [AwayKeys.behind(kept, hour, hour - 1), AwayKeys.behind(kept, hour, hour),
                AwayKeys.behind(kept, hour, Number.NaN), AwayKeys.behind(kept, hour, null),
                AwayKeys.behind(kept, undefined, hour), AwayKeys.behind(null, hour, hour - 1),
                AwayKeys.behind({ since: came, keyed: [] }, hour, hour - 1),
                AwayKeys.behind({ since: came }, hour, hour - 1),
                AwayKeys.behind(kept, String(hour), hour - 1)],
            [behind, "", "", "", "", "", "", "", ""]);
        // A drop told after it happened says so: in the words of one
        // seen now, the journal dated the clock's step to a moment it
        // read on (a council, 2026-12-14).
        const before = "launcher: the clock read behind where it was last read, some time "
            + "before this line, so the minutes his keys were heard in count for nothing "
            + "and are asked for anew, the longer the further it was set back: Say You're "
            + "Back takes the mark off";
        Expect.same("a drop the piece tells as it happens is said as one read now, and "
            + "one told after it in words that say the clock read behind before the line",
            [AwayKeys.behindSaid(false), AwayKeys.behindSaid(true)], [behind, before]);
        // The line is for a tally that could have said him back: of the
        // coming back that stands, which came after the mark. Told of
        // any tally that held a minute, it said minutes were asked for
        // anew where keys in use from before the mark, or those of an
        // older coming back, were never going to count (a council,
        // 2026-12-14).
        const counting = (tally, still, marked) => AwayKeys.counting(tally, still, marked);
        Expect.same("a tally counts for the coming back that stands, where it is of that "
            + "one and that one came after the mark, and for none where it is of "
            + "another, where his keys came back before the mark or as it was said, "
            + "where they are still, where the mark bears no time or one that is none, "
            + "or where no tally or no word of his keys stands",
            [counting(kept, here, said), counting(keyedAgo(came - minute, hour), here, said),
                counting(kept, here, came + 1), counting(kept, here, came),
                counting(kept, { word: "still", since: came }, said), counting(kept, here, 0),
                counting(kept, here, Number.NaN), counting(null, here, said),
                counting(kept, null, said)],
            [came, 0, 0, 0, 0, 0, 0, 0, 0]);
        // A start that found no line kept is a coming back only ten
        // minutes or more after the mark (`back`). Read by `back`
        // alone, the line was written for a start sooner than that,
        // whose minutes never count (a council, 2026-12-14).
        const early = said + 5 * minute;
        const late = said + 10 * minute;
        Expect.same("a tally counts for a start that found no line kept only where the "
            + "start came ten minutes or more after the mark, as his keys say him back "
            + "by one",
            [counting(keyedAgo(early, hour), started(early), said),
                counting(keyedAgo(late, hour), started(late), said)], [0, late]);
        // And only while his keys may yet ask the door for it: one the
        // door answered waits on no minutes of theirs. One asked for
        // before it is another's answer: read as "none asked for yet",
        // the line was withheld from his first ask on, and every case
        // passed (a council, 2026-12-14).
        Expect.same("his keys may yet ask the door for a coming back not asked for, "
            + "whether none was or another before it, or for one left to ask again, "
            + "and no more for one the door answered, or for none",
            [AwayKeys.yet(came, 0, 0), AwayKeys.yet(came, came, hour),
                AwayKeys.yet(came, came - minute, 0), AwayKeys.yet(came, came, 0),
                AwayKeys.yet(0, came, hour)],
            [true, true, true, false, false]);
        // A drop judged only as it happened went untold where his keys
        // came to wait afterwards: their own ask in flight that then
        // failed, or a door found a moment later (a council,
        // 2026-12-14). So one not told is owed while either may yet
        // turn into a wait, told once it has, and let go once the door
        // answered or another coming back stands. A press in flight is
        // an ask too: may, yet and asking all hold under one, and told
        // then, the line named a wait the door's answer ended before
        // it began. And the door's answer lets a drop go whether or
        // not his keys may ask: said back, they may not (a later
        // council, that day).
        const stood = (may, yet, asking) => ({ may, yet, asking });
        const settled = (owed, since, at) => AwayKeys.settled(owed, since, at);
        Expect.same("minutes dropped are told where his keys may yet ask the door for "
            + "that coming back and nothing is asked; stay owed while their own ask or "
            + "a press is in flight, whether or not the door may be asked, or while it "
            + "may not be; and are owed no more once the door answered, whether or not "
            + "his keys may ask it, once another coming back or none stands, or where "
            + "none were dropped",
            [settled(came, came, stood(true, true, false)),
                settled(came, came, stood(true, false, true)),
                settled(came, came, stood(true, true, true)),
                settled(came, came, stood(false, true, true)),
                settled(came, came, stood(false, true, false)),
                settled(came, came, stood(false, false, true)),
                settled(came, came, stood(true, false, false)),
                settled(came, came, stood(false, false, false)),
                settled(came, came + minute, stood(true, true, false)),
                settled(came, 0, stood(true, true, false)),
                settled(0, came, stood(true, true, false))],
            [{ owed: 0, tell: true }, { owed: came, tell: false },
                { owed: came, tell: false }, { owed: came, tell: false },
                { owed: came, tell: false }, { owed: came, tell: false },
                { owed: 0, tell: false }, { owed: 0, tell: false },
                { owed: 0, tell: false }, { owed: 0, tell: false },
                { owed: 0, tell: false }]);
        // The line is said once for a drop, not once for a coming back:
        // kept for good, the coming back it was told of withheld it at
        // every later clock set back, all day (a council, 2026-12-14).
        // Hands, not a count: read as five keyed minutes in the tally,
        // five stray touches over ten minutes let it go, and so did
        // five that ended minutes ago (a later council, that day).
        const short = keyedAgo(came, hour, [3, 2, 1, 0]);
        Expect.same("the coming back a drop was told of is let go once its tally is hands "
            + "at the keys again, and kept through a tally of another coming back, one "
            + "short of five minutes that follow one another, five that don't follow "
            + "one another, five that ended two minutes ago, and none; none is none",
            [AwayKeys.latched(came, kept, hour), AwayKeys.latched(came, short, hour),
                AwayKeys.latched(came, keyedAgo(came - minute, hour), hour),
                AwayKeys.latched(came, keyedAgo(came, hour, [9, 7, 5, 2, 0]), hour),
                AwayKeys.latched(came, keyedAgo(came, hour, [6, 5, 4, 3, 2]), hour),
                AwayKeys.latched(came, null, hour), AwayKeys.latched(0, kept, hour)],
            [0, came, came, came, came, came, 0]);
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
            ["false | launcher: said back by keys in use ten minutes: marked here",
                "false | launcher: said back by keys in use ten minutes: it said no line",
                `true | ${ended} 20: nobody is there`, `true | ${ended} 9 by a fault: x`]);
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
            [`launcher: said back by keys in use ten minutes ${noted}: marked here`,
                `${ended} 20 ${noted}: nobody is there`,
                `${ended} 1 by a fault ${noted}: ${bare} | Node.js v22`,
                `launcher: said back by keys in use ten minutes ${noted}: marked here`,
                `launcher: said back by keys in use ten minutes ${noted}: marked here`,
                `launcher: said back by keys in use ten minutes ${noted}: marked here`,
                "launcher: said back by keys in use ten minutes: marked here",
                "launcher: said back by keys in use ten minutes: marked here",
                "launcher: said back by keys in use ten minutes: marked here",
                "launcher: said back by keys in use ten minutes: marked here",
                "launcher: said back by keys in use ten minutes: marked here"]);
    }

    // What a tick's time is weighed as, which press ends his keys'
    // asking, which coming back it ends it for, and what a clock set
    // back makes of the time they were left to: each stood in the
    // piece or nowhere, where a tick handled before its minute missed
    // the ask it was left to, a press asked wrongly ended a retry the
    // words said it left, a press before his keys' first ask ended
    // nothing, and a clock set back left the retry under its old
    // reading (a council, 2026-12-14).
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
        const releft = (again, tries, last, now) => AwayKeys.releft(again, tries, last, now);
        Expect.same("a clock read behind leaves a coming back left to ask again as long "
            + "again from its new reading, by the count of asks that failed, where "
            + "that is sooner than it was left, and as it was where the clock went "
            + "back by less than the time left, a second or a millisecond, though "
            + "forty seconds back across a minute's half is a minute sooner; one read "
            + "on or at the same time, a coming back left to nothing, and a time that "
            + "is none change nothing",
            [releft(at + minute, 1, at + 30, at - 10 * minute + 5) - at,
                releft(at + 4 * minute, 3, at + 30, at - 10 * minute + 5) - at,
                releft(at + minute, 1, at + 50000, at + 49000) - at,
                releft(at + minute, 3, at, at - 1) - at,
                releft(at + 4 * minute, 3, at + 30, at - 40000) - at,
                releft(at + minute, 1, at, at + 5) - at,
                releft(at + 4 * minute, 1, at, at) - at,
                releft(0, 1, at + 30, at - 10 * minute),
                releft(at + minute, 1, at, Number.NaN) - at,
                releft(at + minute, 1, Number.NaN, at - minute) - at],
            [-9 * minute, -6 * minute, minute, minute, 3 * minute, minute, 4 * minute, 0,
                minute, minute]);
    }

    function cases() {
        awayKeys();
        leftAndAnswered();
    }
}
