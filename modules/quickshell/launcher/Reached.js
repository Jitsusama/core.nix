// Whether a walk the launcher was asked from outside got where it went, so
// a place a terminal's `launcher do` or the catalogue's run asks open is
// said opened only where it is (Launcher.qml's doneWalked and
// catalogueRunWalked). Apart from the launcher, so tests/catalogue.qml
// holds it in Qt's own engine; Catalogue.js, beside it, is full.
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

// What d weighs of an act before it asks once (Operators.js's asks), for a
// row's own Return's act: how it's put back, whether its source says it
// costs, what it leaves, and the command the row is named by, whose
// `costly` the key language says. A walk from outside offers what that
// asks before and never does it (Launcher.qml's onlyHis), beside what the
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
// language's), by what it ends, `how.off` saying it is :set's no form of
// an option whose off ends what it holds, and by `sure`, the mark of the
// row a step shows to ask him to be sure. Return there does it since
// stepping in was the asking, and a walk steps in for him; an ending act
// that says its undo is passed by d, since u puts it back, and a walk
// keeps nothing for u. A folder's Clear and a device's Disconnect It
// were each done from outside so (a council, 2026-12-14). An act the
// vocabulary names no command for is still weighed by its word alone.
function hisAlone(row, named, how) {
    const act = row?.returns ?? row;
    return Catalogue.disruptive(row) || asksSure(act, named)
        || Operators.asks(weighed(act, named.command), how.table)
        || Catalogue.endsSomething(act, named, how.off);
}

// Whether an act is the row a step shows to ask him to be sure: one
// marked `sure` that isn't a choice answering what was asked (the
// language's :answer). A choice is marked so too, since stepping into
// what asks was the asking, but its act refuses a walk in its own words,
// which say what works and open nothing on his screen: held his alone,
// a session's choice opened his launcher at any program's asking and
// told the walk only that it was ready (this change's gate, 2026-12-14).
function asksSure(act, named) {
    return act.sure === true && named.command !== "answer";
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
