// A put-off on a to-do a session on another machine says, taken back by
// Joel, for WaitingOnYou.qml beside WaitingAfar.js, whose words of his
// these weigh. A put-off he takes back leaves his words at that press,
// and a word that he took it back ("back") stands in its place only
// until the daemon's record bears it out: the daemon is asked with the
// ask its record gives for that (`back`, modules/to-do's acts/back.rs;
// `owed`), and the word goes once the record says no put-off
// (`unbacked`). Under such a word the to-do waits on him as the daemon
// would tell it with no put-off (WaitingAfar.js's weighed), and it is no
// word a row stands under (`rowWords`).
//
// Kept apart from WaitingAfar.js, which holds as many lines as a file
// may, and from Quickshell's types, so the `needs-you-is-true` check
// runs it in Qt's own engine (tests/waiting-afar.qml).
.pragma library
.import "WaitingAfar.js" as Afar

// The ask that takes his put-off on the to-do under `key` back, as the
// daemon laid it on that to-do's record (`held`, the daemon's records by
// their keys), or null where the record gives none: it gives one only
// while a put-off of his stands on it.
function askOf(held, key) {
    return held?.[`to-do:${key}`]?.back?.ask ?? null;
}

// Each taking back of his the daemon's record doesn't bear out yet, to
// ask it for, as WaitingAfar.js's owed gives his other words: the ask
// its record gives (`askOf`), owed while the record says the put-off
// still. None for a record that is another saying, that gives no such
// ask, or whose ask the daemon refused as it stands (`refused`, by key,
// the `said` of the ask refused).
function owed(words, afar, refused, held) {
    const asks = [];
    for (const item of afar) {
        const word = words[item.far.key];
        const ask = askOf(held, item.far.key);
        if (word?.how !== "back" || !item.far.putOff || !Afar.stands(word, item)
            || ask === null || refused[item.far.key] === ask.said) {
            continue;
        }
        asks.push({ key: item.far.key, how: "back", ask, at: word.at, item });
    }
    return asks;
}

// His words without each taking back that is his word no longer: one
// whose record the daemon tells with no put-off, which bears it out, or
// in another saying, which no word of his stands on. One whose record
// isn't told is kept, to be asked for once it is. `words` itself where
// none goes.
function unbacked(words, afar) {
    const spent = afar.filter(item => words[item.far.key]?.how === "back"
        && !(item.far.putOff && Afar.stands(words[item.far.key], item)));
    return spent.reduce((next, item) => Afar.unworded(next, item.far.key), words);
}

// Those of `reworded` (WaitingAfar.js's) whose word a row stands under:
// a put-off taken back is none, so it is none of them.
function rowWords(reworded) {
    return reworded.filter(one => one.how !== "back");
}
