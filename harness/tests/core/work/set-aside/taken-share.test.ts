/**
 * Which of the trees past their days one run takes: its share of
 * reads, whose turn it is, its minutes, the mark that keeps two sweeps
 * from taking at once, and where it stands down.
 */

import { mkdirSync, readdirSync, rmSync, utimesSync } from "node:fs";
import { join } from "node:path";
import { expect, it } from "vitest";
import { sweepSetAside } from "../../../../lib/core/work/set-aside/taken.ts";
import { SWEEP_NUMBERS } from "../../../../lib/core/work/sweep-numbers.ts";
import { aside, cutTree, HOUR_MS, writtenLater } from "./support/cut-aside.ts";
import { ask, benches, there } from "./support/taking.ts";

const cut = benches();

it("takes nothing while another sweep's mark stands, and takes over one a dead take left", async () => {
	const { at, tree } = await cut();
	const stands = aside(at, tree);
	const mark = join(at.keptOut, ".taking");
	mkdirSync(mark, { recursive: true });

	const held = await sweepSetAside(ask(at));
	const long = new Date(Date.now() - 2 * HOUR_MS);
	utimesSync(mark, long, long);
	const after = await sweepSetAside(ask(at));

	expect(held.took).toBeUndefined();
	expect(held.stoodDownFor).toBe("another sweep taking them");
	expect(after.took?.map((took) => took.path)).toEqual([stands]);
	expect(readdirSync(at.keptOut)).toEqual([]);
});

it("takes its share of the trees past their days, and says how many it left", async () => {
	const { at, tree } = await cut();
	aside(at, tree);
	for (let more = 0; more < SWEEP_NUMBERS.setAsideTakes; more++) {
		aside(at, await cutTree(at, `snapshot-more-${more}`));
	}

	const said = await sweepSetAside(ask(at));

	expect(said.took).toHaveLength(SWEEP_NUMBERS.setAsideTakes);
	expect(said.left).toBe(1);
	expect(readdirSync(at.stranded)).toHaveLength(1);
});

it("reads its share of trees whether or not they go, beginning with another each run", async () => {
	const { at, tree } = await cut();
	const all = [aside(at, tree)];
	for (let more = 0; more < SWEEP_NUMBERS.setAsideTakes; more++) {
		all.push(aside(at, await cutTree(at, `snapshot-more-${more}`)));
	}
	// Each stays, and only a walk of it says so.
	for (const stands of all)
		mkdirSync(join(stands, "sub/.git"), { recursive: true });

	const first = await sweepSetAside(ask(at, { turn: 0 }));
	const second = await sweepSetAside(ask(at, { turn: 1 }));

	const sorted = [...all].sort();
	expect(first.kept?.map((kept) => kept.path)).toEqual(sorted.slice(0, 3));
	expect(first.left).toBe(1);
	expect(second.kept?.map((kept) => kept.path)).toEqual(sorted.slice(1, 4));
	expect(second.left).toBe(1);
});

it("says a tree two looks at its top show is no checkout, at no cost to its share", async () => {
	const { at, tree } = await cut();
	const whole = aside(at, tree);
	rmSync(join(whole, ".git-was"));
	for (let more = 0; more < SWEEP_NUMBERS.setAsideTakes; more++) {
		aside(at, await cutTree(at, `snapshot-more-${more}`));
	}

	const said = await sweepSetAside(ask(at));

	expect(said.kept).toEqual([
		{
			path: whole,
			why: "it holds no `.git-was` file to say when its checkout began, so it stays whole",
		},
	]);
	expect(said.took).toHaveLength(SWEEP_NUMBERS.setAsideTakes);
	expect(said.left).toBeUndefined();
});

it("begins no tree once its minutes are spent, and says how many it left", async () => {
	const { at, tree } = await cut();
	const stands = aside(at, tree);

	const said = await sweepSetAside(ask(at, { withinMs: -1 }));

	expect(said.took).toBeUndefined();
	expect(said.left).toBe(1);
	expect(there(stands)).toBe("there");
});

it("gives up a tree it is reading when told to stand down, moving nothing and removing nothing", async () => {
	const files: Record<string, string> = {};
	for (let file = 0; file < 200; file++) files[`src/f${file}.ts`] = `${file}\n`;
	const { at, tree } = await cut(files);
	writtenLater(join(tree, "notes.md"), "written by a reader\n");
	const stands = aside(at, tree);
	let asked = 0;

	const said = await sweepSetAside(
		ask(at, {
			standsDownFor: () => {
				asked += 1;
				return asked > 1 ? "a switch to a new system" : undefined;
			},
		}),
	);

	expect(said.took).toBeUndefined();
	expect(said.kept).toEqual([
		{
			path: stands,
			why: "the run stopped for a switch to a new system while it was read, so it stays for a later run",
		},
	]);
	expect(there(join(stands, "notes.md"))).toBe("there");
	expect(there(join(stands, "src/f0.ts"))).toBe("there");
});

it("pauses before each tree it reads to take, and takes nothing more once told to stand down", async () => {
	const { at, tree } = await cut();
	const first = aside(at, tree);
	const second = aside(at, await cutTree(at, "snapshot-b"));
	let paused = 0;
	let asked = 0;

	const said = await sweepSetAside(
		ask(at, {
			between: async () => {
				paused += 1;
			},
			standsDownFor: () => {
				asked += 1;
				return asked > 1 ? "a switch to a new system" : undefined;
			},
		}),
	);

	expect(said.took?.map((took) => took.path)).toEqual([first]);
	expect(said.stoodDownFor).toBe("a switch to a new system");
	expect(paused).toBe(1);
	expect(there(second)).toBe("there");
});
