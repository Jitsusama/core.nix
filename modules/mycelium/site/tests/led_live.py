"""What an opened cell leads with and says aside, as the fleet's live cases hold it.

He read a cell open on his fleet and found what it asked of him the smallest words there,
under ties, a folder and turns set as large as its title. An opened cell is held here to
the order of the eye: its name whole and at one size, what it asks under it in the ink of
who must act, its ways out, what it holds, and last what is said aside, small and quiet: a
name cut at a word's end, its folder under its place, a note after a dot, and each name a
press where a press lands. What is read of the page is fleet_live.py's (BOX_READ), but for
the presses, which are asked of the window point by point (PRESS_READ). An ink is held
against the theme's own word for it, and a press against what a point of the window
answers to.

Each `..._faults` answers what is wrong, a line each, and nothing where all holds. They
read plain values and import no browser.
"""

from fleet_live import NEAR, READS, SAME, Box, Reading, box_faults, crosses, middle

# The press each name said aside in a thing open takes, as a finger or a pointer finds it.
# A press is as tall as a target under a finger, and under a pointer as the line's own
# pitch, about the middle of the name's words, or as tall as the words where they take more.
# Each name is brought into the window, since a point outside it answers to nothing, and
# asked at two points: just inside the top of that box, over its first word, and just
# inside its foot, under the first word of its last line. Each answers whether the thing at
# that point is the name's link, and else what it is. The boxes are told from the top of
# what scrolls, so two can be held apart.
PRESS_READ = f"""(found) => {{{READS}
  const box = document.querySelector(found);
  const set = setOf();
  const coarse = matchMedia("(pointer: coarse)").matches;
  const tall = coarse ? set.target : set.row;
  return {{
    coarse, tall,
    names: [...box.querySelectorAll(".aside a")].map((name) => {{
      name.scrollIntoView({{ block: "center" }});
      const range = document.createRange();
      range.selectNodeContents(name);
      const words = [...range.getClientRects()]
        .filter((each) => each.width > 0 && each.height > 0);
      const top = Math.min(...words.map((each) => each.top));
      const bottom = Math.max(...words.map((each) => each.bottom));
      const reach = Math.max(tall, bottom - top) / 2;
      const middle = (top + bottom) / 2;
      const last = words.filter((each) => each.bottom > bottom - 1)
        .reduce((one, other) => (other.left < one.left ? other : one));
      const at = (word, down) => {{
        const hit = document.elementFromPoint(word.left + word.width / 2, down);
        return hit?.closest("a") === name ? "" : `${{hit?.localName}}.${{hit?.className}}`;
      }};
      const sides = name.getBoundingClientRect();
      const scrolled = scrollY + box.scrollTop;
      return {{
        words: wordsOf(name),
        box: [sides.left, middle - reach + scrolled, sides.right, middle + reach + scrolled]
          .map((side) => Math.round(side * 10) / 10),
        top: at(words[0], middle - reach + 1),
        bottom: at(last, middle + reach - 1),
      }};
    }}),
  }};
}}"""

# The order an opened cell's parts come in under its name, by what each is: what it asks,
# its ways out, what it is for, its rows, and last what is said aside and its facts.
ORDER = ("ask", "ways", "for", "kid", "aside", "fact")
# The parts of it that are said aside: its plumbing, which is small and quiet.
ASIDE = ("aside", "fact")
# The rows of it that are a plan's, or count the rest of them: quiet as its plumbing is.
PLANS = ("document", "more")


