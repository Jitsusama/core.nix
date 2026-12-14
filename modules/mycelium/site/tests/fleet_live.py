"""What the map's live test reads of the page drawn from a fleet, and what each reading holds.

A realm of a few short names hides what a long one shows: on a real fleet the list's names
wrapped to four lines in a narrow column, an opened cell's name ran out of its outline
while its rows wrapped beside a sliver, and what a cell asked of him was the smallest words
of its row, under ties, a folder and turns set as large as its title. These read the page as
it is laid out, each thing's box, how many lines its words take, whether the page cut them
and what they are set in, and say in words where that isn't what the page is held to: a row
one line, a thing cut by the layout and whole one step in, an opened cell that leads with
its name, what it asks and its ways out, and an outline whose parts stand clear of each
other, of its own edge and of the foot. What an opened cell leads with and says aside is
held by led_live.py, beside this, on what is read here. Nothing asks for a class to prove a
thing: a class only finds what is measured, and an ink is held against the theme's own
word for it.

Each `..._faults` answers what is wrong, a line each, and nothing where all holds, so a case
fails saying every fault at once. They read plain values and import no browser, so they can
be tried on a reading taken any way.
"""

from itertools import pairwise
from typing import Any

type Box = list[float]
# A reading as the page answers one: plain values, in no shape a checker knows.
type Reading = dict[str, Any]

# What every reading here is made with: how many lines a thing's words take, counted by
# where they are drawn, whether its box cuts them at a side or at its foot, its box, and
# its words. STILLED waits out whatever still moves, as a row's block growing.
READS = """
  const linesOf = (each) => {
    if (each === null) {
      return 0;
    }
    // Where each run of its words is drawn: its words may be parts of their own, whose
    // boxes are no lines. A line the thing's own box cuts away, as past a cap of two lines,
    // is no line of it.
    const range = document.createRange();
    const own = each.getBoundingClientRect();
    const walk = document.createTreeWalker(each, NodeFilter.SHOW_TEXT);
    const drawn = [];
    for (let text = walk.nextNode(); text !== null; text = walk.nextNode()) {
      range.selectNodeContents(text);
      drawn.push(...[...range.getClientRects()].filter((box) =>
        box.width > 0 && box.height > 0 && box.top + box.height / 2 < own.bottom + 1));
    }
    const lines = [];
    for (const box of drawn.sort((one, other) => one.top - other.top)) {
      const last = lines.at(-1);
      if (last === undefined || box.top + box.height / 2 > last) {
        lines.push(box.bottom);
      } else {
        lines[lines.length - 1] = Math.max(last, box.bottom);
      }
    }
    return lines.length;
  };
  // Words kept to two lines are a part of their own inside what says them (rows.ts).
  const linedOf = (each) => each?.querySelector(":scope > .wrap") ?? each;
  const cutOf = (each) => each !== null && each.scrollWidth > each.clientWidth + 1;
  const clampedOf = (each) =>
    each !== null && linedOf(each).scrollHeight > linedOf(each).clientHeight + 1;
  const boxOf = (each) => {
    const box = each.getBoundingClientRect();
    return [box.left, box.top, box.right, box.bottom].map((side) => Math.round(side * 10) / 10);
  };
  const wordsOf = (each) => (each?.textContent ?? "").replace(/\\s+/g, " ").trim();
  // Whether the first and the last character of a thing's words are drawn inside its box:
  // its words may be parts of their own, so they are the first and the last of all it holds.
  const endsOf = (each) => {
    const walk = document.createTreeWalker(each, NodeFilter.SHOW_TEXT);
    const texts = [];
    for (let text = walk.nextNode(); text !== null; text = walk.nextNode()) {
      if (text.length > 0) {
        texts.push(text);
      }
    }
    if (texts.length === 0) {
      return [true, true];
    }
    const edge = each.getBoundingClientRect();
    const range = document.createRange();
    const inside = (text, from) => {
      range.setStart(text, from);
      range.setEnd(text, from + 1);
      const box = range.getBoundingClientRect();
      return box.left >= edge.left - 1 && box.right <= edge.right + 1;
    };
    return [inside(texts[0], 0), inside(texts.at(-1), texts.at(-1).length - 1)];
  };
  // What the page reads in: the reading size and the small step in px, the weight its words
  // are set in, and the mono's own family, each read off a thing set in the theme's own word.
  const setOf = () => {
    const probe = document.createElement("i");
    document.body.append(probe);
    const read = (style, what) => {
      probe.style.cssText = style;
      return getComputedStyle(probe)[what];
    };
    const set = {
      body: Number.parseFloat(read("font-size: var(--step-body)", "fontSize")),
      small: Number.parseFloat(read("font-size: var(--step-small)", "fontSize")),
      large: Number.parseFloat(read("font-size: var(--step-large)", "fontSize")),
      // An opened cell's name is the large step, and on a phone between that and the body's.
      phone: matchMedia("(max-width: 40rem)").matches,
      weight: Number(getComputedStyle(document.body).fontWeight),
      mono: read("font-family: var(--mono)", "fontFamily"),
      // The inks as the theme's own words draw them: who must act, trouble, and the soft.
      asks: read("color: var(--asks-words)", "color"),
      alert: read("color: var(--alert-words)", "color"),
      soft: read("color: var(--muted)", "color"),
      // How far apart two lines said aside stand, and how tall a target is.
      row: Number.parseFloat(read("block-size: var(--aside-row)", "blockSize")),
      target: Number.parseFloat(read("block-size: var(--target)", "blockSize")),
    };
    probe.remove();
    return set;
  };
  // What draws the cut of a thing too long for its box, so a reader sees it is cut: an
  // ellipsis at the end of its one line, or at the end of the last of the lines it is kept
  // to. Each is drawn only where all it stands on is set, so each of those is read.
  const cutBy = (each) => {
    const set = getComputedStyle(linedOf(each));
    if (set.overflowX === "visible") {
      return "";
    }
    if (set.webkitLineClamp !== "none" && set.webkitBoxOrient === "vertical") {
      return `clamp ${set.webkitLineClamp}`;
    }
    const oneLine = ["nowrap", "pre"].includes(set.whiteSpace);
    return oneLine && set.textOverflow === "ellipsis" ? "ellipsis" : "";
  };
  // What a thing's words are set in: how large, how heavy, upright or not, the face and ink.
  const inkOf = (each) => {
    const set = getComputedStyle(each);
    return {
      px: Number.parseFloat(set.fontSize), weight: Number(set.fontWeight),
      upright: set.fontStyle === "normal", face: set.fontFamily, ink: set.color,
    };
  };
"""

