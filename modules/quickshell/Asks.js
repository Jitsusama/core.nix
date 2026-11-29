// How long a line that times its own frame (NoticeLine.qml, TalkLine.qml)
// asks niri again for one it dropped, worked out apart from the surfaces so
// tests/notice-line.qml can hold it in Qt's own engine.
.pragma library

// Niri drops every frame of a surface it isn't showing, as on a locked
// screen, and each drop asked for one more, so a line waiting on its frame
// there asked for frames as fast as niri dropped them for as long as it was
// locked. Ten seconds is the most the on-niri checks wait for a line to come
// up, and their builders draw a first frame in 1.3 to 2 s (2026-11-29), so a
// line niri means to show is shown well within it; past it, the line stops
// asking and its timing waits for whatever frame comes next.
const askingFor = 10000;

// Whether a frame dropped at `now` asks for another, for a line asking since
// `since` (askingSince), both in KeyTimes.now()'s milliseconds.
function stillAsks(since, now) {
    return now - since < askingFor;
}

// Since when a line is asking for a frame, as it hears something new at
// `now`, its `timing` the one waiting (null for none, else when it heard
// the last thing, `heard`, and since when it asks, `asking`): from the
// first thing of a stream heard with no frame of it shown, so a stream of
// notices on a locked screen asks for ten seconds in all rather than ten
// from the last. A frame shown ends the timing, and a stream ends with ten
// seconds heard of nothing, so the next thing heard asks afresh rather
// than being denied by a lock long over.
function askingSince(timing, now) {
    return timing === null || now - timing.heard >= askingFor ? now : timing.asking;
}
