// How the launcher reads what a program asks it with, run in Qt's own
// JavaScript engine, the one the shell runs it in. The
// `a-path-asked-is-read-at-once` check copies modules/open-with/Asked.js
// and tests/lib/Expect.js beside this file and runs
// `qml -platform offscreen asked.qml`. The chooser's own check
// (file-chooser.qml) starts in a folder said through it; these are its
// edges, which no folder there reaches: the root, nothing, slashes alone,
// a line's end, the longest path the kernel takes and one past it, the
// deepest the chooser reads and one past it, a link's marks and escapes,
// and a run of two million slashes, read in a time its length alone sets.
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
        // Slashes make no folder, so a run of them is no deeper.
        const deepest = `/${"a/".repeat(128)}`;
        same("and no more folders deep than the chooser reads",
            [deepest, `${deepest}a`, `/${"/".repeat(4000)}a`].map(Asked.stands),
            [true, false, true]);
        // The file's own name is no folder: one in the deepest folder
        // the chooser reads is held there, one a folder deeper nowhere.
        // A path a slash ends names no file, and is held by its folder.
        same("the folder holding a file asked is said the same, where the chooser could stand",
            ["/srv/notes//a.md", "/a.md", "/", "", "a.md", `${deepest}a.md`, `${deepest}a/a.md`,
                `${longest}/a.md`, "/srv/notes/", "/srv//notes//"].map(Asked.holding),
            ["/srv/notes", "/", "/", "", "", Asked.tidy(deepest), "", "", "/srv/notes",
                "/srv/notes"]);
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
        // Each said first, so a pattern put back, which would outlast
        // the minute this check is given, leaves the case's name as its
        // last line. That minute is the bar: a shorter one counted here
        // could fail only on a busy builder.
        const slashes = "/".repeat(2000000);
        console.log("next: a run of two million slashes is said tidy at once");
        same("a long run of slashes inside a path and ending it is one slash, or none",
            Asked.tidy(`/srv${slashes}notes${slashes}`), "/srv/notes");
        console.log("next: a run of two million slashes is refused at once");
        same("a path past the kernel's longest is no folder's, nor holds a file, however it's made",
            [Asked.stands(`/srv${slashes}`), Asked.holding(`/srv${slashes}a.md`)], [false, ""]);
        console.log("next: what's past a run of two million slashes is named at once");
        same("what's asked is named past a long run inside it, ending it and before its mark",
            [`https://example.org${slashes}godwit.txt${slashes}?${slashes}`, `/srv${slashes}`,
                `${slashes}srv`].map(Asked.named),
            ["godwit.txt", "srv", "srv"]);
    }
}