STILLED = """() => Promise.race([
  Promise.allSettled(document.getAnimations().map((each) => each.finished)),
  new Promise((done) => setTimeout(done, 1500)),
])"""

# What a thing open holds, as it is laid out, for the outline hung from a cell on the map
# (`#opened`), a row of the list that is open, or the block under one: its parts in order,
# how far anything in it runs past its sides, its name's line where it has one, what it asks
# and since when, each row with what it is of, its mark, what it names and what it says, a
# plan's bars and count, each line said aside with what it names, the folder under it and
# the dot before its note, how it stands where it asks nothing, each fact, each way out,
# what each is set in, and round it the foot, the head's words, the map's names and the
# hair from a mark to each name stood off it.
BOX_READ = f"""(found) => {{{READS}
  const box = document.querySelector(found);
  const head = box.querySelector(":scope > .line, :scope > button.kid");
  const inside = box.querySelector(":scope > [role=group], :scope > .in") ?? box;
  const edge = box.getBoundingClientRect();
  // What is drawn of each thing in it: its box, less what a part round it cuts away, as a
  // row cuts the end of a name too long for it.
  const shownOf = (each) => {{
    let {{ left, right }} = each.getBoundingClientRect();
    for (let round = each.parentElement; round !== box; round = round.parentElement) {{
      if (getComputedStyle(round).overflowX !== "visible") {{
        const cuts = round.getBoundingClientRect();
        [left, right] = [Math.max(left, cuts.left), Math.min(right, cuts.right)];
      }}
    }}
    return {{ left, right }};
  }};
  const drawn = [...box.querySelectorAll("*")]
    .filter((each) => each.closest("svg") === null && each.checkVisibility())
    .map(shownOf)
    .filter((each) => each.right > each.left);
  const told = (each) => each === null ? null : ({{
    box: boxOf(each), lines: linesOf(each), cut: cutOf(each), clamped: clampedOf(each),
    words: wordsOf(each), ends: endsOf(each), ...inkOf(each),
  }});
  const part = (of, name) => of.querySelector(`:scope > ${{name}}`);
  // The dot before a line said aside's note, as it is drawn: by the letters that say it or
  // by the space that draws one, whichever takes room; where on the note's own line the
  // words before it end, or nothing where the note leads its line; and where the note's
  // words start.
  const dotOf = (line) => {{
    const note = line.querySelector(".part");
    if (note === null) {{
      return null;
    }}
    const inked = (each) => {{
      const range = document.createRange();
      range.selectNodeContents(each);
      return range.getBoundingClientRect();
    }};
    // A dot is the space before the note or the letters that open it, never its words.
    const dots = [note.previousElementSibling, note.firstElementChild]
      .filter((each) => each !== null && each.textContent.trim().length <= 1)
      .filter((each) => each.checkVisibility() && inked(each).width > 1);
    const words = inked(note.lastElementChild);
    let prior = note.previousElementSibling;
    while (prior !== null && (dots.includes(prior) || !prior.checkVisibility())) {{
      prior = prior.previousElementSibling;
    }}
    // What a group of its own follows is the group before it.
    prior ??= note.parentElement.matches(".said") ? null
      : note.parentElement.previousElementSibling;
    const before = prior?.getBoundingClientRect();
    const beside = before !== undefined && before.bottom > words.top + 1
      && before.top < words.bottom - 1;
    return {{
      wide: Math.max(0, ...dots.map((each) => inked(each).width)),
      left: Math.min(...dots.map((each) => inked(each).left)),
      right: Math.max(...dots.map((each) => inked(each).right)),
      before: beside ? before.right : null,
      after: words.left,
    }};
  }};
  const asked = part(inside, ".ask");
  // What an ask says less since when, which follows it in a part of its own.
  const lessSince = (each) => {{
    const copy = each.cloneNode(true);
    copy.querySelector(".since")?.remove();
    return wordsOf(copy);
  }};
  return {{
    panel: boxOf(box),
    scrolls: [box.scrollWidth - box.clientWidth, box.scrollHeight - box.clientHeight],
    parts: [...(head === null ? [] : [head]), ...inside.children]
      .filter((each) => each.checkVisibility())
      .map((each) => ({{
        words: wordsOf(each).slice(0, 40), box: boxOf(each), kind: each.classList[0],
      }})),
    past: [
      Math.max(0, ...drawn.map((each) => each.right - edge.right)),
      Math.max(0, ...drawn.map((each) => edge.left - each.left)),
    ].map((far) => Math.round(far * 10) / 10),
    name: head === null ? null : told(part(head, ".name")),
    says: head === null || part(head, ".says") === null ? null : told(part(head, ".says")),
    when: head === null || part(head, ".when") === null ? null : told(part(head, ".when")),
    ask: asked === null ? null : {{
      ...told(asked), words: lessSince(asked),
      tone: ["asks", "alert"].find((tone) => asked.classList.contains(tone)) ?? "",
      since: told(asked.querySelector(".since")),
    }},
    kids: [...inside.querySelectorAll(":scope > .kid")].map((kid) => ({{
      kind: kid.classList[1],
      box: boxOf(kid),
      mark: boxOf(part(kid, ".g").firstElementChild),
      what: told(part(kid, ".what") ?? part(kid, ".name")),
      says: told(part(kid, ".says")),
      bars: kid.querySelector(".bars") === null ? null : boxOf(kid.querySelector(".bars")),
      count: told(kid.querySelector(".count")),
    }})),
    // A line said aside: what it is of, its mark, its words as they are set and how many
    // lines they take; each thing it names, with where it leads, what resting on it says,
    // whether the layout cut it, what draws the cut, and the boxes of it a line can hide
    // whole, which is each thing in it laid out as a box of its own: what each holds, how
    // many are drawn whole, and whether the first is itself cut; the folder under it; and
    // the dot before its note.
    asides: [...inside.querySelectorAll(":scope > .aside")].map((line) => ({{
      kind: line.classList[1],
      box: boxOf(line),
      mark: boxOf(part(line, ".g").firstElementChild),
      said: told(part(line, ".said")),
      names: [...line.querySelectorAll("a")].map((name) => {{
        const cut = name.firstElementChild;
        const edge = cut.getBoundingClientRect();
        const boxes = [...cut.children]
          .filter((each) => getComputedStyle(each).display === "inline-block");
        return {{
          ...told(name), cut: cutOf(cut), cuts: cutBy(cut),
          href: name.getAttribute("href"), title: name.getAttribute("title"),
          boxed: boxes.map((each) => each.textContent),
          shown: boxes.filter((each) => each.getBoundingClientRect().right <= edge.right + 1)
            .length,
          first: boxes.length > 0 && cutOf(boxes[0]),
        }};
      }}),
      folder: part(line, ".folder") === null ? null
        : {{ ...told(part(line, ".folder")), cuts: cutBy(part(line, ".folder")) }},
      dot: dotOf(line),
    }})),
    stands: told(part(inside, ".fact.stands")),
    facts: [...inside.querySelectorAll(":scope > .fact:not(.stands) > span:not(.sep)")]
      .map(told),
    fact: told(part(inside, ".fact:not(.stands)")),
    ways: [...inside.querySelectorAll(":scope > .ways a")].map(told),
    waysLine: part(inside, ".ways") === null ? null : boxOf(part(inside, ".ways")),
    said: wordsOf(box),
    target: Number.parseFloat(getComputedStyle(document.documentElement)
      .getPropertyValue("--target")),
    set: setOf(),
    foot: boxOf(document.querySelector("#asof")),
    headWords: boxOf(document.querySelector(".page-head .purpose")),
    names: [...document.querySelectorAll("#names text")].map((each) => (
      {{ words: wordsOf(each), box: boxOf(each) }})),
    hairs: [...document.querySelectorAll("#names .hair")].map((each) => {{
      const to = each.getScreenCTM();
      const [x1, y1, x2, y2] = ["x1", "y1", "x2", "y2"].map((end) => each[end].baseVal.value);
      return [to.a * x1 + to.e, to.d * y1 + to.f, to.a * x2 + to.e, to.d * y2 + to.f];
    }}),
    rem: Number.parseFloat(getComputedStyle(document.documentElement).fontSize),
  }};
}}"""

