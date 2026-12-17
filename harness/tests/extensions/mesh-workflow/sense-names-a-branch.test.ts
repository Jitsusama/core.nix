/**
 * mesh_sense says how a branch is sensed by its name.
 *
 * Five cells asked for it on 16 December, each watching a branch of
 * its own by `git ls-remote` on a timer: did my push land, is the
 * merged branch gone. The node takes the unit where its table says
 * it, and a cell reaches for it only where the tool's own words
 * spell it: the unit, that it is named whole, since the node tells a
 * named branch to no sense above it, and how a branch the repository
 * doesn't hold is told, which is what a cell waiting for one to go
 * waits on. Two things a cell meets on the day it fails are said
 * too: which names can be sensed at all, so a refused want isn't
 * taken for a typo, and that a first reading comes a round later, so
 * an empty read isn't taken for a dead sense.
 */
import { describe, expect, it } from "vitest";
import { SENSE_SAYS } from "../../../extensions/mesh-workflow/tools/sense-words.ts";
import { senseRefusal } from "../../../lib/mesh/sense.ts";

describe("what mesh_sense says of a branch by its name", () => {
	const says = SENSE_SAYS.description;

	it("spells its unit, with one as a cell would write it", () => {
		expect(says).toContain("`refs/WORD/heads/NAME`");
		expect(says).toContain("`refs/core/heads/someone/a-branch on=head`");
	});

	it("shows a want this harness sends on to the node", () => {
		const shown = /`(refs\/core\/heads\/[^`]+)`/u.exec(says)?.[1] ?? "";

		expect(senseRefusal(shown)).toBeUndefined();
	});

	it("offers it in the line a session reads before the tool is loaded", () => {
		expect(SENSE_SAYS.promptSnippet).toContain(
			"a branch's head, main's or one by its name",
		);
		expect(says.slice(0, 400)).toContain(
			"a branch's head, main's or one by its name",
		);
	});

	it("says it is sensed by its whole name and never from above", () => {
		expect(says).toMatch(/by its whole name, never from above/u);
	});

	it("says which names can be sensed, and what serves the rest", () => {
		expect(says).toMatch(
			/one to four `\/`-parts of letters, digits, `\.`, `_` and `-`/u,
		);
		expect(says).toMatch(/any other branch is still read with git/u);
	});

	it("says how one the repository doesn't hold is told", () => {
		expect(says).toMatch(
			/one the repository doesn't hold is told with a head of forty zeros/u,
		);
	});

	it("says a first reading comes a round later, and what waits for it", () => {
		expect(says).toMatch(
			/its first reading comes with the reader's next round, a minute or so on, which `wait` hands over/u,
		);
	});

	it("still says the main branch's unit and their one field", () => {
		expect(says).toContain("`refs/WORD/main`");
		expect(says).toMatch(/Their one field: head \(the commit, in hex\)/u);
	});
});
