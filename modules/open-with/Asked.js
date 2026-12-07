// What a program asks the launcher with, read so its length is all it
// costs: the folder its chooser of files starts in (FileChooser.qml), a
// path typed there, and the name its ask what to open something with says
// (OpenWith.qml). Plain JavaScript apart from both, so its own check
// (a-path-asked-is-read-at-once, modules/quickshell/tests/asked.qml) holds
// its edges in Qt's engine. A program says the folder and the link, and a
// pattern anchored at an end is tried from every slash of a run inside a
// path, a time that grew with the square of the run, on the shell's
// thread: nothing here asks one.
.pragma library

// The longest path the kernel takes, its ending nul left out (PATH_MAX),
// counted here in characters, each a byte at the least.
const LONGEST = 4095;

// The most folders deep a program's path may be. The chooser makes a row
// and a reader for each folder on the way to the one it starts in, and
// each change in one has every row asked for again, so its work grows
// with the square of the depth: a path of one-letter folders as long as
// the kernel takes is 2047 deep. No folder a person keeps is near this.
const DEEPEST = 128;

// The names a path holds, the slashes between them left out.
function parts(path) {
    return path.split("/").filter(part => part !== "");
}

// Whether a path is from the root and no longer than the kernel takes,
// which no folder or file there is can be.
function fits(path) {
    return path.startsWith("/") && path.length <= LONGEST;
}

// Whether a program's word names a folder the chooser could stand in:
// one that fits, and no deeper than the chooser reads. The length is
// asked first, so the names of a longer one are never counted.
function stands(path) {
    return fits(path) && parts(path).length <= DEEPEST;
}

// A path from the root as the chooser says it: each run of slashes one,
// none ending it, the root for slashes alone. The folders on the way to
// one are said so (onTheWay), and the chooser knows the one it opened in
// by its path being the same.
function tidy(path) {
    return `/${parts(path).join("/")}`;
}

// The folder holding the file a program's path names, said tidy, where
// the chooser could stand in it; nothing where it couldn't. It's what
// comes before the path's last slash, as it was before this file, so a
// path a slash ends is held by the folder it names. The file's own name
// is no folder, so it isn't counted in how deep its folder is.
function holding(path) {
    if (!fits(path)) {
        return "";
    }
    const above = parts(path.slice(0, path.lastIndexOf("/")));
    return above.length <= DEEPEST ? `/${above.join("/")}` : "";
}

// A link or a path, said by what ends it, so the ask stays short: its
// last part before any ? or #, the slashes before that left off, a
// link's escapes read where they can be; the whole where nothing's left.
// Qt's engine takes no catch without a binding, so the error escapes
// that can't be read throw is named and left unread.
function named(what) {
    const whole = what.startsWith("file://") ? what.slice("file://".length) : what;
    const marks = [whole.indexOf("?"), whole.indexOf("#")].filter(at => at >= 0);
    let to = marks.length > 0 ? Math.min(...marks) : whole.length;
    while (to > 0 && whole.charAt(to - 1) === "/") {
        to -= 1;
    }
    const last = whole.slice(whole.lastIndexOf("/", to - 1) + 1, to);
    try {
        return decodeURIComponent(last) || what;
    } catch (_unread) {
        return last || what;
    }
}