# A run of words as it is drawn, the foot's line or the head's sentence: the words of each
# line it takes, read off where each letter stands, so a line is what the eye reads as one,
# whatever wrapped it there.
LINES_READ = """(found) => {
  const range = document.createRange();
  const lines = [];
  const letters = document.createTreeWalker(document.querySelector(found), NodeFilter.SHOW_TEXT);
  for (let text = letters.nextNode(); text !== null; text = letters.nextNode()) {
    for (let at = 0; at < text.length; at += 1) {
      range.setStart(text, at);
      range.setEnd(text, at + 1);
      const box = range.getClientRects()[0];
      if (box !== undefined && box.width > 0) {
        const middle = box.top + box.height / 2;
        const line = lines.find((each) => Math.abs(each.middle - middle) < box.height / 2);
        if (line === undefined) {
          lines.push({ middle, words: text.data[at] });
        } else {
          line.words += text.data[at];
        }
      }
    }
  }
  return lines.sort((one, other) => one.middle - other.middle)
    .map((each) => each.words.replace(/\\s+/g, " ").trim());
}"""

# What is pressed at the foot, as it is laid out: each part of its line that is pressed, a
# link or a button, and each word at its right, with its words, its box, and whether all of
# it is drawn, none cut away by a part round it; and the foot's own sides.
PRESSED_READ = f"""() => {{{READS}
  const foot = document.querySelector(".foot");
  const sides = foot.getBoundingClientRect();
  return {{
    foot: [sides.left, sides.right],
    pressed: [...foot.querySelectorAll("a, button")]
      .filter((each) => each.checkVisibility())
      .map((each) => {{
        let whole = !cutOf(each);
        for (let round = each.parentElement; round !== foot; round = round.parentElement) {{
          const cuts = getComputedStyle(round).overflowX !== "visible";
          whole &&= !cuts || !cutOf(round);
        }}
        return {{ words: wordsOf(each), box: boxOf(each), whole }};
      }}),
  }};
}}"""