def led_faults(read: Reading, *, desk: bool = True) -> list[str]:
    """Say where an opened cell doesn't lead with its name, what it asks and its ways out.

    The order of the eye: its name whole, at the title's one size wherever it is opened,
    which on a phone is between a row's and a desk's title;
    then what it asks at the reading size or over, upright and whole, since when after it
    and smaller; then its ways out; then what it holds, a plan's row no larger than the
    small step; and last what is said aside, each line and each name in it no larger than
    the small step and no heavier than the page's words, in the mono only where it names a
    place by identifiers, one line tall at a desk (`desk`), a name its line cuts cut at a
    word's end, a place's folder the line under it, and a note after a dot.
    """
    faults: list[str] = []
    kinds = [each["kind"] for each in read["parts"][1:]]
    ranks = [ORDER.index(kind) if kind in ORDER else -1 for kind in kinds]
    if -1 in ranks or ranks != sorted(ranks):
        faults.append(f"its parts come as {kinds}, not in the order of {ORDER}")
    name: Reading = read["name"]
    if name["cut"] or name["clamped"]:
        faults.append(f'its name is cut: "{name["words"]}"')
    large, body = read["set"]["large"], read["set"]["body"]
    title = (large + body) / 2 if read["set"]["phone"] else large
    if abs(name["px"] - title) > SAME:
        faults.append(f"its name is {name['px']} px, not the one size an opened cell's is, {title}")
    quiet: list[Reading] = [each["said"] for each in read["asides"]]
    quiet += [each for each in (read["stands"], read["fact"]) if each is not None]
    kept: list[Reading] = [kid for kid in read["kids"] if kid["kind"] in PLANS]
    quiet += [each for kid in kept for each in (kid["what"], kid["count"]) if each is not None]
    return faults + asked_faults(read, quiet) + aside_faults(read, quiet, desk=desk)


