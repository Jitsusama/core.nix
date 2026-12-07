// How the launcher reads what a program asks it with, run in Qt's own
// JavaScript engine, the one the shell runs it in. The
// `a-path-asked-is-read-at-once` check copies modules/open-with/Asked.js
// and tests/lib/Expect.js beside this file and runs
// `qml -platform offscreen asked.qml`. The chooser's own check
// (file-chooser.qml) starts in a folder said through it; these are its
// edges, which no folder there reaches: the root, nothing, slashes alone,
// a line's end, the longest path the kernel takes and one past it, a
// link's marks and escapes, and a run of two million slashes, read in a
// time its length alone sets.
import QtQuick
import "Asked.js" as Asked
import "Expect.js" as Expect

QtObject {
    // Each case holds, or the first that doesn't fails the test.
    Component.onCompleted: Expect.run(run)

    function run() {
        const same = Expect.same;
        same("a path is said with each run of slashes one and none ending it, the root kept",
            ["/srv/notes///", "/srv//notes", "//srv/notes", "///", "/", "", "/srv/a\n//"]
                .map(Asked.tidy),
            ["/srv/notes", "/srv/notes", "/srv/notes", "/", "/", "/", "/srv/a\n"]);
        const longest = `/${"a".repeat(4094)}`;
        same("the chooser could stand in a path from the root no longer than the kernel takes",
            ["/", "/srv/notes", longest, `${longest}a`, "", "srv", "~/srv", "file:///srv"]
                .map(Asked.stands),
            [true, true, true, false, false, false, false, false]);
        same("what's asked is named by its last part, its end's slashes left off",
            ["file:///home/skiff/godwit.txt", "/home/skiff/notes/", "godwit.txt", "/srv//"]
                .map(Asked.named),
            ["godwit.txt", "notes", "godwit.txt", "srv"]);
        same("a link is cut at its first ? or #, whatever follows, and its escapes read",
            ["https://example.org/a/b?c=d#e", "https://example.org/a%20b#c?d",
                "https://example.org/?q", "https://example.org/a?b\nc/d"].map(Asked.named),
            ["b", "a b", "example.org", "a"]);
        // As it was before this file: a mark in a plain path's name is
        // read as a link's, so the ask says less of the name than there
        // is; the file opened is the whole one either way.
        same("a plain path's ? or # is read as a link's mark", Asked.named("/srv/notes#2.txt"),
            "notes");
        same("a name whose escapes can't be read is said as it's written",
            Asked.named("/srv/100%"), "100%");
        same("what names nothing is said whole", ["", "///", "?x", "file://"].map(Asked.named),
            ["", "///", "?x", "file://"]);
        // Said first, so a pattern put back, which would outlast this
        // check, leaves the case's name as its last line.
        console.log("next: a run of two million slashes is read at once");
        const run = "/".repeat(2000000);
        const began = Date.now();
        same("a long run of slashes inside a path and ending it is one slash, or none",
            Asked.tidy(`/srv${run}notes${run}`), "/srv/notes");
        same("a path past the kernel's longest is no folder's, however it's made",
            Asked.stands(`/srv${run}`), false);
        same("what's asked is named past a long run inside it, ending it and before its mark",
            [`https://example.org${run}godwit.txt${run}?${run}`, `/srv${run}`, `${run}srv`]
                .map(Asked.named),
            ["godwit.txt", "srv", "srv"]);
        // Far past what a walk takes, far short of what a pattern tried
        // from each slash of the run does.
        const took = Date.now() - began;
        Expect.expect("the long runs are read at once", took < 5000, `they took ${took} ms`);
    }
}
