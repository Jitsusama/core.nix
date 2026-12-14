"""What the map's live test reads of the outline drawn from a fleet, and what a reading holds.

He read his fleet as an outline and said it was not very nice: a cell's title cut at 45
letters beside half an empty row while what it asked wrapped and was cut beside it; three
voices of type in one list; no mark, ring or tint of the map's in it, so 118 of 122 cells
were a number behind a chevron; a machine's whole name in the mono the heaviest thing on
the page; and each age far out at the right with nothing tying it to its row. These read
the list as it is laid out, each row's mark, name, phrase, machine and age, where its first
letter and its baseline stand and what it is set in, and a group's marks, and say in words
where that isn't what the outline is held to: one grid, to a pixel; a cell that needs him
one entry read down; no name cut while it could wrap, and none inside a word; one voice;
and a mark for each cell a group stands for. What stands the readings up, how lines are
counted and a cut is seen, is fleet_live.py's, beside this.

Each `..._faults` answers what is wrong, a line each, and nothing where all holds, so a case
fails saying every fault at once. They read plain values and import no browser, so they can
be tried on a reading taken any way.
"""

from itertools import pairwise

from fleet_live import ASK_LINES, NEAR, READS, SAME, Box, Reading, middle, tall

# How near two things on one line of the list's grid must stand, in px: to a pixel.
HAIR = 0.5
# The most lines a row's name takes before the page cuts it.
NAME_LINES = 2

# The list as it is laid out: each row's line, its mark, its name, what it says, the machine
# it names and its age, each with where its first letter and its first line's baseline stand;
# a group's marks, those its line shows and how many it counts instead; then the list's own
# box, the title's, the page's, which a scrollbar's kept gutter makes narrower than the
# window, whether the page scrolls sideways, and the kit's target and the root's size in px.
LIST_READ = f"""() => {{{READS}
  const tree = document.querySelector("#outline");
  const root = document.documentElement;
  const pen = document.createElement("canvas").getContext("2d");
  // Where the first character a thing draws starts, and the baseline it stands on: its
  // box's foot less how far its face hangs under a baseline.
  const firstOf = (each) => {{
    const walk = document.createTreeWalker(each, NodeFilter.SHOW_TEXT);
    let text = walk.nextNode();
    while (text !== null && text.data.trim() === "") {{
      text = walk.nextNode();
    }}
    if (text === null) {{
      return null;
    }}
    const range = document.createRange();
    const from = text.data.length - text.data.trimStart().length;
    range.setStart(text, from);
    range.setEnd(text, from + 1);
    const box = range.getBoundingClientRect();
    const set = getComputedStyle(text.parentElement);
    pen.font = `${{set.fontStyle}} ${{set.fontWeight}} ${{set.fontSize}} ${{set.fontFamily}}`;
    return {{ left: box.left, base: box.bottom - pen.measureText("x").fontBoundingBoxDescent }};
  }};
  // What a row's words are set in, and whether they are drawn at all: words kept for a
  // screen reader take a pixel.
  const told = (each) => {{
    if (each === null) {{
      return null;
    }}
    const set = getComputedStyle(each);
    const box = each.getBoundingClientRect();
    const words = [...linedOf(each).querySelectorAll(":scope > .w")].map((word) => {{
      const at = word.getBoundingClientRect();
      const room = linedOf(each).getBoundingClientRect();
      return at.right <= room.right + 1 && at.bottom <= room.bottom + 1;
    }});
    return {{
      box: boxOf(each), lines: linesOf(each), cut: cutOf(each), clamped: clampedOf(each),
      words: wordsOf(each), cuts: cutBy(each), ends: endsOf(each), first: firstOf(each),
      drawn: box.width > 2 && box.height > 2, parts: words, rested: each.title,
      capitals: set.textTransform !== "none", tracked: set.letterSpacing !== "normal",
      ...inkOf(each),
    }};
  }};
  const rows = [...tree.querySelectorAll("[role=treeitem]")].map((row) => {{
    const line = row.firstElementChild;
    const [mark, name, says, on, when] = ["g", "name", "says", "on", "when"].map((part) =>
      line.querySelector(`:scope > .${{part}}`));
    const drawing = mark.firstElementChild;
    const strip = row.querySelector(":scope > .cells");
    const marks = strip === null ? null : {{
      box: boxOf(strip),
      all: [...strip.querySelectorAll("a")].map((each) => each.dataset.cell),
      shown: [...strip.querySelectorAll("a")].filter((each) => each.checkVisibility())
        .map((each) => ({{ cell: each.dataset.cell, box: boxOf(each), drawn: each.className }})),
      rest: strip.querySelector(".rest").checkVisibility()
        ? strip.querySelector(".rest").textContent : "",
    }};
    return {{
      id: row.dataset.id,
      kind: ["cell", "fold", "machine", "builder", "balance", "spend"]
        .find((kind) => row.classList.contains(kind)),
      level: Number(row.getAttribute("aria-level")),
      open: row.getAttribute("aria-expanded") === "true",
      tone: ["asks", "alert"].find((tone) => says?.classList.contains(tone)) ?? "",
      box: boxOf(line),
      mark: drawing === null ? null : boxOf(drawing),
      ring: [...(drawing?.querySelectorAll(".ring") ?? [])]
        .map((each) => getComputedStyle(each).stroke)[0] ?? "",
      name: told(name), says: told(says), on: told(on), when: told(when), marks,
    }};
  }});
  const set = setOf();
  const probe = document.body.appendChild(document.createElement("i"));
  probe.style.cssText = "font-family: var(--serif); color: var(--text)";
  [set.serif, set.text] = [getComputedStyle(probe).fontFamily, getComputedStyle(probe).color];
  probe.style.color = "var(--person)";
  set.person = getComputedStyle(probe).color;
  probe.remove();
  return {{
    rows,
    tree: boxOf(tree),
    title: boxOf(document.querySelector("#title")),
    page: boxOf(document.querySelector(".page")),
    across: [root.scrollWidth, root.clientWidth],
    target: Number.parseFloat(getComputedStyle(root).getPropertyValue("--target")),
    rem: Number.parseFloat(getComputedStyle(root).fontSize),
    set,
  }};
}}"""


