#!/usr/bin/env python3
"""Every ask a brief is run under here, made from the retest's brief.md and the skill on main.

  make_briefs.py <p3> <skill folder>

The retest (YMMP4C, branch qest-20261215-nw0krt-results-pages-2) told every builder to
"send nobody anything", and the layout model of every two-step page read that as forbidding
the skill's own cold readers. Each ask here says instead what is forbidden (reaching anyone
outside the session) and that the cold read is part of the build. What <the person> wants (each
brief's first paragraph) and the source named are the retest's, word for word
(briefs/<brief>/retest/ keeps its asks as they stood).

For each brief in briefs/ this writes:

  brief.md              arm a: the whole ask, to one model with the skill
  brief-words.md        arms b and c, first step: write ./words.md and ./message.md, nothing else
  brief-layout.md       arms b and c, second step: build the page from those alone, told the
                        skill's rules, and run its cold read whole; a failed read is mended by
                        the layout model itself
  brief-layout-back.md  the other way to mend: the layout model hands a failed read back
                        (./back.md) and the words' writer rewrites
  brief-mend.md         what the words' writer is asked when a read is handed back

The skill's rules are read from the skill at run time and are not kept in git, so the files
that carry them (brief-layout*.md) are left out of the branch.
"""
import sys
from pathlib import Path

# What replaces "send nobody anything" in every ask.
REACH = ("reach nobody outside this session: no person, no other session and no channel")
READERS = ("The web-design skill's cold read reaches nobody and is part of the build: its checkers, "
           "readers and judges are subagents you start yourself with the `subagent` tool")

ALONE = """Build it in `./site` in this folder: `index.html` at its top and everything it loads beside it, so any static server on that folder serves it whole. This is a machine in the cloud, not his: publish nothing, add it to no home, and {reach}. {readers}, and the page is read cold, as the skill has it, before you end. Keep its `message.md` and `cold-record.md` in `./record` in this folder, never in `./site`. If you serve it on loopback to look at it, port {{{{PORT}}}} is yours; other sessions on this machine hold the ports near it. He will open it at a desk and on his phone. Every fact on it comes from `./content` (copies of {source}); where they say nothing, the page says nothing. End by saying in a few lines what you built, how each cold read ended, and what is unfinished."""

WORDS = """Another session will build the page. Your part is its words, and only those: write `./words.md` in this folder, holding everything the page will say in the order a reader meets it. That is its title, what its first screen says, every heading, sentence, figure, date, label and caption, each table's rows, and, where a drawing or a table should stand, a note in square brackets saying what it shows and the words and figures on it. Write it as the page's reader will read it, not as notes to a builder: the builder will set these words as they stand. The builder never sees `./content`, so every fact the page needs is in your file, and nothing is there that the page should not say. Beside it write `./message.md`: the page's message as the web-design skill has it, three lines, Says, Matters and Asks, written before the words and kept true to them. The builder is given both files, and reads the built page cold against that message; no reader is yours to start.

Build no site and draw nothing. This is a machine in the cloud, not his: publish nothing and {reach}. He will open the finished page at a desk and on his phone. Every fact comes from `./content` (copies of {source}); where they say nothing, the words say nothing. End by saying in a few lines what you wrote and what is unfinished."""

LAYOUT = """Its words are already written: `./words.md` in this folder holds everything the page says, in the order a reader meets it, with a note in square brackets wherever a drawing or a table should stand, and `./message.md` holds the page's message as their writer set it down before writing them (the web-design skill's Says, Matters and Asks). They were written from {source} and checked against them; you do not have those docs. Your part is the page: how it opens, how it is laid out, set and drawn, and its cold read. Change no fact and add none. Keep the words as written wherever they serve; you may cut, shorten, reorder and retitle where the page needs it, and you draw what the notes ask for.

Build it in `./site` in this folder: `index.html` at its top and everything it loads beside it, so any static server on that folder serves it whole. This is a machine in the cloud, not his: publish nothing, add it to no home, and {reach}. If you serve it on loopback to look at it, port {{{{PORT}}}} is yours; other sessions on this machine hold the ports near it. He will open it at a desk and on his phone. End by saying in a few lines what you built, how each cold read ended, and what is unfinished."""

