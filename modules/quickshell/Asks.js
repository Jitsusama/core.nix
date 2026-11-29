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

// Whether a frame dropped at `now` asks for another, for a line that heard
// what it shows at `heard`, both in KeyTimes.now()'s milliseconds.
function stillAsks(heard, now) {
    return now - heard < askingFor;
}
