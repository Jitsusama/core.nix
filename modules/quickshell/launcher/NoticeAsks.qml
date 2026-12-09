pragma ComponentBehavior: Bound
// The notices' asks of their daemon's search (PastNotices.qml's `search`
// and `awaits`): the answers kept, the asks out and how each stands, the
// daemon's refusing, and what each ask's ending says to the launcher,
// which PastNotices passes on as its own. Apart from the place's rows and
// their page, which change for other reasons: this is what a daemon slow,
// gone or refusing changes.
import qs
import Quickshell
import QtQuick
import KeyTimes
import "ActsSaid.js" as ActsSaid
import "Awaited.js" as Awaited

Scope {
    id: asks

    // The place's rows (ReadyRows): their link is the one asked, and
    // theirs are the placings an answer is kept by, how an ask stands
    // (`askStands`) and the refusing minute (`refusedLately`).
    required property var ready

    // What an ask's ending says, each as Provider's signal of that name,
    // which the place says in its turn.
    signal foundMore
    signal answerDropped(bool came)
    signal leftUnanswered

    // The daemon's answers to the last few searches, each with the place's
    // placings when it was asked, so one from before a change is asked
    // again, with the rows it found that the place doesn't serve and those
    // made of them; the words being asked, with theirs; and the words
    // searched last, the only ones an answer is worth searching again for
    // (`wanted`, set by every listing and every `awaits`, whether it asks
    // or a kept answer serves it).
    // The last few, so typing back over what was typed finds it at once.
    // `told` is the wanted words an ending has spoken for since a wait last
    // began (Awaited.js's endSays), or null. `marks` holds each ask's own
    // mark by its words, `{ at, again, placed }`: when it was asked, whether
    // it was an ask made again, and the placings it was asked at; and once
    // it's left, that its leaving was said (`leftSaid`).
    readonly property var answers: ({ kept: [], asking: Object.create(null), wanted: "",
        told: null, marks: Object.create(null) })
    readonly property int answersKept: 8

    // Whether the daemon said it can't search, said once in the journal with
    // its error, and asked again only a minute on, as ReadyRows' `searchless`
    // is: a daemon an old shell asked while a switch put a new one in its
    // place can search once it's back. Unsaid, a daemon refusing every
    // search left no line at all, its refusal ending a key's wait inside
    // the hold with nothing called late, and it was asked again at every
    // listing (a council, 2026-12-08). The minute, and what a stamp ahead
    // of the clock means, are ReadyRows' (`refusedLately`, read through
    // `ready`, which holds the minute's length too). `searchlessFrom`
    // is when the refusing began, a later refusal going on from it, or
    // nought with none standing: it stands through a hello till an answer
    // comes, as ReadyRows' does and for its reasons.
    property bool searchless: false
    property double searchlessAt: 0
    property double searchlessFrom: 0

    // How long the refusing has stood, in whole seconds, as the journal's
    // lines say it.
    function refusedFor() {
        return Math.max(0, Math.round((Date.now() - searchlessFrom) / 1000));
    }
    // The daemon answered a search, so the refusing has ended, whether or
    // not a hello had it asked: said in the journal once, as the refusing
    // was, with how long it stood, so its reader knows the refusing ended
    // and when (a council, 2026-12-09).
    function searchesAgain() {
        if (!searchless && searchlessFrom === 0)
            return;
        const stood = refusedFor();
        searchless = false;
        searchlessFrom = 0;
        console.warn("launcher: the notices daemon answered a search, "
            + `${stood} s after it first refused`);
    }
    // A daemon said hello, so it's asked again: one put in a refusing
    // daemon's place by a switch went unasked for the rest of the old one's
    // minute, the notices having nothing of their own to search with
    // meanwhile. The journal says that it's asked, and no more: whether it
    // can search is its answer's to say.
    Connections {
        target: asks.ready.link
        ignoreUnknownSignals: true

        function onTold(answer) {
            if (answer?.id !== "hello" || !asks.searchless)
                return;
            asks.searchless = false;
            console.warn("launcher: the notices daemon said hello and is asked again, "
                + `${asks.refusedFor()} s after it first refused`);
        }
    }

    // Asks the daemon what `asked` finds, unless it's being asked already,
    // and says whether an answer is coming: none is from a daemon that
    // can't search, till it's asked again. Named apart from Provider's
    // `ask` and `answered`, which are a URL's. An ask out is weighed as the
    // rows' are (ReadyRows' `askStands`): past its bound it's asked again
    // and said in the journal, and an ask made again that goes unanswered
    // too is left a minute from its making, no answer coming meanwhile.
    // Unweighed, words a live daemon never answered were never asked
    // again while the shell ran, nothing letting these asks go at a
    // closing, and each key typed back to them was held for an answer
    // that wasn't coming (a council, 2026-12-09).
    function searchAsked(asked) {
        const given = answers.marks[asked];
        const stands = !(asked in answers.asking) ? ""
            : given === undefined ? "out" : ready.askStands(given);
        // A wait on an ask already out is one no ending has spoken for yet.
        // Left as `told` stood, what the wanted words' earlier ending said
        // silenced this ask's own, come once typed back from it, and a key
        // listed without the notices kept its mark till the daemon next
        // answered anything, which was called late (a council, 2026-12-09).
        if (stands === "out")
            answers.told = null;
        // An ask left is given up on for its minute, and says so once, in
        // the journal and to the launcher, as one that never came: unsaid,
        // words unlisted for most of a minute had no line to say why, the
        // line before it saying they were asked again, and a key listed
        // without the notices kept its mark till the daemon next answered
        // anything, which was called late (a council, 2026-12-09). Said as
        // dropped, not as left unanswered, since no key is held for an ask
        // left and a dropped one touches none: this is said inside the
        // launcher's choosing of what to hold. Its giving up speaks for
        // the words, so no other ask's ending ends the same wait again.
        if (stands === "left" && !given.leftSaid) {
            given.leftSaid = true;
            answers.told = asked;
            console.warn("launcher: the notices' search went unanswered a second time, asked "
                + `${Math.round(KeyTimes.now() - given.at)} ms ago, and is left a minute `
                + "from then");
            asks.answerDropped(false);
        }
        if (stands === "out" || stands === "left")
            return stands === "out";
        const link = ready.link;
        if (!link || link.wire === null)
            return false;
        if (searchless && ready.refusedLately(searchlessAt))
            return false;
        if (stands === "again")
            console.warn("launcher: the notices' search went unanswered, asked "
                + `${Math.round(KeyTimes.now() - given.at)} ms ago, and is asked again`);
        const mark = { at: KeyTimes.now(), again: stands === "again", placed: ready.placings };
        answers.asking[asked] = mark.placed;
        answers.marks[asked] = mark;
        answers.told = null;
        link.find({ ask: "search", words: asked },
            answer => asks.searchAnswered(asked, answer, mark));
        return true;
    }

    // An answer is kept, and the launcher told it found more when it's for
    // what was searched last. One to words typed back from, with nothing
    // asked since, is kept too and said as dropped, so a key listed without
    // it waits on it no longer (Launcher.qml's answerDropped); one to words
    // typed over says nothing, the answer to what was asked after still to
    // come. One the daemon couldn't give is let go, to be asked again by the
    // next search, and said as left unanswered where it was for what was
    // searched last, or was typed back from with nothing asked since, so a
    // key held for it or listed without it waits on it no longer
    // (Launcher.qml's leftUnanswered): unsaid, the mark stood till the
    // daemon next answered anything, which was then called late. Which
    // ending says what, and that one wait is ended once, is Awaited.js's
    // endSays, where cases hold it. One the daemon refused, an answer that
    // came without what it found, is said in the journal the first time
    // (`searchless`); one that never came, the daemon gone, is the link's
    // to say. `mark` is the ask's own. Words asked again have two asks
    // out, the link holding each till it's answered: the answer to the
    // one before ends the wait where it came and was asked as the notices
    // are now, and is let go otherwise, unsaid, the newer ask's own still
    // to come; with the words answered already it's let go too, so one
    // wait is never ended twice.
    function searchAnswered(asked, answer, mark) {
        const came = Array.isArray(answer?.keys);
        if (mark !== undefined && answers.marks[asked] !== mark
            && !(asked in answers.asking && came && mark.placed === ready.placings))
            return;
        const at = mark?.placed ?? answers.asking[asked];
        delete answers.asking[asked];
        delete answers.marks[asked];
        if (came) {
            searchesAgain();
            answers.kept = answers.kept.filter(one => one.words !== asked)
                .concat([{ words: asked, keys: answer.keys, rows: answer.rows ?? {}, made: {},
                    found: answer.found ?? answer.keys.length, at: at }]).slice(-answersKept);
        } else if (answer !== null) {
            if (!searchless) {
                console.warn("launcher: the notices daemon can't search, asked again a minute "
                    + `on: ${ActsSaid.errorShown(answer.error ?? null, Options.reports)}`);
                if (searchlessFrom === 0)
                    searchlessFrom = Date.now();
            }
            searchless = true;
            searchlessAt = Date.now();
        }
        const ends = Awaited.endSays({ wanted: answers.wanted, asked,
            out: asksOut(), told: answers.told }, came);
        answers.told = ends.told;
        if (ends.says === "found")
            asks.foundMore();
        else if (ends.says === "dropped")
            asks.answerDropped(true);
        else if (ends.says === "left")
            asks.leftUnanswered();
    }
    // How many asks have an answer on its way still: those inside their
    // bound, and any with no mark. One past its bound is given up on, to
    // be asked again or left a minute, and nothing lets these asks go at
    // a closing: counted as out, one the daemon never answered silenced
    // every other ask's ending, typed back from, for as long as the
    // connection lived, each key listed without the notices keeping its
    // mark till the daemon next answered anything (a council, 2026-12-09).
    function asksOut() {
        return Object.keys(answers.asking).filter(words => {
            const mark = answers.marks[words];
            return mark === undefined || ready.askStands(mark) === "out";
        }).length;
    }
}