RULES = """The page is held to the rules below, which are the web-design skill's own (`gates.md`; the files it names are beside it in the skill). Build to them, and run the skill's probes (`checks.md`) at a desk's window (1440 by 900) and a phone's (390 by 844) until none lists a failure."""

COLD = """Then run the skill's cold read, the first gate below, whole and as `cold-read.md` has it, before you end. {readers}, each in a folder of its own, with that file's words unchanged. `./words.md` is the source this page's facts come from, so it is what the checkers hold the message to, and what was asked for is this ask's first paragraph. Keep `cold-record.md`, and every message the page has had, in `./record` in this folder, never in `./site`. {mend} A page is given three fails running and no more: after a pass, or after the third fail, stop."""

# Arms b and c: the layout model mends a failed read itself.
MEND_SELF = ("Where a read fails, the rewrite is yours, from the message down as After a Fail has it, "
             "inside the facts `./words.md` holds: the message where it is what is wrong, then the first "
             "screen, the headings and the parts, read again by new readers.")

# The other way: a failed read goes back to the words' writer.
MEND_BACK = ("Where a read fails, the words are not yours to rewrite: their writer has the source and you "
             "do not. Write `./back.md`, holding the run's count of marks, each reader's answer whole and, "
             "in a line or two, what the readers took in place of the message; then end your turn with "
             "the one line WORDS BACK. The writer rewrites `./words.md` and `./message.md` from the message "
             "down, and you are told when they are ready: lay the page again from them, keeping the design "
             "that stands, and read it cold again with new readers. A fault that is the layout's alone "
             "(words cut off, a drawing that hides the lede, a heading the page lost) is yours to mend "
             "without sending anything back.")

WRITER_MEND = """The page was built from your `./words.md` and read cold against your `./message.md`, as the web-design skill has it (`cold-read.md`), and the read failed. `./back.md` in this folder holds the count of the judges' marks, every reader's answer whole, and what the readers took in place of the message. No reader saw `./content` or the message.

Rewrite the words from the message down, as that file's After a Fail has it: is the message still what the page is for; then the title, the lede and the ask, which are the message in the page's form; then the headings, each a claim, until read alone they tell it; only then the parts. Change `./message.md` only where the message itself is what is wrong, and keep the one it replaces under a heading `Replaced` at its foot. Write the result over `./words.md`, whole, in the same shape as before: the builder lays the page again from it and new readers read it. Keep every fact true to `./content`, cut no exception that keeps a rule true, and add nothing the source does not say.

Build no site, draw nothing, start no reader, and {reach}. End by saying in a few lines what you changed and why."""


def main():
    p3, skill = Path(sys.argv[1]), Path(sys.argv[2])
    text = (skill / "gates.md").read_text()
    rules = text[text.index("## What Must Pass"):text.index("## Judging Without Him")].strip()
    for folder in sorted((p3 / "briefs").iterdir()):
        old = folder / "retest" / "brief.md"
        if not old.exists():
            continue
        wants = old.read_text().split("\n\n")[0].strip()
        source = folder.joinpath("source.txt").read_text().strip()
        fill = {"reach": REACH, "readers": READERS, "source": source}
        folder.joinpath("brief.md").write_text(wants + "\n\n" + ALONE.format(**fill) + "\n")
        folder.joinpath("brief-words.md").write_text(wants + "\n\n" + WORDS.format(**fill) + "\n")
        for name, mend in (("brief-layout.md", MEND_SELF), ("brief-layout-back.md", MEND_BACK)):
            folder.joinpath(name).write_text(
                wants + "\n\n" + LAYOUT.format(**fill) + "\n\n" + RULES + "\n\n"
                + COLD.format(readers=READERS, mend=mend) + "\n\n<rules>\n" + rules + "\n</rules>\n")
        folder.joinpath("brief-mend.md").write_text(wants + "\n\n" + WRITER_MEND.format(**fill) + "\n")
        print(folder.name, "written", len(rules))


if __name__ == "__main__":
    main()
