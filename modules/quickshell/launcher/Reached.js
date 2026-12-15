// What the launcher holds of a walk asked from outside, a terminal's
// `launcher do` or the catalogue's run (Launcher.qml's doneWalked and
// catalogueRunWalked): whether it got where it went, so a place is said
// opened only where it is; which acts are his own Return's alone, so the
// catalogue's run never does one, and offers it only where he waits on
// Ask for it, and a terminal's do asks first; and who hears that an act
// did nothing, and what the walk is answered. Apart from the launcher, so
// tests/walked.qml holds it in Qt's own engine; Catalogue.js, beside it,
// is full.
.pragma library
.import "Catalogue.js" as Catalogue
.import "../Operators.js" as Operators

// Whether what's held (`held`, its steps' steady ids) ends on the place,
// all of `ids` deep. A place can refuse its step, as Passwords does while
// it's walked from outside, and a row can go between the ask and the
// walk, which stops it short (Y2YBTS, 2026-11-13).
function reached(held, ids) {
    return held.length === ids.length && held.every((step, at) => step === ids[at]);
}

// Whether an act offered for his own Return stands where the answer says
// it does: the walk got to its place (reached), and the row `under` his
// Return there, "" where none is selected, is the act's own, `spot`. A
// place reached whose rows lack it leaves another selected, or none,
// which the answer would have him press Return on; `spot` is never "",
// so none selected never passes for it.
function offeredAt(held, trail, under, spot) {
    return reached(held, trail) && under === spot;
}

// What d weighs of an act before it asks once (Operators.js's asks), for a
// row's own Return's act: how it's put back, whether its source says it
// costs, what it leaves, and the command the row is named by, whose
// `costly` the key language says. The catalogue's run never does what
// that asks before (Launcher.qml's onlyHis), beside what the
// catalogue guesses from the word a row shows (Catalogue.js's disruptive).
// Held by the word alone, an act a daemon served under another name than
// the vocabulary's, or a machine renamed, was done from outside with
// every check passing (a council, 2026-12-14).
function weighed(act, command) {
    return [{ undo: act.undo, costly: act.costly, leaves: act.leaves ?? "", command }];
}

// Whether a row is done only with his own Return, so the catalogue says
// so and neither walk from outside does it unasked (Launcher.qml's
// onlyHis): read of the act its Return does (`returns`), by the word the
// row shows, by what d would ask before under the command the act is
// `named` by (as Catalogue.js's named gives it, `how.table` the key
// language's), by what that command ends or starts (walkEnds), by its
// answering what was asked (the language's :answer), and by `sure`, the
// mark of the row a step shows to ask him to be sure, on the row or on
// Return's act. Return there does it since stepping in was the asking,
// and a walk steps in for him; an ending act that says its undo is
// passed by d, since u puts it back, and a walk keeps nothing for u. A
// folder's Clear and a device's Disconnect It were each done from outside
// so (a council, 2026-12-14). An act the vocabulary names no command for
// is named by its verb's first word, and weighed by that.
//
// One act is left to run though every ground holds: one whose maker
// marks it `refusesWalks`, since it refuses a walk in its own words,
// which say what works and open nothing on his screen, as a session's
// choice does and a yes to a secret ask. The mark is read of Return's
// act and never of the row holding it, and before every other ground.
// It is set where the shell makes the act (Now.qml's choices, and
// ReadyRows.qml at its place's word), and a daemon's row is made field
// by field there, so none served carries it. Held by the command's name
// instead, as :answer, whatever else was named so was done from outside
// (a council, 2026-12-14).
function hisAlone(row, named, how) {
    const act = row?.returns ?? row;
    if (act?.refusesWalks === true) {
        return false;
    }
    return Catalogue.disruptive(row) || row?.sure === true || act.sure === true
        || named.command === "answer"
        || Operators.asks(weighed(act, named.command), how.table)
        || walkEnds(act, named, how.off);
}

