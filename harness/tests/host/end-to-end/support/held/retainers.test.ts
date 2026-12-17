/**
 * What a heap snapshot says holds a version's scripts, read from
 * snapshots made here in the shape V8 writes: reload-frees, which reads
 * a real host's, runs only in test:host, so which scripts count as kept,
 * which as node's own and which as nobody's is held here.
 */

import { describe, expect, it } from "vitest";
import { heapOf, reached, retainersOf } from "./retainers.ts";

const NODE_TYPES = ["synthetic", "object", "closure", "code", "string"];
const EDGE_TYPES = ["element", "property", "internal", "weak"];

/** A node of a made snapshot: what it is, and what it refers to. */
interface Made {
	readonly type: string;
	readonly name: string;
	readonly to?: readonly (readonly [kind: string, name: string, to: string])[];
}

/** A snapshot of `made`, keyed by names of this test's own, its root first. */
function snapshotOf(made: Record<string, Made>): string {
	const keys = Object.keys(made);
	const strings: string[] = [];
	const text = (value: string) => {
		if (!strings.includes(value)) strings.push(value);
		return strings.indexOf(value);
	};
	const nodes: number[] = [];
	const edges: number[] = [];
	for (const node of Object.values(made)) {
		const to = node.to ?? [];
		nodes.push(NODE_TYPES.indexOf(node.type), text(node.name), to.length);
		for (const [kind, name, target] of to) {
			edges.push(
				EDGE_TYPES.indexOf(kind),
				text(name),
				keys.indexOf(target) * 3,
			);
		}
	}
	return JSON.stringify({
		snapshot: {
			meta: {
				node_fields: ["type", "name", "edge_count"],
				edge_fields: ["type", "name_or_index", "to_node"],
				node_types: [NODE_TYPES],
				edge_types: [EDGE_TYPES],
			},
		},
		nodes,
		edges,
		strings,
	});
}

/** A script named `path`, and the string that names it, under `key`. */
function script(key: string, path: string): Record<string, Made> {
	return {
		[key]: { type: "code", name: path, to: [["internal", "name", `${key}'s`]] },
		[`${key}'s`]: { type: "string", name: path },
	};
}

/** A function `called`, under `key`, whose code is the script under `of`. */
function closure(
	key: string,
	called: string,
	of: string,
): Record<string, Made> {
	return {
		[key]: {
			type: "closure",
			name: called,
			to: [["internal", "shared", `${key}'s`]],
		},
		[`${key}'s`]: {
			type: "code",
			name: called,
			to: [["internal", "script", of]],
		},
	};
}

const TWO = "/tmp/install/versions/two/";

/** A host's heap after a reload replaced version two, holding scripts of it every way. */
const HEAP = snapshotOf({
	root: {
		type: "synthetic",
		name: "",
		to: [
			["element", "1", "compiled"],
			["property", "global", "global"],
			["weak", "seen", "weakly"],
		],
	},
	compiled: {
		type: "synthetic",
		name: "(Compilation cache)",
		to: [["internal", "entry", "cached"]],
	},
	global: {
		type: "object",
		name: "global /",
		to: [
			["property", "loader", "loader"],
			["property", "slots", "slots"],
			["property", "jobs", "jobs"],
		],
	},
	loader: {
		type: "object",
		name: "LoadCache",
		to: [
			["internal", "one", "runs"],
			["internal", "two", "both"],
			["internal", "three", "held"],
		],
	},
	slots: {
		type: "object",
		name: "Map",
		to: [
			["property", "resay", "resay"],
			["property", "say", "say"],
		],
	},
	jobs: {
		type: "object",
		name: "Object",
		to: [["property", "start", "start"]],
	},
	...closure("resay", "resay", "kept"),
	...closure("say", "say", "said"),
	...closure("start", "start", "both"),
	...closure("held", "held", "through"),
	...script("cached", `${TWO}lib/cached.ts`),
	...script("runs", `file://${TWO}lib/runs.mjs`),
	...script("both", `file://${TWO}lib/both.mjs`),
	...script("kept", `${TWO}lib/kept.ts`),
	...script("said", `${TWO}lib/said.ts`),
	...script("through", `${TWO}lib/through.ts`),
	...script("weakly", `${TWO}lib/weakly.ts`),
	...script("other", "/tmp/install/versions/three/lib/kept.ts"),
});

describe("the scripts a heap snapshot names with a mark", () => {
	const two = heapOf(HEAP).scriptsNamed("/versions/two/");

	it("counts every script named with it, held or not", () => {
		expect(two.named).toBe(7);
	});

	it("counts as reached only those the walk from the roots got to", () => {
		expect(reached(two)).toBe(5);
	});

	it("takes one only node's cache of loaded modules holds as node's own", () => {
		expect(two.loaded).toEqual(["lib/runs.mjs"]);
	});

	it("takes as kept each one the program holds, one node loaded among them", () => {
		expect(two.kept.map((script) => script.name)).toEqual([
			"lib/both.mjs",
			"lib/kept.ts",
			"lib/said.ts",
			"lib/through.ts",
		]);
	});

	it("takes as kept one a module node loaded holds that node never loaded, by that chain", () => {
		const through = two.kept.find((script) => script.name === "lib/through.ts");
		expect(through?.chain).toContain("LoadCache");
	});

	it("takes one only V8's compilation cache or a weak reference holds as held by nobody", () => {
		const all = [...two.loaded, ...two.kept.map((script) => script.name)];
		expect(all).not.toContain("lib/cached.ts");
		expect(all).not.toContain("lib/weakly.ts");
	});

	it("names nothing of another mark", () => {
		expect(heapOf(HEAP).scriptsNamed("/versions/four/")).toEqual({
			named: 0,
			loaded: [],
			kept: [],
		});
	});
});

describe("what holds the kept scripts, as lines", () => {
	it("says the counts, then each chain with how many it holds and one of them", () => {
		const mark = "/versions/two/";
		expect(retainersOf(mark, heapOf(HEAP).scriptsNamed(mark))).toEqual([
			"7 script(s) named with /versions/two/, 1 node loaded and alone holds, 4 held otherwise",
			[
				"2 script(s) held by:",
				"  -global-> object global /",
				"  -slots-> object Map",
				"  as one:",
				"    -resay-> closure resay",
				"    -shared-> code resay",
				`    -script-> code ${TWO}lib/kept.ts`,
			].join("\n"),
			[
				"1 script(s) held by:",
				"  -global-> object global /",
				"  -jobs-> object Object",
				"  as one:",
				"    -start-> closure start",
				"    -shared-> code start",
				`    -script-> code file://${TWO}lib/both.mjs`,
			].join("\n"),
			[
				"1 script(s) held by:",
				"  -global-> object global /",
				"  -loader-> object LoadCache",
				"  as one:",
				"    -three-> closure held",
				"    -shared-> code held",
				`    -script-> code ${TWO}lib/through.ts`,
			].join("\n"),
		]);
	});

	it("names no more chains than asked", () => {
		const mark = "/versions/two/";
		const lines = retainersOf(mark, heapOf(HEAP).scriptsNamed(mark), 1);
		expect(lines).toHaveLength(2);
	});
});
