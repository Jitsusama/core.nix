# Research on Writing That Lands, for the Four-Model Trial

A carrier branch, never merged. It holds the research one helper cell did for the trial
of four models across the person's system (quest QEST-20261215-NW0KRT): what is known about
writing that a tired reader understands, follows and finishes, at every length from one
line to a long document, and what that means for how a model should speak to him.

The short answer is in the first paragraph of `research-writing/research.md`. A reader
follows a text that says its point first, in words they already hold, with each
sentence starting from the last and the reasons left in. What loses them is density,
private words and facts cut loose from their reasons, more than length. And an easy
text can still be an empty one, so ease has to be measured beside what the reader can
answer afterwards.

## What Is Here

Everything is under `research-writing/`.

- `research.md`: the research, as nine questions. Each opens with its finding, then
  gives the studies with what was measured and on whom, how strong the evidence is,
  where sources disagree and which to trust.
- `bibliography.md`: every source with its link and the kind of evidence it is.
- `rubric.md`: eighteen properties of writing that lands, each with its definition, its
  sources, how a script counts it, how a cold reader judges it, and what failing looks
  like at four levels of detail.
- `measure.py`: the script counts for the rubric, as flags. Python only, no
  dependencies. `python3 measure.py reply.md`.
- `guards.md`: five short standing instructions of different kinds for the trial to
  test on the four models, each with a variant that adds two worked examples, and the
  model maker's own text as a reference arm.
- `surfaces.md`: what each surface of the system must do, from the status strip to a
  web page, with a budget and a test for each.
- `audit.md`: the person's own writing standards against the research: what it supports,
  what is missing, and where they pull against it.

## How Far to Trust It

Strength is said in three words throughout: replicated, single and lore. About 125
sources were read from their abstracts or full text; the few cited from memory are
marked in the bibliography with a dagger. Most experiments were on students reading
school texts. None tests an expert reading status messages from an assistant, and none
tests an instruction paragraph's effect on a model's readability with human readers.
The trial this branch serves is closer to the real case than anything published.

Nothing here is private: every example is made up, and the sources are published work.