// Whether an act, done by a walk, ends or starts something: as the key
// language flags the command it is `named` by, `off` saying it is :set's
// no form of an option whose off ends what it holds, and, where the
// language names no command for it, as its words mark it an ending
// (Catalogue.js's ends). Wider than what no Return runs (Catalogue.js's
// endsSomething), which passes an act asking its words first and a thing
// holding acts of its own, since Return on either only asks or steps in:
// a walk gives the words and does the act in one ask, so a reply was sent
// from outside, and a thing's own Return act was done (a council,
// 2026-12-14). One gone, a figure, or one someone else holds ends
// nothing, as for Return.
function walkEnds(act, named, off) {
    if (!act || act.gone || act.figure === true || !!act.heldBy) {
        return false;
    }
    if (named.flags !== undefined) {
        return named.flags.ends === true || named.flags.starts === true || off;
    }
    return Catalogue.ends(act) || off;
}

// Why an act walked from outside wasn't done, from what the launcher was
// told not done while it ran (`told`, each in the daemon's or the
// launcher's words, one told late as ""), or "" where nothing refused it.
// A yes to a secret ask walked so is withheld rather than sent
// (ReadyRows.qml's withheld), yet both walks answered it done, so the
// agent that asked waited until its ask timed out (5GLTPH, 2026-11-16).
function refused(told) {
    return told.find(why => why !== "") ?? "";
}

// What a walk is answered of an act offered for his own Return, `said`
// its path's names: that it is ready for it, and, where the act `takes`
// words, that Return asks him for them, since Return on such a row only
// asks; and where the walk `gave` words, that they were not kept, so no
// asker reads a reply it drafted as waiting on one key (a council,
// 2026-12-14).
function offeredSaid(said, takes, gave) {
    return `${said}, ready for Return${takes ? ", which asks him for its words" : ""}`
        + (gave ? "; the words given were not kept" : "");
}

// What a walk is answered of an act not offered because no question of
// his to Ask waits on it (awaited) or, `gone`, he has gone on from the
// one that does (stoodOnAsked): shut, an offer opened his launcher by
// itself on a row a program chose, and over one he was in it took his
// place and stood under a Return he meant for another row (three
// councils, 2026-12-14). Each ground has its own words: the one that
// meets the second is Ask's own tool, which passes them on to him, and
// told he doesn't wait on Ask while he does it passed on a cause untrue
// of him (a council, 2026-12-14). Either ends, after a middle dot, by
// the call that works, as every refusal of a walk does: a terminal's do,
// which asks whoever types there before such an act and does it once
// sure, so neither half says his Return alone does it or that he is the
// one asked (HBZALA, 2026-12-14).
function offeredUnasked(said, gone) {
    const why = gone === true
        ? "a run offers it only on the question he put to Ask, and he has gone on from it,"
        : "a run never does it, and offers it only where he waits on Ask for it,";
    return `${said}: ${why} so it wasn't offered`
        + " \u00b7 from a terminal, `launcher do` asks before it";
}

// Whether Ask, at this `stage` of its question (launcher/Ask.qml), is
// asked and not yet answered: the only time a walk's offer comes, over
// the launcher he asked in, since Ask's own tool makes the walk he asked
// for. The stage says a question waits, not who walks, so any program's
// walk is offered then, and it stands until the question settles or the
// launcher shuts; where he has gone since is stoodOnAsked's to say.
function awaited(stage) {
    return stage === "asking" || stage === "answering";
}

// Whether he still stands on the question he `posed` to Ask: at home,
// `deep` no steps in, the line's `typed` still the question as he put
// it, which Ask keeps trimmed, and Ask's reply to it the row under his
// Return (`onReply`). Gone from it, by a letter more or a step into
// anything, an offer took his place while the question he had left
// still answered; read of the line and the steps alone, it still did
// once he had moved to another row his words found, since moving the
// selection changes neither (two councils, 2026-12-14). The steps are
// asked though no reply of Ask's is known to stand a step in: what
// answers there is each place's to say, and this rule isn't. His talk
// line up over the launcher (`talking`) has his keys, so he stands on
// nothing under it; a caller that doesn't say is taken as talking.
// The terms come named, as heard's do, so a call can't hand one in
// another's place.
function stoodOnAsked(stood) {
    return stood.deep === 0 && stood.posed !== "" && stood.typed.trim() === stood.posed
        && stood.onReply === true && stood.talking === false;
}