# The dots the page draws between the parts of a run of words (rows.css's .sep): how wide
# each is drawn, whether a part stands on its line to its left and to its right, and how
# many parts of the run are shown. A dot at a line's break takes no room, so it is none; one
# that takes room with no part on a side of it starts or ends a line; and a run shows one
# dot fewer than its parts, so a part a narrow window leaves out leaves no dot behind.
DOTS_READ = """(found) => {
  const run = document.querySelector(found);
  const shown = [...run.querySelectorAll(".part")].filter((each) => each.checkVisibility());
  const parts = shown.flatMap((each) => [...each.getClientRects()]);
  const dots = [...run.querySelectorAll(".sep")].filter((each) => each.checkVisibility());
  return {
    parts: shown.length,
    dots: dots.map((each) => {
      const box = each.getBoundingClientRect();
      const beside = parts.filter((part) =>
        part.width > 0 && part.top < box.bottom && part.bottom > box.top);
      return {
        wide: box.width,
        before: beside.some((part) => part.right <= box.left + 1),
        after: beside.some((part) => part.left >= box.right - 1),
      };
    }),
  };
}"""

# How near two measures must stand to be taken as one, in px.
NEAR = 1
# How near two sizes of type must be to be taken as one, in px: what rounding leaves.
SAME = 0.05
# How far a small mark's middle may stand from its line's first line's and be on it, in px:
# the line is taller than the mark by its leading.
MARK_NEAR = 6
# The most lines the foot's line takes of a fleet at rest in a desk's window, however narrow.
FOOT_LINES = 2
# How far a plan's bars may stand off its words' line and be on it still, in px: they are
# shorter than the words and stand on their baseline.
BARS_NEAR = 4
# The most lines a row at rest takes to say what it asks of him before the page cuts it.
ASK_LINES = 2
# How tall a row inside a thing open may stand at a desk, in rem: the look's 36 px.
KID_REM = 2.25


