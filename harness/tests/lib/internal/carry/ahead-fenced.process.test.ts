/**
 * A scratch's pass ahead packed and laid by commands in the agent
 * fence, as a node asks them: the node runs `pi-carry ahead` in the
 * fence its session runs in, where the harness's own state can't be
 * written. A pass takes a hold before it packs or lays and writes
 * down what it sent and which pass stands, so where none of that
 * can be written no pass is packed and none laid. The carry that
 * follows runs outside that fence, and packs its last pass and
 * places it by what those runs wrote down.
 *
 * The cases run what `pi-carry ahead` answers an ask with, the
 * trees' road it calls beside a pass as this machine has it, under
 * a machine's name and limits of their own: how its words are read
 * off a command line and which machine it runs on are its own
 * tests' to hold.
 */

import { cpSync, mkdirSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { CARRY, fencedHomes, fenceLaid } from "./support/fenced.ts";
import { wrote } from "./support/scratch-archive.ts";
import { ownIn } from "./support/sent-ahead.ts";

const QUEST = "QEST-20261218-FENCED";
const SESSION = "01a19111-pi-ahead";

/** The machine the session runs on, and the one it would land on. */
const LEFT = "skiff";
const LANDS = "osprey";

/** When the carry left, as its done file says it. */
const LEFT_AT = "2026-12-18T06:00:00.000Z";

const lib = (name: string) => JSON.stringify(join(CARRY, name));

/**
 * A program that does one step of a scratch sent ahead in the
 * scratch it is named, and prints what the step answered, one JSON
 * line. Four are asks of `pi-carry ahead`, answered as the command
 * answers them and printed as the line it says: `passes` packs a
 * pass, `landed` keeps the first as landed, `lays` lays the pass
 * the ahead file names and `drops` takes the landing away. Two are
 * the carry's own: `last` packs its last pass into the folder named
 * after, and `places` places what the done file named after says of
 * it.
 */
const STEPS = `
import { join } from "node:path";
import { aheadAnswered } from ${lib("scratch-ahead-asked.ts")};
import { lastPass } from ${lib("scratch-ahead-packed.ts")};
import { lastNamedIn, placeAhead } from ${lib("scratch-ahead-placed.ts")};
import { treesAheadRoad } from ${lib("trees-ahead-road.ts")};
const [does, scratch, more] = process.argv.slice(2);
const session = ${JSON.stringify(SESSION)};
const quest = ${JSON.stringify(QUEST)};
const from = ${JSON.stringify(LEFT)};
const passing = { scratch, quest, session, machine: from, to: ${JSON.stringify(LANDS)} };
const lands = { scratch, from, session };
const disk = async () => ({ used: 1_000_000, free: 99_000_000 });
const limits = { part: { bytes: 8192, entries: 16 }, disk };
const asked = async (machine, values, marks = {}) => {
	const at = {
		workspaces: join(scratch, ".."),
		machine,
		now: Date.now(),
		how: { limits, worth: () => true },
		trees: treesAheadRoad(),
	};
	let line = {};
	const say = (said) => { line = said; };
	await aheadAnswered(["ahead", quest], { session, ...values }, marks, at, say);
	return line;
};
const steps = {
	passes: () => asked(from, { to: passing.to }),
	landed: () => asked(from, { to: passing.to, landed: "1" }),
	lays: () => asked(passing.to, { from }),
	drops: () => asked(passing.to, { from }, { dropped: true }),
	last: async () => ({ last: await lastPass(passing, more, 1, limits) }),
	places: () => {
		const { packed, archive } = JSON.parse(more);
		const done = { session, quest, cwd: "", trees: [], scratch: packed };
		const said = lastNamedIn(done);
		const carry = ${JSON.stringify(LEFT_AT)};
		return placeAhead({ ...lands, said, archive, now: Date.now(), carry });
	},
};
console.log(JSON.stringify(await steps[does]()));
`;

/** What a scratch holds of its session's own, its temporary folder apart. */
const kept = (scratch: string) =>
	Object.fromEntries(
		Object.entries(ownIn(scratch)).filter(([path]) => !path.startsWith("tmp/")),
	);

/** What a carry keeps in the harness's state at `state`, by its folders' names. */
const carrysIn = (state: string) =>
	readdirSync(state).filter((name) => name.startsWith("carry"));

const fencedHome = fencedHomes();

/** A home, and what does a step in its scratch, fenced or not. */
function home() {
	const at = fencedHome(QUEST);
	// It lies under the scratch's temporary folder, which no pass takes.
	const steps = at.program("steps.mjs", STEPS);
	const does = (fenced: boolean, step: string, more = "") =>
		steps(fenced, step, at.scratch, more);
	return { ...at, does };
}

/**
 * The machine a session runs on, its scratch holding three files,
 * and the machine it would land on, with what packs a pass in the
 * fence and brings its parts and its ahead file across as a node's
 * road does: what the packing answered, or a throw of it where it
 * packed none.
 */
function ends() {
	const left = home();
	const landing = home();
	wrote(left.scratch, "labs/a.bin", "a".repeat(5000));
	wrote(left.scratch, "labs/b.bin", "b".repeat(5000));
	wrote(left.scratch, "notes.md", "read\n");
	const passes = () => {
		const packed = left.does(true, "passes");
		if (!("pass" in packed)) {
			throw new Error(`no pass was packed: ${JSON.stringify(packed)}`);
		}
		for (const folder of ["bulk", "handover"]) {
			const there = join(landing.scratch, folder, LEFT);
			mkdirSync(there, { recursive: true });
			cpSync(join(left.scratch, folder, LEFT), there, { recursive: true });
		}
		return packed;
	};
	return { left, landing, passes };
}

describe.skipIf(!fenceLaid())(
	"a scratch's pass ahead in the agent fence",
	() => {
		it("is packed and laid where the harness's state can't be written, and the carry that follows outside it places it", {
			timeout: 120_000,
		}, () => {
			const { left, landing, passes } = ends();

			const packed = passes();
			const laid = landing.does(true, "lays");
			const landed = left.does(true, "landed");
			wrote(left.scratch, "notes.md", "read at the last\n");
			const staging = join(left.home, "staging");
			mkdirSync(staging);
			const { last } = left.does(false, "last", staging) as {
				last?: { said?: unknown; placed?: readonly string[] };
			};
			const [name = ""] = last?.placed ?? [];
			const placing = { packed: last?.said, archive: join(staging, name) };
			const placed = landing.does(false, "places", JSON.stringify(placing));

			expect(packed).toMatchObject({ pass: 1, after: 0 });
			// The session holds no tree, and its trees' road says so in the
			// fence too, where what it keeps of them can't be written.
			expect(laid).toMatchObject({
				kind: "ahead-laid",
				pass: 1,
				whole: true,
				files: 3,
				trees: { cut: 0, taken: 0 },
			});
			expect(landed).toEqual({ kind: "ahead", session: SESSION, landed: 1 });
			expect(last?.placed, JSON.stringify(last)).toHaveLength(1);
			expect(placed).toMatchObject({ laid: true, files: 3, stayed: [] });
			expect(kept(landing.scratch)).toEqual({
				"labs/a.bin": "a".repeat(5000),
				"labs/b.bin": "b".repeat(5000),
				"notes.md": "read at the last\n",
			});
			// What a run in the fence can't write, one outside it doesn't
			// either: each reads what the other wrote down.
			expect(carrysIn(left.state)).toEqual([]);
			expect(carrysIn(landing.state)).toEqual([]);
		});

		it("lays a second pass on the first, by what the first wrote down in the fence", {
			timeout: 120_000,
		}, () => {
			const { left, landing, passes } = ends();
			passes();
			landing.does(true, "lays");
			left.does(true, "landed");
			wrote(left.scratch, "notes.md", "read twice\n");

			const packed = passes();
			const laid = landing.does(true, "lays");

			// A pass that followed none would hold all three files.
			expect(packed).toMatchObject({ pass: 2, after: 1 });
			expect(laid).toMatchObject({ pass: 2, whole: true, files: 1 });
		});

		it("takes a landing away, the folder its passes were laid in and which pass stands", {
			timeout: 120_000,
		}, () => {
			const { landing, passes } = ends();
			passes();
			landing.does(true, "lays");

			const dropped = landing.does(true, "drops");
			const again = landing.does(true, "drops");

			expect(dropped).toMatchObject({ kind: "ahead-dropped", had: true });
			expect(again).toMatchObject({ kind: "ahead-dropped", had: false });
			expect(readdirSync(join(landing.scratch, "bulk", LEFT))).toEqual([]);
			const records = readdirSync(join(landing.scratch, "arrivals"));
			expect(records.filter((name) => name.startsWith(SESSION))).toEqual([]);
		});
	},
);