// Whether Ask's reply is the row under his Return: the `answer` that
// stands is the one `ask` made and no other source's, and the row
// `selected` is one Ask itself answered, by the asker the row names
// (Launcher.qml's answered) and not by the mark every answered row
// bears, which a place's answer listed beside Ask's would bear too.
// The line's head is never Ask's: its reply always has parts
// (launcher/Ask.qml's rows), so it stands as a row. The Ask is asked
// for first: with none found, an asker no answer or row names and an
// absent Ask are equal to ===, and the comparison alone would call
// such a row Ask's. An absent answer or row is no reply, said and not
// thrown. Read here and not in the launcher so each term has a case:
// there, a fault of any one left every check green.
function onAsksReply(answer, ask, selected) {
    return ask !== null && ask !== undefined && answer?.asker === ask
        && selected?.answered === true && selected.asker === ask;
}

// Who hears that an act did nothing, as the launcher `stands`, in its
// one order, since a walk is asked before what is up (Launcher.qml's
// hearsNothing; Y2YBTS, 2026-12-10 [1c1cdd1f]): an act asked from
// outside (`walking`) has its walk told, whatever is up ("walk"), which
// only the journal hears where its walk answered before it ran (`late`)
// and nobody where there is no word to tell it ("unworded"), since a
// walk told nothing reads as done; a launcher `open` or still `opening`
// stays ("stayed"), but one up that isn't his yet (`linked`: opened
// from outside, as a link opens it, no key of his taken since) is left
// as it stands, the word waiting as over his talk line, since a word
// taking the place of what its foot says of the link is one more
// thing a link's timing could make him read past (Y2YBTS's ruling,
// 2026-12-10 [fe2dd214]); over his `talk` line alone the word waits
// for his next opening ("waits"); shut, the launcher opens to say it
// ("opened"). Gives who (`by`) and the `word` a walk is told: `why`
// it did nothing, or `what` it was where no why is said, as words
// edited so might leave it, so every caller tells a walk the same.
function heard(stands) {
    const word = [stands.why, stands.what]
        .find(said => typeof said === "string" && said !== "") ?? "";
    return { by: hearer(stands, word !== ""), word };
}

// Who hears, as heard says it, `worded` where there is a word to tell.
function hearer(stands, worded) {
    if (stands.walking) {
        if (!worded) {
            return "unworded";
        }
        return stands.late ? "late" : "walk";
    }
    if (stands.open || stands.opening) {
        return stands.linked ? "waits" : "stayed";
    }
    return stands.talk ? "waits" : "opened";
}

// Where the word of an act that did nothing is said to him, by who
// hears it (heard's `by`): "open" as the launcher is or comes open,
// where it stayed or opens to say it; "next" at the next opening a key
// of his makes, where it waits, an opening a link makes leaving it
// kept (Y2YBTS's ruling, 2026-12-10 [0410d3a1]); and "" nowhere, where a walk was told or there was
// no word, since a program's act is no press of his and his foot stays
// as it was whether or not he has the launcher up (the same ruling).
function saidAt(by) {
    if (by === "stayed" || by === "opened") {
        return "open";
    }
    return by === "waits" ? "next" : "";
}

// What `launcher do` is answered for an act walked in `names`, from why it
// was refused (`refused`): done; unavailable where its daemon had no
// answer to give, `noAnswer` in the launcher's words, so the terminal
// exits 69, saying to see where it stands before asking again, since an
// ask sent and never answered may have been done; else refused, 77.
function answered(why, names, noAnswer) {
    if (why === "") {
        return { done: true, in: names };
    }
    return why === noAnswer ? { unavailable: why, in: names } : { refused: why, in: names };
}