def tall(box: Box) -> float:
    """Give how tall `box` stands."""
    return box[3] - box[1]


def crosses(start: list[float], end: list[float], box: Box) -> bool:
    """Say whether the straight line from `start` to `end` passes through `box`."""
    first, last = 0.0, 1.0
    for at in (0, 1):
        run, least, most = end[at] - start[at], box[at], box[at + 2]
        if run == 0:
            if not least <= start[at] <= most:
                return False
            continue
        one, other = (least - start[at]) / run, (most - start[at]) / run
        first, last = max(first, min(one, other)), min(last, max(one, other))
    return first <= last


def dot_faults(lines: list[str], read: Reading, what: str) -> list[str]:
    """Say each line of `what`, a run of parts, that starts or ends on the dot between two.

    `lines` are its words as they are drawn and `read` the parts it shows and the dots it
    draws (DOTS_READ): a dot stands between two parts on one line, and where a line breaks
    between them there is none. A run shows one dot fewer than its parts: more is a dot left
    behind by a part a narrow window leaves out, and fewer a dot the run does not draw.
    """
    dots: list[Reading] = read["dots"]
    faults = [
        f'a line of {what} starts or ends on a dot: "{line}"'
        for line in lines
        if "·" in (line[:1], line[-1:])
    ]
    if read["parts"] > 0 and len(dots) != read["parts"] - 1:
        faults.append(f"{what} draws {len(dots)} dots between {read['parts']} parts")
    return faults + [
        f"a dot of {what}, {dot['wide']} px wide, has a part on one side of it alone"
        for dot in dots
        if dot["wide"] > NEAR and not (dot["before"] and dot["after"])
    ]


def pressed_faults(read: Reading) -> list[str]:
    """Say each thing pressed at the foot that is cut, runs off the foot or lies over another.

    A part of the line that is pressed is kept whole, so where its room is narrower than it
    is, it must lie where nothing else is pressed: clear of each word at the foot's right.
    """
    faults: list[str] = []
    left, right = read["foot"]
    pressed: list[Reading] = read["pressed"]
    for at, one in enumerate(pressed):
        box: Box = one["box"]
        if not one["whole"]:
            faults.append(f'"{one["words"]}" is cut')
        if box[0] < left - NEAR or box[2] > right + NEAR:
            faults.append(f'"{one["words"]}", {box}, runs off the foot, {read["foot"]}')
        faults += [
            f'"{one["words"]}", {box}, lies over "{other["words"]}", {other["box"]}'
            for other in pressed[at + 1 :]
            if min(box[2], other["box"][2]) - max(box[0], other["box"][0]) > NEAR
            and min(box[3], other["box"][3]) - max(box[1], other["box"][1]) > NEAR
        ]
    return faults


def middle(box: Box) -> float:
    """Give how far down the window `box`'s middle is."""
    return (box[1] + box[3]) / 2


