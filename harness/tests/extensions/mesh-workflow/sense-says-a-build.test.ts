/**
 * mesh_sense says how a cell is told that green moved, and that a
 * machine's node runs a build that holds a merge.
 *
 * A writer that landed a merge waits on two things before it can prove
 * the merge live: mycelium's green ref moving, and a machine's node
 * taking a build made from the merge or a later commit. The node
 * senses both, yet the tool's words named neither, so the writer asked
 * the remote in a loop, which the shell refuses. A cell writes only
 * what the tool's words show it, so they show both wants and where
 * each stops.
 */
import { describe, expect, it } from "vitest";
import { SENSE_SAYS } from "../../../extensions/mesh-workflow/tools/sense-words.ts";
import { senseRefusal } from "../../../lib/mesh/sense.ts";

/** A want as the words show it, with a machine and a time in it. */
function filled(shown: string): string {
	return shown
		.replace("NODE", "tern")
		.replace("NAME", "skiff")
		.replace("TIME", "2026-12-18T07:18:38Z");
}

describe("what mesh_sense says of a ref a table names beside main", () => {
	const says = SENSE_SAYS.description;

	it("shows the want for mycelium's green, one the client takes", () => {
		const shown = "refs/core/mycelium/green on=head";

		expect(says).toContain(`\`${shown}\``);
		expect(senseRefusal(shown)).toBeUndefined();
	});

	it("says the shape is there only where the machine's table names the ref", () => {
		expect(says).toContain("`refs/WORD/FIRST/SECOND`");
		expect(says).toMatch(/one the table doesn't name is refused at the want/u);
	});
});

describe("what mesh_sense says of a machine's node running a build", () => {
	const says = SENSE_SAYS.description;

	it.each([
		[
			"one machine",
			"machines/NODE/NAME on=revision into=revision revision=TIME..",
		],
		[
			"any machine a node lists",
			"machines/NODE on=revision into=revision revision=TIME..",
		],
	])("shows the want for %s, one the client takes", (_, shown) => {
		expect(says).toContain(`\`${shown}\``);
		expect(senseRefusal(filled(shown))).toBeUndefined();
	});

	it("says what TIME is, and where it is exact", () => {
		expect(says).toMatch(
			/TIME is the merge commit's committer time in UTC to the second, as `2026-12-18T07:18:38Z`/u,
		);
		expect(says).toMatch(
			/exact for builds of main, whose commits' times only rise/u,
		);
		expect(says).toMatch(/not for a node built from a branch/u);
	});

	it("says which machine NODE is, by a cell's own machine alone", () => {
		expect(says).toMatch(
			/NODE the machine whose node keeps the record, as a cell's own machine keeps its own \(`machines\/NAME\/NAME`\)/u,
		);
	});

	it("says a node that doesn't take revision refuses the want, and what to do then", () => {
		expect(says).toMatch(
			/a node that doesn't yet take `revision` refuses the want/u,
		);
		expect(says).toMatch(/`mycelium stood NAME` once, not a loop/u);
	});

	it("says a machine whose record says no revision is never told of", () => {
		expect(says).toMatch(
			/A machine whose record says no `revision` is never told of/u,
		);
	});
});
