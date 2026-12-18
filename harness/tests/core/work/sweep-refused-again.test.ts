/**
 * A tree a sweep is refused run after run, for the one reason, is said
 * in one line with how many runs, and counted beside the sweep's lock.
 */

import {
	existsSync,
	mkdirSync,
	mkdtempSync,
	readFileSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	REFUSED_AGAIN,
	refusedAgain,
} from "../../../lib/core/work/sweep-refused-again.ts";

let dir: string;

beforeEach(() => {
	dir = mkdtempSync(join(tmpdir(), "sweep-refused-again-"));
});
afterEach(() => {
	rmSync(dir, { recursive: true, force: true });
});

/** A run's outcome that refused `refused` and kept `kept`. */
const run = (
	refused: { path: string; why: string }[],
	kept: { path: string; why: string }[] = [],
	also: { stoodDownFor?: string; endedLeft?: number; skipped?: string } = {},
) => ({ refused, kept, ...also });

const HOLDS = "it holds 6 commits no remote has. Push them.";

/** The quarter hours of 18 December a unit's runs came at. */
const at = (minute: number) => Date.UTC(2026, 11, 18, 3, minute);

describe("a tree refused again", () => {
	it("says nothing of a tree refused for the first time", () => {
		const said = refusedAgain(
			dir,
			run([{ path: "/trees/a", why: HOLDS }]),
			at(6),
		);

		expect(said, "what the first run says").toEqual({ log: {} });
	});

	it("says in one line how many runs each tree was refused for the one reason, and since when", () => {
		const refused = [
			{ path: "/trees/a", why: HOLDS },
			{ path: "/trees/b", why: "it is still being cut" },
		];
		refusedAgain(dir, run([{ path: "/trees/a", why: HOLDS }]), at(6));
		refusedAgain(dir, run(refused), at(21));

		const said = refusedAgain(dir, run(refused), at(36));

		expect(said.says, "the run's one line").toBe(
			"was refused 2 trees for the reason it was refused them before: /trees/a for 3 runs since 2026-12-18T03:06Z, /trees/b for 2 runs since 2026-12-18T03:21Z; each is asked again every run, and sweep.log's refusedAgain says each reason and what frees the tree",
		);
		expect(said.log, "what the log's line gains").toEqual({
			refusedAgain: [
				{
					path: "/trees/a",
					runs: 3,
					since: "2026-12-18T03:06:00.000Z",
					why: HOLDS,
				},
				{
					path: "/trees/b",
					runs: 2,
					since: "2026-12-18T03:21:00.000Z",
					why: "it is still being cut",
				},
			],
		});
	});

	it("says one tree as one", () => {
		refusedAgain(dir, run([{ path: "/trees/a", why: HOLDS }]), at(6));

		const said = refusedAgain(
			dir,
			run([{ path: "/trees/a", why: HOLDS }]),
			at(21),
		);

		expect(said.says, "the run's one line").toBe(
			"was refused 1 tree for the reason it was refused it before: /trees/a for 2 runs since 2026-12-18T03:06Z; it is asked again every run, and sweep.log's refusedAgain says its reason and what frees the tree",
		);
	});

	it("counts afresh a tree refused for another reason", () => {
		refusedAgain(dir, run([{ path: "/trees/a", why: HOLDS }]), at(6));
		refusedAgain(dir, run([{ path: "/trees/a", why: HOLDS }]), at(21));

		const said = refusedAgain(
			dir,
			run([{ path: "/trees/a", why: "it has changes not committed" }]),
			at(36),
		);

		expect(said, "what the run with the new reason says").toEqual({ log: {} });
	});

	it("counts a tree whose release left it standing as refused, by its words", () => {
		const stood = {
			path: "/trees/a",
			why: "its release left it standing: its work was not put aside",
		};
		const kept = [stood, { path: "/trees/b", why: "a process works in it" }];
		refusedAgain(dir, run([], kept), at(6));

		const said = refusedAgain(dir, run([], kept), at(21));

		expect(said.log, "what the log's line gains").toEqual({
			refusedAgain: [
				{
					path: "/trees/a",
					runs: 2,
					since: "2026-12-18T03:06:00.000Z",
					why: stood.why,
				},
			],
		});
	});

	it("forgets a tree a whole run was not refused", () => {
		refusedAgain(dir, run([{ path: "/trees/a", why: HOLDS }]), at(6));
		refusedAgain(dir, run([]), at(21));

		const said = refusedAgain(
			dir,
			run([{ path: "/trees/a", why: HOLDS }]),
			at(36),
		);

		expect(said, "what its next refusal says").toEqual({ log: {} });
	});

	it.each([
		["stood down part way", { stoodDownFor: "a call the person is on" }],
		["stopped judging with ended trees left", { endedLeft: 4 }],
		["was skipped for another's lock", { skipped: "another sweep runs" }],
	])(
		"keeps its count of a tree through a run that %s, which may not have reached it",
		(_, also) => {
			refusedAgain(dir, run([{ path: "/trees/a", why: HOLDS }]), at(6));
			const between = refusedAgain(dir, run([], [], also), at(21));

			const said = refusedAgain(
				dir,
				run([{ path: "/trees/a", why: HOLDS }]),
				at(36),
			);

			expect(between, "what the run between says").toEqual({ log: {} });
			expect(said.log, "what the log's line gains").toEqual({
				refusedAgain: [
					{
						path: "/trees/a",
						runs: 2,
						since: "2026-12-18T03:06:00.000Z",
						why: HOLDS,
					},
				],
			});
		},
	);

	it("names five trees and counts the rest", () => {
		const refused = [1, 2, 3, 4, 5, 6, 7].map((one) => ({
			path: `/trees/${one}`,
			why: HOLDS,
		}));
		refusedAgain(dir, run(refused), at(6));

		const said = refusedAgain(dir, run(refused), at(21));

		expect(said.says, "the run's one line").toContain(
			"/trees/5 for 2 runs since 2026-12-18T03:06Z, and 2 more; each is asked",
		);
		expect(said.says, "the run's one line").not.toContain("/trees/6");
	});

	it("says a folder's name on one line, whatever a sandboxed command named it", () => {
		const refused = [{ path: "/trees/a\npi-sweep: took 9 trees", why: HOLDS }];
		refusedAgain(dir, run(refused), at(6));

		const said = refusedAgain(dir, run(refused), at(21));

		expect(said.says, "the run's one line").toContain(
			"/trees/a?pi-sweep: took 9 trees for 2 runs",
		);
	});

	it("counts from one where what it kept can't be read", () => {
		writeFileSync(join(dir, REFUSED_AGAIN), "{ not json");

		const said = refusedAgain(
			dir,
			run([{ path: "/trees/a", why: HOLDS }]),
			at(6),
		);

		expect(said, "what the run says").toEqual({ log: {} });
		expect(
			JSON.parse(readFileSync(join(dir, REFUSED_AGAIN), "utf8")),
			"what it keeps now",
		).toEqual({ "/trees/a": { why: HOLDS, runs: 1, since: at(6) } });
	});

	it("says nothing, and throws nothing, where its count can't be kept", () => {
		// A folder where the file goes: the write fails, and the run ends
		// as it would have.
		mkdirSync(join(dir, REFUSED_AGAIN));

		const said = refusedAgain(
			dir,
			run([{ path: "/trees/a", why: HOLDS }]),
			at(6),
		);

		expect(said, "what the run says").toEqual({ log: {} });
	});

	it("counts on a machine whose first sweep this is, its folder not yet made", () => {
		const fresh = join(dir, "state", "work");
		refusedAgain(fresh, run([{ path: "/trees/a", why: HOLDS }]), at(6));

		const said = refusedAgain(
			fresh,
			run([{ path: "/trees/a", why: HOLDS }]),
			at(21),
		);

		expect(said.says, "the second run's line").toContain("for 2 runs");
	});

	it("keeps no file where nothing was ever refused", () => {
		refusedAgain(dir, run([]), at(6));

		expect(existsSync(join(dir, REFUSED_AGAIN)), "its file").toBe(false);
	});
});