def box_faults(read: Reading, *, stacked: bool = False) -> list[str]:
    """Say where a thing open doesn't hold together.

    Its parts stand under one another and none through the next; nothing in it runs past its
    sides; a row is one line, or on a phone (`stacked`) its words then what it says, each one
    line; a plan's bars and count are whole on its row; each line said aside has its mark on
    its words' first line; each fact and each way out is on one line of its own.
    """
    faults: list[str] = []
    parts: list[Reading] = read["parts"]
    for above, below in pairwise(parts):
        if below["box"][1] < above["box"][3] - NEAR:
            faults.append(
                f'"{below["words"]}" starts at {below["box"][1]} px, through '
                f'"{above["words"]}", which ends at {above["box"][3]}'
            )
    right, left = read["past"]
    if right > NEAR or left > NEAR:
        faults.append(f"something in it runs {right} px past its right side and {left} its left")
    if read["scrolls"][0] > 0:
        faults.append(f"it scrolls {read['scrolls'][0]} px sideways")
    kids: list[Reading] = read["kids"]
    for kid in kids:
        faults += kid_faults(kid, read["rem"], stacked=stacked)
    facts: list[Reading] = read["facts"]
    fact: Reading | None = read["fact"]
    room = 0 if fact is None else fact["box"][2] - fact["box"][0]
    faults += [
        f'the fact "{each["words"]}" breaks over {each["lines"]} lines'
        for each in facts
        if each["lines"] != 1 and each["box"][2] - each["box"][0] < room - NEAR
    ]
    ways: list[Reading] = read["ways"]
    faults += [
        f'the way out "{each["words"]}" breaks over {each["lines"]} lines'
        for each in ways
        if each["lines"] != 1
    ]
    # Where the ways out wrap they wrap as whole ways, and none is left alone under the rest.
    tops = sorted({each["box"][1] for each in ways})
    wrapped = [sum(1 for each in ways if each["box"][1] == top) for top in tops]
    if wrapped[-1:] == [1] and max(wrapped) > 1:
        faults.append(f"its ways out wrap as {wrapped} to a line: the last stands alone")
    asides: list[Reading] = read["asides"]
    faults += [
        f"the mark of \"{each['said']['words'][:40]}\" isn't on its words' first line"
        for each in asides
        if abs(middle(each["mark"]) - each["said"]["box"][1] - tall(each["mark"]) / 2) > MARK_NEAR
    ]
    return faults


def kid_faults(kid: Reading, rem: float, *, stacked: bool) -> list[str]:
    """Say where one row inside a thing open isn't a line: its mark, its words, what it says."""
    faults: list[str] = []
    what, says = kid["what"], kid["says"]
    named = what["words"]
    if what["lines"] != 1 or says["lines"] > 1:
        faults.append(f'"{named}" takes {what["lines"]} lines and what it says {says["lines"]}')
    if not stacked and tall(kid["box"]) > KID_REM * rem + NEAR:
        faults.append(f'"{named}" is a row {tall(kid["box"])} px tall')
    if stacked and says["words"] and says["box"][1] < what["box"][3] - NEAR:
        faults.append(f'what "{named}" says isn\'t under it')
    if abs(middle(kid["mark"]) - middle(what["box"])) > NEAR + 1:
        faults.append(f"the mark of \"{named}\" isn't on its words' line")
    if what["cut"] and what["ends"] != [True, False]:
        faults.append(f'"{named}" is cut, and not at its end')
    return faults + ([] if kid["count"] is None else plan_faults(kid, stacked=stacked))


def plan_faults(kid: Reading, *, stacked: bool) -> list[str]:
    """Say where a plan's row doesn't keep its bars and its count whole on its line."""
    faults: list[str] = []
    what, says, count = kid["what"], kid["says"], kid["count"]
    named = what["words"]
    if count["cut"] or says["cut"]:
        faults.append(f'the count of "{named}" is cut: {count["words"]}')
    if count["box"][2] > kid["box"][2] + NEAR:
        faults.append(f'the count of "{named}" runs past its row')
    bars: Box | None = kid["bars"]
    off = 0 if bars is None or stacked else abs(middle(bars) - middle(what["box"]))
    if off > BARS_NEAR:
        faults.append(f'the bars of "{named}" stand {off} px off its line')
    return faults