def at_rest(row: Reading) -> bool:
    """Say whether `row` shows what a row at rest does: it is shut, or a fold, which holds none."""
    return not row["open"] or row["kind"] == "fold"


def spread(measures: list[float]) -> float:
    """Give how far apart the least and the most of `measures` stand; nothing for none."""
    return max(measures) - min(measures) if measures else 0


def grid_faults(read: Reading) -> list[str]:
    """Say where the list is off its one grid, each line of it held to a pixel.

    Every mark of the list's own rows stands on one vertical line and the first letter of
    each row on the next; every age, a row's inside a thing open too, ends on the list's far
    edge, and every machine a cell's row names ends on one edge before them. No row runs
    past the list's sides, and the page never scrolls sideways.
    """
    rows: list[Reading] = read["rows"]
    own = [row for row in rows if row["level"] == 1]
    left, _, right, _ = read["tree"]
    # A machine's or a builder's row leads with what it says, and every other with its name.
    leads = [row["says" if row["kind"] in ("machine", "builder") else "name"] for row in own]
    lines = {
        "marks stand": [(row["mark"][0] + row["mark"][2]) / 2 for row in own if row["mark"]],
        "first letters start": [each["first"]["left"] for each in leads if each["first"]],
        "ages end": [row["when"]["box"][2] for row in rows if row["when"]],
        "machines end": [row["on"]["box"][2] for row in rows if row["on"]],
    }
    faults = [
        f"the {what} from {min(at)} px to {max(at)}, on no one line"
        for what, at in lines.items()
        if spread(at) > HAIR
    ]
    ages = lines["ages end"]
    if ages and abs(max(ages) - right) > HAIR:
        faults.append(f"the ages end at {max(ages)} px and the list at {right}")
    faults += [
        f"{row['id']}: runs past the list's sides, {row['box']} in {read['tree']}"
        for row in rows
        if row["box"][0] < left - NEAR or row["box"][2] > right + NEAR
    ]
    scrolled, across = read["across"]
    if scrolled > across:
        faults.append(f"the page is {scrolled} px wide in a window of {across}")
    return faults


def wrap_faults(row: Reading, what: str, lines: int) -> list[str]:
    """Say where the `what` of `row` is cut before it has wrapped to `lines`, or inside a word.

    Its words are parts of their own, which its last line shows whole or hides whole: those
    shown are the first of them, and where any is hidden the thing stands `lines` tall.
    """
    said: Reading = row[what]
    parts: list[bool] = said["parts"]
    shown = sum(parts)
    faults = []
    if said["lines"] > lines:
        faults.append(f"{row['id']}: its {what} takes {said['lines']} lines, over {lines}")
    if shown < len(parts) and said["lines"] < lines:
        faults.append(f"{row['id']}: its {what} is cut on {said['lines']} line, with room to wrap")
    if parts[:shown] != [True] * shown or (parts and shown == 0):
        faults.append(f"{row['id']}: its {what} hides a word before one it shows: {parts}")
    if said["cut"]:
        faults.append(f"{row['id']}: its {what} is cut at its side, inside a word")
    return faults


def asks_faults(row: Reading, set_in: Reading) -> list[str]:
    """Say where a cell's row that asks, or is stuck, isn't one entry read down.

    Its name leads; under it, on the name's own edge, what it asks: smaller and lighter
    than the name, upright since it is read, in the words' ink, the ring of its mark
    wearing the colour, on two lines at the most and cut only after them; and no machine.
    """
    name, says = row["name"], row["says"]
    faults = wrap_faults(row, "says", ASK_LINES)
    if says["box"][1] < name["box"][3] - NEAR or abs(says["box"][0] - name["box"][0]) > NEAR:
        faults.append(f"{row['id']}: what it asks, {says['box']}, isn't under its name")
    if says["px"] > name["px"] - 1 or says["weight"] >= name["weight"]:
        faults.append(
            f"{row['id']}: what it asks is {says['px']} px at {says['weight']}, no smaller "
            f"and lighter than its name's {name['px']} at {name['weight']}"
        )
    if not says["upright"] or says["ink"] != set_in["text"]:
        faults.append(f"{row['id']}: what it asks is aside, or in {says['ink']}, no words' ink")
    if row["tone"] == "asks" and row["ring"] != set_in["person"]:
        faults.append(f"{row['id']}: its mark is ringed in {row['ring']!r}, not who must act's")
    if row["on"] is not None:
        faults.append(f"{row['id']}: a row that asks names a machine")
    return faults


