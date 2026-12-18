.pragma library

// A place the step shown is asked to watch in another's stead, as a lens
// of cells asked to keep or to order them otherwise (MyceliumPlaces'
// lensAsk), and how the launcher takes its source's next change: as the
// step turned to the place asked, drawn as that place has it, in its own
// order and with no row of the place before held still in it. Beside
// Steady.js, which holds a list still as it changes and is as long as a
// file here may be; tests/steady.qml holds both in Qt's own engine.
//
// The shell named the place itself, so nothing is guessed at and no time
// or key bounds it, as they bound a source catching up with an opening
// (Steady.making). The change is the launcher's own refresh for the key
// that asked: a place not yet answered leaves the step empty, and its
// answer then comes into an empty step, which Steady.kept lists as
// served, however late it is and whatever he pressed meanwhile. Bounded
// as a step's opening is, a key typed ahead of that refresh held the rows
// of the place before still, and the place asked lit them where they
// stood: a lens ordered anew in its old order, the row naming the new
// order under it (a council, 2026-12-18).

// The launcher's opening for `place`, the source whose step is asked. Its
// keys are none a prompt counts, so Steady.making never takes it for an
// opening of its own.
function opening(place) {
    return { keys: -1, at: null, place, drawn: null, asked: true };
}

// Whether the change of the source `name` is the place asked being made:
// its own source's alone, one that holds back while shut as Agents does
// (`catches`, Provider.qml's catchesUp), whatever the keys and the time.
function makes(opened, name, catches) {
    return opened !== null && opened.asked === true && catches === true && opened.place === name;
}

// The opening once the sources named `made` were made by it: none for a
// place asked whose source was, since its one making is done and the
// change after holds still as any does, and the opening as it was
// otherwise.
function spent(opened, made) {
    return opened !== null && opened.asked === true && made.includes(opened.place) ? null : opened;
}