def asked_faults(read: Reading, quiet: list[Reading]) -> list[str]:
    """Say where what an opened cell asks isn't set to be read, over all that is said aside.

    At the reading size or over and no larger than its name, upright, whole, in the ink of
    who must act as the theme's own word draws it, no smaller than any of the `quiet`
    lines, and since when after it smaller than it is.
    """
    ask: Reading | None = read["ask"]
    if ask is None:
        return []
    faults: list[str] = []
    name: Reading = read["name"]
    ink = read["set"].get(ask["tone"])
    if ask["ink"] != ink:
        faults.append(
            f"what it asks is drawn in {ask['ink']}, not in the ink of who must act, {ink}"
        )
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

    Each, and each name a line said aside holds, is no larger than the small step and no
    heavier than the page's words; a line is one line at a desk (`desk`), in the mono only
    where it names a place or counts a plan's steps; a name cut is cut at a word's end; a
    place's folder is the line under it; and a note follows a dot.
    """
    faults: list[str] = []
    set_in: Reading = read["set"]
    asides: list[Reading] = read["asides"]
    names: list[Reading] = [each for line in asides for each in line["names"]]
    for each in quiet + names:
        said = f'"{each["words"][:40]}"'
        if each["px"] > set_in["small"] + SAME:
            faults.append(f"{said} is {each['px']} px, over the small step, {set_in['small']}")
        if each["weight"] > set_in["weight"]:
            faults.append(f"{said} is set at {each['weight']}, heavier than the page's words")
        if desk and each["lines"] != 1:
            faults.append(f"{said} takes {each['lines']} lines")
    coded = [line["said"] for line in asides if line["kind"] == "place"]
    coded += [kid["count"] for kid in read["kids"] if kid["count"] is not None]
    faults += [
        f'"{each["words"][:40]}" is set in {each["face"]}'
        for each in quiet
        if (each["face"] == set_in["mono"]) != (each in coded)
    ]
    for line in asides:
        faults += [fault for each in line["names"] for fault in cut_faults(each)]
        faults += folder_faults(line, set_in) + note_faults(line)
    return faults


def cut_faults(name: Reading) -> list[str]:
    """Say where a name said aside that its line cuts isn't cut at a word's end.

    A line hides a box whole and puts its ellipsis where the first one hidden began, so a
    name is cut at a word's end where each of its words is a box of its own, and inside a
    word only where the first alone is wider than the line.
    """
    if not name["cut"]:
        return []
    said = f'"{name["words"][:40]}"'
    words: list[str] = name["words"].split()
    boxed = [each.strip() for each in name["boxed"]]
    if boxed != words:
        whole = f"{len(boxed)} of its {len(words)} words are boxes a line can hide whole"
        return [f"{said} is cut wherever its line ends, inside a word as soon as not: {whole}"]
    faults: list[str] = []
    if name["cuts"] != "ellipsis":
        faults.append(f"{said} is cut with nothing drawn to say so")
    if name["shown"] == 0 and not name["first"]:
        faults.append(f"{said} is cut to no word at all")
    return faults


def folder_faults(line: Reading, set_in: Reading) -> list[str]:
    """Say where the folder a place is in isn't the line under it, quiet, cut at its start.

    What resting on a place says is said under it too, since a phone and the keys rest on
    nothing: one line, in the mono at the least size and the soft ink, and where it is too
    long cut at its start, since a path's end is what tells, with an ellipsis to say so.
    """
    # Resting on a cell's name says that name whole: only a place's says a folder.
    named = line["names"] if line["kind"] == "place" else []
    rested: list[str] = [each["title"] for each in named if each["title"]]
    folder: Reading | None = line["folder"]
    if folder is None:
        return [f'its folder, "{each}", is said only to a pointer at rest' for each in rested]
    if rested != [folder["words"]]:
        return [f'the line under its place reads "{folder["words"]}", not {rested}']
    faults: list[str] = []
    if folder["lines"] != 1:
        faults.append(f"its folder takes {folder['lines']} lines")
    if folder["px"] > line["said"]["px"] + SAME or folder["face"] != set_in["mono"]:
        faults.append(f"its folder is set at {folder['px']} px in {folder['face']}")
    if folder["ink"] != set_in["soft"]:
        faults.append(f"its folder is drawn in {folder['ink']}, not the soft ink")
    if middle(folder["box"]) <= middle(line["said"]["box"]):
        faults.append("its folder isn't under its place")
    if folder["cut"] and (folder["ends"], folder["cuts"]) != ([False, True], "ellipsis"):
        faults.append(
            f"its folder is cut, its ends drawn as {folder['ends']} by {folder['cuts']!r}: "
            f"not at its start by an ellipsis"
        )
    return faults


def note_faults(line: Reading) -> list[str]:
    """Say where the dot before a line said aside's note isn't drawn between it and its words.

    A note follows the words before it on its line after a dot, drawn between the two; one
    that leads its line follows nothing, so no dot leads it.
    """
    dot: Reading | None = line["dot"]
    if dot is None:
        return []
    said = f'"{line["said"]["words"][:40]}"'
    if dot["before"] is None:
        return [f"the note of {said} leads its line on a dot"] if dot["wide"] > NEAR else []
    if dot["wide"] <= NEAR:
        return [f"no dot is drawn before the note of {said}"]
    if dot["left"] < dot["before"] - NEAR or dot["right"] > dot["after"] + NEAR:
        between = f"the words before it, to {dot['before']}, and its note, from {dot['after']}"
        return [f"the dot of {said}, {dot['left']} px to {dot['right']}, isn't between {between}"]
    return []


def press_faults(read: Reading) -> list[str]:
    """Say where a name said aside doesn't take a press where one lands, or shares one.

    `read` is what each name answers at the top and the foot of its press (PRESS_READ): a
    target tall under a finger, the line's own pitch under a pointer. A press is the name's
    at both, and no two names' presses lie over each other.
    """
    names: list[Reading] = read["names"]
    faults = [
        f'a press {read["tall"]} px tall on "{each["words"][:40]}" lands at its {where} on '
        f"{each[where]}"
        for each in names
        for where in ("top", "bottom")
        if each[where]
    ]
    for at, one in enumerate(names):
        box: Box = one["box"]
        faults += [
            f'the press of "{one["words"][:40]}", {box}, lies over that of '
            f'"{other["words"][:40]}", {other["box"]}'
            for other in names[at + 1 :]
            if min(box[2], other["box"][2]) - max(box[0], other["box"][0]) > NEAR
            and min(box[3], other["box"][3]) - max(box[1], other["box"][1]) > NEAR
        ]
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
