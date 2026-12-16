/**
 * The verdict reload-frees gives a reloaded host, replayed on what runs
 * read: the case itself runs only in test:host, so what it calls a copy
 * kept is held here. The run named as 16 December's is what a room's
 * gate read at one head that day, both times it asked; the rest are made
 * up.
 */

import { describe, expect, it } from "vitest";
import { type Holds, keptCopy, keptScripts, readOf } from "./kept-copy.ts";

const MB = 1024 * 1024;

/** The five modules node itself loaded from each version, and keeps. */
const LOADED = [
	"lib/internal/priority/fetched-git.mjs",
	"lib/internal/priority/push-hooks.mjs",
	"lib/subagent/runpi/assistant.mjs",
	"lib/subagent/runpi/grace.mjs",
	"lib/subagent/runpi/journal.mjs",
];

/** How many scripts a snapshot names of the version a host runs. */
const RUNNING = 207;

/** A replaced version holding what node loaded from it, and `kept` besides. */
function holding(version: string, kept: string[] = []): Holds {
	return { version, loaded: LOADED, kept };
}

describe("a copy kept at a reload", () => {
	it("is none in the run of 16 December, whose heap stood 8.9 MB higher with nothing of a replaced version held but what node loaded", () => {
		// The 8 MB was one table, the cache a transpiler keeps by its syntax
		// trees, doubled while the third version was read: nothing of the
		// versions replaced.
		const run = {
			heap: [183.4 * MB, 183.9 * MB, 192.3 * MB],
			holds: [holding("two"), holding("three")],
			running: RUNNING,
		};
		expect(keptCopy(run)).toBeUndefined();
	});

	it("is named where a replaced version's own scripts are held, however little the heap grew", () => {
		const run = {
			heap: [185.9 * MB, 186.1 * MB, 186.4 * MB],
			holds: [
				holding("two"),
				holding("three", ["lib/mesh/mirror.ts", "lib/mesh/clock.ts"]),
			],
			running: RUNNING,
		};
		expect(keptCopy(run)).toBe(
			"three still holds 2 script(s) node didn't load itself: lib/mesh/mirror.ts, lib/mesh/clock.ts",
		);
	});

	it("names each version that holds one", () => {
		const run = {
			heap: [185.9 * MB, 205.1 * MB, 225.4 * MB],
			holds: [
				holding("two", ["extensions/mesh-workflow/index.ts"]),
				holding("three", ["extensions/mesh-workflow/index.ts"]),
			],
			running: RUNNING,
		};
		expect(keptCopy(run)).toBe(
			"two still holds 1 script(s) node didn't load itself: extensions/mesh-workflow/index.ts; " +
				"three still holds 1 script(s) node didn't load itself: extensions/mesh-workflow/index.ts",
		);
	});

	it("names the first few of many, and how many more", () => {
		const scripts = Array.from({ length: 207 }, (_, at) => `lib/a${at}.ts`);
		const run = {
			heap: [185.9 * MB, 186.0 * MB, 206.0 * MB],
			holds: [holding("two"), holding("three", scripts)],
			running: RUNNING,
		};
		expect(keptCopy(run)).toBe(
			"three still holds 207 script(s) node didn't load itself: lib/a0.ts, lib/a1.ts, lib/a2.ts, lib/a3.ts, lib/a4.ts and 202 more",
		);
	});

	it("is a run that read nothing, which judged no version", () => {
		const run = { heap: [183.4 * MB], holds: [], running: RUNNING };
		expect(keptCopy(run)).toBe("no replaced version was read");
	});

	it("is a snapshot that named no script of the version running, which read nothing", () => {
		const run = {
			heap: [183.4 * MB, 183.9 * MB, 184.3 * MB],
			holds: [
				{ version: "two", loaded: [], kept: [] },
				{ version: "three", loaded: [], kept: [] },
			],
			running: 0,
		};
		expect(keptCopy(run)).toBe(
			"the snapshot named no script of the version running, so nothing was read",
		);
	});
});

describe("the scripts replaced versions keep between them", () => {
	it("are none where each holds only what node loaded", () => {
		expect(keptScripts([holding("two"), holding("three")])).toBe(0);
	});

	it("are those of every version together", () => {
		const holds = [
			holding("two", ["a.ts"]),
			holding("three", ["a.ts", "b.ts"]),
		];
		expect(keptScripts(holds)).toBe(3);
	});
});

describe("what a run read, as its line", () => {
	it("says each version's count, then the heap as judging nothing", () => {
		const run = {
			heap: [183.4 * MB, 183.9 * MB, 192.3 * MB],
			holds: [holding("two"), holding("three", ["lib/mesh/mirror.ts"])],
			running: RUNNING,
		};
		expect(readOf(run)).toBe(
			"two holds 0 script(s) of its own and 5 node loaded, " +
				"three holds 1 script(s) of its own and 5 node loaded, " +
				"beside 207 script(s) of the version running; " +
				"the heap, which judges nothing, read 183.4 MB, 183.9 MB, 192.3 MB",
		);
	});
});
