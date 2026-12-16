// How the field's path gives way where it doesn't fit its line
// (Prompt.qml): at whole names, a folder's path first, then the steps
// between the first and the last, then the first, so no name is ever cut
// to a piece. It stands apart from Reading.js, whose ways of saying a
// folder's path and of cutting at a whole word it uses, since that file
// is as long as a file may be. Tested as it is by tests/reading.qml.
.pragma library
.import "Reading.js" as Reading

// Every text crumbs and crumbsLeast may measure for `steps`, so each can
// be measured as it's drawn: each step's ways of giving way, the mark, and
// the first step in fewer words.
function crumbTexts(steps) {
    const texts = [Reading.FOLDED];
    for (const [at, step] of steps.entries()) {
        texts.push(...step.yields
            ? Reading.pathTries(step.text, at === steps.length - 1) : [step.text]);
    }
    if (steps.length > 1) {
        texts.push(...Reading.wordCuts(steps[0].text));
    }
    return Array.from(new Set(texts));
}

// The field's path, its steps given way at whole names so it fits `room`
// with `between` beside each step after the first, never a piece of a
// name (VKCF3Z, 2026-11-05: "~\u2026e"). A folder's path, a step that
// `yields`, gives way first, a folder at a time; then the steps between
// the first and the last fold into one mark, those nearest the first
// going first; then the first says fewer words, or joins the mark. The
// last, where Joel is, is said whole, or a folder's path there down to
// its last folder. A step that `keeps` never folds, as the category a
// thing is filed in doesn't: the path is cut from its root first, then
// the last name from its end where it's drawn (E6N55C's brief,
// 2026-12-15: "never the category or the count"). Gives what each drawn
// step `said`, and whether each step is said `whole`.
function crumbs(steps, room, width, between) {
    if (steps.length === 0) {
        return { said: [], whole: [] };
    }
    const wide = said => said.reduce((sum, text) => sum + width(text), 0)
        + Math.max(0, said.length - 1) * between;
    const ways = steps.map((step, at) => (step.yields
        ? Reading.pathWays(step.text, width, at === steps.length - 1) : [step.text]));
    const deepest = Math.max(...ways.map(way => way.length));
    // Each step as it reads at `depth`, then with `folded` steps after the
    // first folded into one mark, merged with a mark beside it.
    const read = (depth, folded, first) => {
        const texts = ways.map(way => way[Math.min(depth, way.length - 1)]);
        if (first !== undefined) {
            texts[0] = first;
        }
        const said = [];
        const whole = [];
        texts.forEach((text, at) => {
            const fold = text === Reading.FOLDED || (at > 0 && at <= folded
                && at < texts.length - 1 && steps[at].keeps !== true);
            whole.push(!fold && text === steps[at].text);
            if (!(fold && said[said.length - 1] === Reading.FOLDED)) {
                said.push(fold ? Reading.FOLDED : text);
            }
        });
        return { said, whole };
    };
    for (let depth = 0; depth < deepest; depth += 1) {
        const tried = read(depth, 0);
        if (wide(tried.said) <= room) {
            return tried;
        }
    }
    const least = deepest - 1;
    for (let folded = 1; folded < steps.length - 1; folded += 1) {
        const tried = read(least, folded);
        if (wide(tried.said) <= room) {
            return tried;
        }
    }
    // The first step in fewer words, in the room the rest leave it.
    const rest = read(least, steps.length - 2, "");
    const others = rest.said.slice(1);
    const left = room - wide(others) - (others.length > 0 ? between : 0);
    const fewer = steps.length > 1
        ? Reading.wholeWords(steps[0].text, left, width) : steps[0].text;
    return read(least, steps.length - 2, fewer === "" ? Reading.FOLDED : fewer);
}

// How wide the path is at the least it says before its first step gives
// way: every step at its least, and the steps between the first and the
// last folded into one mark, but for one that `keeps`, whole with a mark
// for those either side of it. The ask and where Joel is stay whole down
// to this, and what's typed scrolls in what's left (VKCF3Z, 2026-11-06).
function crumbsLeast(steps, width, between) {
    if (steps.length === 0) {
        return 0;
    }
    const least = (step, at) => (step.yields
        ? Reading.pathWays(step.text, width, at === steps.length - 1).pop() : step.text);
    const said = [least(steps[0], 0)];
    let marked = false;
    for (const step of steps.slice(1, -1)) {
        if (step.keeps === true || !marked) {
            said.push(step.keeps === true ? step.text : Reading.FOLDED);
        }
        marked = step.keeps !== true;
    }
    if (steps.length > 1) {
        said.push(least(steps[steps.length - 1], steps.length - 1));
    }
    return said.reduce((sum, text) => sum + width(text), 0) + (said.length - 1) * between;
}
