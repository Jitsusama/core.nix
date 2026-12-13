"""What the map's live test reads of the page drawn from a fleet, and what each reading holds.

A realm of a few short names hides what a long one shows: on a real fleet the list's names
wrapped to four lines in a narrow column, an opened cell's name ran out of its outline
while its rows wrapped beside a sliver, and what a cell asked of him was the smallest words
of its row, under ties, a folder and turns set as large as its title. These read the page as
it is laid out, each thing's box, how many lines its words take, whether the page cut them
and what they are set in, and say in words where that isn't what the page is held to: a row
one line, a thing cut by the layout and whole one step in, an opened cell that leads with
its name, what it asks and its ways out, and an outline whose parts stand clear of each
other, of its own edge and of the foot. Nothing here asks for a class to prove a thing: a
class only finds what is measured.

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
    const range = document.createRange();
    range.selectNodeContents(each);
    // A line the thing's own box cuts away, as past a cap of two lines, is no line of it.
    const own = each.getBoundingClientRect();
    const drawn = [...range.getClientRects()].filter((box) =>
      box.width > 0 && box.height > 0 && box.top + box.height / 2 < own.bottom + 1);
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
  const cutOf = (each) => each !== null && each.scrollWidth > each.clientWidth + 1;
  const clampedOf = (each) => each !== null && each.scrollHeight > each.clientHeight + 1;
  const boxOf = (each) => {
    const box = each.getBoundingClientRect();
    return [box.left, box.top, box.right, box.bottom].map((side) => Math.round(side * 10) / 10);
  };
  const wordsOf = (each) => (each?.textContent ?? "").replace(/\\s+/g, " ").trim();
  // Whether the first and the last character of a thing's words are drawn inside its box.
  const endsOf = (each) => {
    const text = document.createTreeWalker(each, NodeFilter.SHOW_TEXT).nextNode();
    if (text === null || text.length === 0) {
      return [true, true];
    }
    const edge = each.getBoundingClientRect();
    const range = document.createRange();
    const inside = (from) => {
      range.setStart(text, from);
      range.setEnd(text, from + 1);
      const box = range.getBoundingClientRect();
      return box.left >= edge.left - 1 && box.right <= edge.right + 1;
    };
    return [inside(0), inside(text.length - 1)];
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
      weight: Number(getComputedStyle(document.body).fontWeight),
      mono: read("font-family: var(--mono)", "fontFamily"),
    };
    probe.remove();
    return set;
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

# The list as it is laid out: each row's line, its mark, its name, what it says and its age,
# then the list's own box, the title's, the page's, which a scrollbar's kept gutter makes
# narrower than the window, whether the page scrolls sideways, and the kit's target and the
# root's size in px.
LIST_READ = f"""() => {{{READS}
  const tree = document.querySelector("#outline");
  const root = document.documentElement;
  const rows = [...tree.querySelectorAll("[role=treeitem]")].map((row) => {{
    const line = row.firstElementChild;
    const [mark, name, says, when] = ["g", "name", "says", "when"].map((part) =>
      line.querySelector(`:scope > .${{part}}`));
    // What a row's words are set in: how large, upright or not, and in which ink.
    const told = (each) => {{
      const set = getComputedStyle(each);
      return {{
        box: boxOf(each), lines: linesOf(each), cut: cutOf(each), clamped: clampedOf(each),
        words: wordsOf(each), cuts: set.textOverflow,
        px: Number.parseFloat(set.fontSize), upright: set.fontStyle === "normal", ink: set.color,
      }};
    }};
    return {{
      id: row.dataset.id,
      level: Number(row.getAttribute("aria-level")),
      open: row.getAttribute("aria-expanded") === "true",
      tone: ["asks", "alert"].find((tone) => says?.classList.contains(tone)) ?? "",
      box: boxOf(line),
      mark: boxOf(mark.firstElementChild),
      name: told(name),
      says: says === null ? null : told(says),
      when: when === null ? null : told(when),
    }};
  }});
  return {{
    rows,
    tree: boxOf(tree),
    title: boxOf(document.querySelector("#title")),
    page: boxOf(document.querySelector(".page")),
    across: [root.scrollWidth, root.clientWidth],
    target: Number.parseFloat(getComputedStyle(root).getPropertyValue("--target")),
    rem: Number.parseFloat(getComputedStyle(root).fontSize),
    set: setOf(),
  }};
}}"""

# What a thing open holds, as it is laid out, for the outline hung from a cell on the map
# (`#opened`), a row of the list that is open, or the block under one: its parts in order,
# how far anything in it runs past its sides, its name's line where it has one, what it asks
# and since when, each row with its mark, what it names and what it says, a plan's bars and
# count, each line said aside with what it names, how it stands where it asks nothing, each
# fact, each way out, what each is set in, and round it the foot, the head's words, the
# map's names and the hair from a mark to each name stood off it.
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
      box: boxOf(kid),
      mark: boxOf(part(kid, ".g").firstElementChild),
      what: told(part(kid, ".what") ?? part(kid, ".name")),
      says: told(part(kid, ".says")),
      bars: kid.querySelector(".bars") === null ? null : boxOf(kid.querySelector(".bars")),
      count: told(kid.querySelector(".count")),
    }})),
    // A line said aside: what it is of, its mark, its words as they are set and how many
    // lines they take, and each thing it names, with where it leads, what resting on it
    // says, whether the layout cut it and how tall a press it takes.
    asides: [...inside.querySelectorAll(":scope > .aside")].map((line) => ({{
      kind: line.classList[1],
      box: boxOf(line),
      mark: boxOf(part(line, ".g").firstElementChild),
      said: told(part(line, ".said")),
      names: [...line.querySelectorAll("a")].map((name) => ({{
        ...told(name), cut: cutOf(name.firstElementChild),
        href: name.getAttribute("href"), title: name.getAttribute("title"),
        press: Number.parseFloat(getComputedStyle(name, "::before").height),
      }})),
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
# The order an opened cell's parts come in under its name, by what each is: what it asks,
# its ways out, what it is for, its rows, and last what is said aside and its facts.
ORDER = ("ask", "ways", "for", "kid", "aside", "fact")
# The parts of it that are said aside: its plumbing, which is small and quiet.
ASIDE = ("aside", "fact")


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


def folds(row: Reading) -> bool:
    """Say whether `row` is a fold, which stands for rows and holds none."""
    return str(row["id"]).startswith(("f:", "more:"))


def asks_faults(row: Reading, set_in: Reading) -> list[str]:
    """Say where a row at rest that asks, or tells of trouble, doesn't say it to be read.

    What it asks is at the reading size or over, upright, and on two lines at the most
    before the page cuts it; a row that does neither says its note small and aside.
    """
    says = row["says"]
    if row["tone"] == "":
        quiet = says["px"] <= set_in["small"] + SAME and not says["upright"]
        return [] if quiet or not says["words"] else [f"{row['id']}: a quiet note is set large"]
    faults: list[str] = []
    if says["px"] < set_in["body"] - SAME:
        faults.append(
            f"{row['id']}: what it asks is {says['px']} px, under the reading size, "
            f"{set_in['body']}"
        )
    if not says["upright"]:
        faults.append(f"{row['id']}: what it asks is said aside, in italic")
    if says["lines"] > ASK_LINES:
        faults.append(f"{row['id']}: what it asks takes {says['lines']} lines")
    return faults


def rows_faults(read: Reading) -> list[str]:
    """Say which rows of a desk's list aren't one line a target tall, set as the list's are.

    A row that is open is one step in, where what was cut is whole, so it may take more. A
    row that asks says it to be read, on two lines where one can't hold it, and is taller by
    that line and no more; its mark stands on its first line, where its name is.
    """
    faults: list[str] = []
    rows: list[Reading] = read["rows"]
    for row in rows:
        name, says, when = row["name"], row["says"], row["when"]
        if row["open"] and not folds(row):
            continue
        faults += asks_faults(row, read["set"])
        asked = ASK_LINES if row["tone"] else 1
        if name["lines"] != 1 or says["lines"] > asked:
            faults.append(
                f"{row['id']}: its name takes {name['lines']} lines and what it says "
                f"{says['lines']}"
            )
        line = tall(name["box"])
        over = tall(row["box"]) - read["target"] - (max(1, says["lines"]) - 1) * line
        if abs(over) > NEAR + 1:
            faults.append(
                f"{row['id']}: {tall(row['box'])} px tall, {over:.1f} px off a target and "
                f"the lines it takes"
            )
        # A row's first line is its middle where it is one line, and its name's where what
        # it asks took a second.
        first = middle(row["box"]) if says["lines"] <= 1 else middle(name["box"])
        if abs(middle(row["mark"]) - first) > NEAR + 1:
            faults.append(
                f"{row['id']}: its mark's middle is at {middle(row['mark'])} px and its "
                f"first line's at {first}"
            )
        if name["box"][2] > says["box"][0] + NEAR:
            faults.append(f"{row['id']}: its name runs under what it says")
        if when is not None and says["box"][2] > when["box"][0] + NEAR:
            faults.append(f"{row['id']}: what it says runs under its age")
    top = [row for row in rows if row["level"] == 1 and row["when"] is not None]
    ends = sorted(row["when"]["box"][2] for row in top)
    if ends and ends[-1] - ends[0] > NEAR:
        faults.append(f"the ages end from {ends[0]} px to {ends[-1]}, on no one edge")
    scrolled, across = read["across"]
    if scrolled > across:
        faults.append(f"the page is {scrolled} px wide in a window of {across}")
    return faults


def phone_faults(read: Reading) -> list[str]:
    """Say which rows of a phone's list aren't a name over what it says, each one line.

    But for what a row asks of him, which is said to be read there too: two lines at the most.
    """
    faults: list[str] = []
    rows: list[Reading] = read["rows"]
    left, _, right, _ = read["tree"]
    for row in rows:
        name, says = row["name"], row["says"]
        if row["open"] and not folds(row):
            continue
        faults += asks_faults(row, read["set"])
        if name["lines"] != 1 or says["lines"] > (ASK_LINES if row["tone"] else 1):
            faults.append(
                f"{row['id']}: its name takes {name['lines']} lines and what it says "
                f"{says['lines']}"
            )
        if says["words"] and says["box"][1] < name["box"][3] - NEAR:
            faults.append(f"{row['id']}: what it says isn't under its name")
        if abs(middle(row["mark"]) - middle(name["box"])) > NEAR + 1:
            faults.append(f"{row['id']}: its mark isn't on its name's line")
        if row["box"][0] < left - NEAR or row["box"][2] > right + NEAR:
            faults.append(f"{row['id']}: runs past the list's sides")
    scrolled, across = read["across"]
    if scrolled > across:
        faults.append(f"the page is {scrolled} px wide in a window of {across}")
    return faults


def measure_faults(read: Reading, most_rem: float, name_rem: tuple[float, float]) -> list[str]:
    """Say where the list's measure isn't the page's, to `most_rem`, from the title's edge.

    Its names' column must stand between the two widths of `name_rem`, and what a row says
    must have the rest, no less than its name has.
    """
    faults: list[str] = []
    rem: float = read["rem"]
    left, _, right, _ = read["tree"]
    edge: float = read["title"][0]
    page: Box = read["page"]
    if abs(left - edge) > NEAR:
        faults.append(f"the list starts at {left} px and the title at {edge}")
    room = min(page[2] - page[0] - 2 * (edge - page[0]), most_rem * rem)
    if abs((right - left) - room) > NEAR + 1:
        faults.append(f"the list is {right - left} px wide where it has {room}")
    first: Reading = read["rows"][0]
    name, says = first["name"]["box"], first["says"]["box"]
    wide = (name[2] - name[0]) / rem
    if not name_rem[0] <= wide <= name_rem[1]:
        faults.append(f"a name has {wide:.1f} rem, not from {name_rem[0]} to {name_rem[1]}")
    if says[2] - says[0] < name[2] - name[0]:
        faults.append(f"what a row says has {says[2] - says[0]} px, less than its name")
    return faults


def led_faults(read: Reading, *, desk: bool = True) -> list[str]:
    """Say where an opened cell doesn't lead with its name, what it asks and its ways out.

    The order of the eye: its name whole, then what it asks at the reading size or over,
    upright and whole, since when after it and smaller; then its ways out; then what it
    holds; and last what is said aside, each line no larger than the small step and no
    heavier than the page's words, in the mono only where it names a place by identifiers,
    one line tall at a desk (`desk`), each thing it names taking a press a target tall.
    """
    faults: list[str] = []
    kinds = [each["kind"] for each in read["parts"][1:]]
    ranks = [ORDER.index(kind) if kind in ORDER else -1 for kind in kinds]
    if -1 in ranks or ranks != sorted(ranks):
        faults.append(f"its parts come as {kinds}, not in the order of {ORDER}")
    name: Reading = read["name"]
    if name["cut"] or name["clamped"]:
        faults.append(f'its name is cut: "{name["words"]}"')
    quiet: list[Reading] = [each["said"] for each in read["asides"]]
    quiet += [each for each in (read["stands"], read["fact"]) if each is not None]
    return faults + asked_faults(read, quiet) + aside_faults(read, quiet, desk=desk)


def asked_faults(read: Reading, quiet: list[Reading]) -> list[str]:
    """Say where what an opened cell asks isn't set to be read, over all that is said aside.

    At the reading size or over and no larger than its name, upright, whole, no smaller than
    any of the `quiet` lines, and since when after it smaller than it is.
    """
    ask: Reading | None = read["ask"]
    if ask is None:
        return []
    faults: list[str] = []
    name: Reading = read["name"]
    if ask["px"] < read["set"]["body"] - SAME:
        faults.append(f"what it asks is {ask['px']} px, under the reading size")
    if not ask["upright"]:
        faults.append("what it asks is said aside, in italic")
    if ask["cut"] or ask["clamped"]:
        faults.append(f'what it asks is cut: "{ask["words"]}"')
    if ask["px"] > name["px"] + SAME:
        faults.append(f"what it asks, {ask['px']} px, is larger than its name, {name['px']}")
    faults += [
        f'what it asks, {ask["px"]} px, is smaller than "{each["words"]}", {each["px"]} px'
        for each in quiet
        if each["px"] > ask["px"] + SAME
    ]
    since: Reading | None = ask["since"]
    if since is not None and since["px"] >= ask["px"]:
        faults.append(f"since when, {since['px']} px, is as large as what it asks")
    return faults


def aside_faults(read: Reading, quiet: list[Reading], *, desk: bool) -> list[str]:
    """Say where one of the `quiet` lines of an opened cell isn't small, light and one line.

    No larger than the small step, no heavier than the page's words, one line at a desk
    (`desk`), in the mono only where it names a place, and each name a press a target tall.
    """
    faults: list[str] = []
    set_in: Reading = read["set"]
    for each in quiet:
        said = f'"{each["words"][:40]}"'
        if each["px"] > set_in["small"] + SAME:
            faults.append(f"{said} is {each['px']} px, over the small step, {set_in['small']}")
        if each["weight"] > set_in["weight"]:
            faults.append(f"{said} is set at {each['weight']}, heavier than the page's words")
        if desk and each["lines"] != 1:
            faults.append(f"{said} takes {each['lines']} lines")
    asides: list[Reading] = read["asides"]
    places = [line["said"] for line in asides if line["kind"] == "place"]
    faults += [
        f'"{each["words"][:40]}" is set in {each["face"]}'
        for each in quiet
        if (each["face"] == set_in["mono"]) != (each in places)
    ]
    return faults + [
        f'"{each["words"][:40]}" takes a press {each["press"]} px tall'
        for line in asides
        for each in line["names"]
        if not each["press"] >= read["target"]
    ]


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


def hung_faults(read: Reading, *, stacked: bool = False) -> list[str]:
    """Say where an outline hung from a cell on the map isn't whole and alone on its ground.

    All that `box_faults` and `led_faults` hold, and: its name inside it, whole; what it asks
    inside it; it under the head's words and over the foot's, on neither; and no name of the
    map under it, nor the hair to one through it.
    """
    faults = box_faults(read, stacked=stacked) + led_faults(read, desk=not stacked)
    left, top, right, bottom = read["panel"]
    name: Reading = read["name"]
    asked: Reading | None = read["ask"]
    if name["box"][0] < left - NEAR or name["box"][2] > right + NEAR:
        faults.append(f"its name, {name['box']}, runs out of it, {read['panel']}")
    if asked is not None and (asked["box"][0] < left - NEAR or asked["box"][2] > right + NEAR):
        faults.append(f"what it asks, {asked['box']}, runs out of it, {read['panel']}")
    if bottom > read["foot"][1] + NEAR:
        faults.append(
            f"it ends at {bottom} px, on the foot's line, which starts at {read['foot'][1]}"
        )
    if top < read["headWords"][3] - NEAR:
        faults.append(f"it starts at {top} px, on the head's words")
    names: list[Reading] = read["names"]
    faults += [
        f'the map\'s name "{each["words"]}" lies under it'
        for each in names
        if each["box"][2] > left
        and each["box"][0] < right
        and each["box"][3] > top
        and each["box"][1] < bottom
    ]
    hairs: list[list[float]] = read["hairs"]
    faults += [
        f"the hair to a name of the map's runs through it, from {hair[:2]} to {hair[2:]}"
        for hair in hairs
        if crosses(hair[:2], hair[2:], read["panel"])
    ]
    return faults