def entry_faults(read: Reading) -> list[str]:
    """Say where a cell's row at rest isn't set as the list sets one.

    Its name is whole on a line, wraps to a second before it is ever cut and is cut only
    at a word's end; its mark stands on its name's first line; its age is small, in the
    mono, on that line's baseline. One that asks is an entry read down (`asks_faults`); one
    that asks nothing draws no phrase, but for what a cell spent, which is a figure.
    """
    faults: list[str] = []
    set_in: Reading = read["set"]
    rows: list[Reading] = read["rows"]
    for row in rows:
        if row["kind"] != "cell" or not at_rest(row):
            continue
        name, says, when = row["name"], row["says"], row["when"]
        faults += wrap_faults(row, "name", NAME_LINES)
        if row["tone"]:
            faults += asks_faults(row, set_in)
        elif says["drawn"] and "spend/" not in row["id"]:
            faults.append(f'{row["id"]}: a row that asks nothing draws "{says["words"]}"')
        first = name["box"][1] + tall(name["box"]) / name["lines"] / 2
        if abs(middle(row["mark"]) - first) > NEAR + 1:
            faults.append(
                f"{row['id']}: its mark's middle is at {middle(row['mark'])} px and its "
                f"name's first line's at {first}"
            )
        if when is None:
            continue
        if abs(when["first"]["base"] - name["first"]["base"]) > NEAR:
            faults.append(
                f"{row['id']}: its age stands on {when['first']['base']} px and its name's "
                f"first line on {name['first']['base']}"
            )
        if when["px"] > set_in["small"] + SAME or when["face"] != set_in["mono"]:
            faults.append(f"{row['id']}: its age is {when['px']} px in {when['face']}")
    return faults


def voice_faults(read: Reading) -> list[str]:
    """Say what the list sets out of its one voice.

    Every name and every sentence is in the page's reading face, in the case it was
    written in and tracked no wider; the mono is for figures and a machine's name: an
    age, a machine and what a cell spent.
    """
    faults: list[str] = []
    set_in: Reading = read["set"]
    rows: list[Reading] = read["rows"]
    for row in rows:
        machine = row["kind"] in ("machine", "builder")
        figure = "spend/" in row["id"]
        said = {"name": not machine, "says": not figure, "on": False, "when": False}
        for what, read_in_words in said.items():
            each = row[what]
            if each is None or not each["drawn"]:
                continue
            face = set_in["serif" if read_in_words else "mono"]
            if each["face"] != face:
                faults.append(f"{row['id']}: its {what} is set in {each['face']}, not {face}")
            if each["capitals"] or each["tracked"]:
                faults.append(f"{row['id']}: its {what} is set in capitals or tracked out")
    return faults


def strip_faults(read: Reading) -> list[str]:
    """Say where a group's marks aren't its cells, one each, on one line.

    The marks its line shows and those it counts instead come to the cells it says it
    stands for; those shown stand on one line, a pitch apart, after its count and before
    its age, inside its own line.
    """
    faults: list[str] = []
    rows: list[Reading] = read["rows"]
    for row in rows:
        marks: Reading | None = row["marks"]
        if marks is None:
            continue
        shown: list[Reading] = marks["shown"]
        said = int(str(row["says"]["words"]).split()[0].replace(",", ""))
        rest = int(str(marks["rest"]).lstrip("+") or 0)
        if len(shown) + rest != said or len(marks["all"]) != said:
            faults.append(
                f"{row['id']}: {len(shown)} marks and {rest} counted, of {len(marks['all'])} "
                f"drawn, for {said} cells"
            )
        if [each["cell"] for each in shown] != marks["all"][: len(shown)]:
            faults.append(f"{row['id']}: the marks it shows aren't the first it lists")
        boxes = [each["box"] for each in shown]
        steps = [after[0] - before[0] for before, after in pairwise(boxes)]
        if spread([box[1] for box in boxes]) > HAIR or spread(steps) > HAIR:
            faults.append(f"{row['id']}: its marks stand on no one line, a pitch apart: {steps}")
        strip: Box = marks["box"]
        ends = row["when"]["box"][0] if row["when"] else row["box"][2]
        if strip[0] < row["says"]["box"][0] or strip[2] > ends + NEAR:
            faults.append(f"{row['id']}: its marks, {strip}, run under its count or its age")
        if strip[1] < row["box"][1] - NEAR or strip[3] > row["box"][3] + NEAR:
            faults.append(f"{row['id']}: its marks, {strip}, stand off its line, {row['box']}")
    return faults


def measure_faults(read: Reading, most_rem: float) -> list[str]:
    """Say where the list's measure isn't the page's, to `most_rem`, from the title's edge."""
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
    return faults
