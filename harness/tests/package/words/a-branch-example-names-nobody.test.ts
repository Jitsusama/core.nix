/**
 * The branch skill's examples sit under a placeholder, and the
 * prefix it teaches is the person's own on the remote in hand.
 *
 * The skill's example was once a branch under one person's first
 * name, with the prefix taken from GitHub's login whatever the
 * remote. Sessions copied the example: seven of their branches were
 * counted under that name on a remote where the prefix is other
 * people's too, left standing, since what clears a person's spent
 * branches there reads only that person's own prefixes. An example
 * is read as the thing to type, so it names nobody, and the skill
 * sends a reader to what the repository says before any forge.
 *
 * The skill is reached by path, which a run of the changed tests
 * alone doesn't follow, so its words are held here.
 */

import { readFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";

const SKILL = join(
	import.meta.dirname,
	"../../../skills/git-branch-convention/SKILL.md",
);

/** The skill's part on naming, as one line, up to its next part. */
const skill = readFileSync(SKILL, "utf8");
const from = skill.indexOf("\n## Naming\n");
const naming = skill
	.slice(from, skill.indexOf("\n## ", from === -1 ? 0 : from + 1))
	.replace(/\s*\n\s*/g, " ");

/** The prefix of each code span shaped as a branch is: prefix/what-it-does. */
const prefixes = [...naming.matchAll(/`([a-z0-9-]+)\/[a-z0-9-]+`/g)].map(
	(span) => span[1],
);

/** The sentence that gives the command asking GitHub who is signed in. */
const asksGitHub =
	naming
		.split(/(?<=\.) (?=[A-Z])/)
		.find((one) => one.includes("gh api user")) ?? "";

describe("the branch skill's naming", () => {
	it("is found with its examples, so the rest passes on no empty list", () => {
		expect(from, "the part on naming").toBeGreaterThan(-1);
		expect(prefixes.length, "its branch examples").toBeGreaterThanOrEqual(3);
		expect(asksGitHub, "its sentence on GitHub's login").not.toBe("");
	});

	it("puts every example under the placeholder, never a person's name", () => {
		expect(prefixes.filter((one) => one !== "username")).toEqual([]);
	});

	it("says whose the prefix is, and reads the repository's word first", () => {
		expect(naming).toContain("the person's own on that remote");
		expect(naming).toContain(
			"Where the repository's guide or its own convention skill says what the prefix is, take it from there.",
		);
	});

	it("names GitHub's login only as the way on GitHub", () => {
		expect(asksGitHub).toMatch(/^On GitHub, where neither says,/);
	});

	it("tells a reader not to copy an example's prefix", () => {
		expect(naming).toContain("Do not copy it from an example");
	});
});
