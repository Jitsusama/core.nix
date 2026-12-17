// The to-dos sessions on other machines say, for WaitingOnYou.qml, so one
// raised on a cloud machine waits on Joel as one of this machine's does
// (Joel, 2026-12-10: "cloud machines and non cloud machines need to be
// treated the same"). Each function here is named and decides nothing
// yet, so tests/waiting-afar.qml fails by what it asserts of each rather
// than by a name that isn't there; the change after this one writes them.
.pragma library
.import "Waiting.js" as Waiting

const TO_DO = "to-do:";
const KEPT_FOR = 0;

function askOf(record, act) {
    return null;
}

function served(held) {
    return [];
}

function saying(item) {
    return { raised: null, steady: Waiting.said(item) };
}

function stands(word, item) {
    return false;
}

function worded(words, item, how, at) {
    return words;
}

function unworded(words, key) {
    return words;
}

function weighed(home, asked, afar, words) {
    return home;
}

function owed(words, afar, refused) {
    return [];
}

function tended(words, afar, whole, now) {
    return { words, back: [], left: [] };
}

function counted(afar, lists) {
    return { served: 0, now: 0, later: 0 };
}

function countedSaid(counts) {
    return "";
}

function firstSaid(hushed) {
    return "";
}

function gone(drawn, afar, words) {
    return [];
}

function drawnBy(lists) {
    return {};
}

function sayer(item) {
    return "";
}
