/**
 * `pi-carry lands` as its node reads it: what it takes as an ask, the
 * one line it answers and the code it ends with, which is all a node
 * tells a machine that would refuse from one that can't say by.
 */

import { closeSync, mkdirSync, openSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import { createTreeMemory } from "../../../../lib/core/work/memory.ts";
import {
	ASKED_MOST,
	landsAskedOf,
} from "../../../../lib/internal/carry/lands.ts";
import {
	handedOn,
	landsHere,
	type Unhanded,
} from "../../../../lib/internal/carry/lands-here.ts";
import { git } from "../../../support/git-fixture.ts";
import { leavesFrom, QUEST, SESSION } from "./support/arriving.ts";
import * as machines from "./support/machines.ts";

const { bareOrigin, cloneAt, commit, exec, folder, removeAll } = machines;

const made: string[] = [];
afterEach(() => {
	vi.unstubAllEnvs();
	removeAll(made);
});

/** A tree as an ask names one. */
const TREE = {
	path: "~/src/app",
	origin: "https://example.com/app.git",
	branch: "topic",
	head: "1".repeat(40),
};

/**
 * Asks a machine with an empty home what it would refuse of `handed`.
 * Its state is a folder of the case's own, so it keeps one realm
 * whatever the machine the case runs on keeps, unless `shape` makes
 * it another.
 */
async function asks(
	handed: string | Unhanded,
	shape: (home: string, state: string) => void = () => {},
) {
	const home = folder(made, "arriving");
	const state = folder(made, "kept");
	vi.stubEnv("XDG_STATE_HOME", state);
	shape(home, state);
	const said: object[] = [];
	const code = await landsHere({
		exec,
		home,
		workspaces: folder(made, "scratch"),
		hypha: QUEST,
		session: SESSION,
		handed,
		say: (line) => said.push(line),
		here: {
			machine: "osprey",
			trees: join(home, "trees"),
			records: join(folder(made, "state"), "cut"),
			room: undefined,
			fenceFor: () => undefined,
			runsHere: () => false,
		},
	});
	return { code, said };
}

describe("pi-carry lands", () => {
	it("ends 0 with an empty list where it would refuse nothing", async () => {
		const { code, said } = await asks(
			JSON.stringify({ from: "kestrel", trees: [TREE] }),
		);

		expect(code).toBe(0);
		expect(said).toEqual([{ kind: "lands", refusals: [], unjudged: 0 }]);
	});

	it("ends 1 with a sentence for each tree it would refuse", async () => {
		const { code, said } = await asks(
			JSON.stringify({ from: "kestrel", trees: [TREE] }),
			(home) => {
				mkdirSync(join(home, "src", "app"), { recursive: true });
				writeFileSync(join(home, "src", "app", "notes.txt"), "notes\n");
			},
		);

		expect(code).toBe(1);
		expect(said).toEqual([
			{
				kind: "lands",
				refusals: [
					"osprey: ~/src/app holds something that is no git tree of its own: carry to another machine.",
				],
				unjudged: 0,
			},
		]);
	});

	it("says nothing of a tree no record names its session on, on a machine that keeps another realm, and counts it", async () => {
		const { code, said } = await asks(
			JSON.stringify({ from: "kestrel", trees: [TREE] }),
			(home, state) => {
				mkdirSync(join(home, "src", "app"), { recursive: true });
				writeFileSync(join(home, "src", "app", "notes.txt"), "notes\n");
				mkdirSync(join(state, "pi", "agentic-harness.pi", "realms", "other"), {
					recursive: true,
				});
			},
		);

		expect(code).toBe(0);
		expect(said).toEqual([{ kind: "lands", refusals: [], unjudged: 1 }]);
	});

	it("ends 0 where it is asked of no tree", async () => {
		const { code, said } = await asks(
			JSON.stringify({ from: "kestrel", trees: [] }),
		);

		expect(code).toBe(0);
		expect(said).toEqual([{ kind: "lands", refusals: [], unjudged: 0 }]);
	});

	it("refuses nothing of a branch the session left there, by the done file in the machine's own folder of the hypha's carries", async () => {
		const home = folder(made, "arriving");
		vi.stubEnv("XDG_STATE_HOME", folder(made, "kept"));
		const workspaces = folder(made, "scratch");
		const records = join(folder(made, "state"), "cut");
		const origin = await bareOrigin(made);
		const tree = await cloneAt(origin, join(home, "src", "app"));
		await git(tree, "checkout", "-q", "-b", "topic");
		await commit(tree, "work.txt", "made here\n");
		createTreeMemory(records).remember({
			identity: { key: "app", shareable: false },
			path: tree,
			providerId: "git",
			sessions: [SESSION],
		});
		await leavesFrom(
			made,
			home,
			tree,
			join(workspaces, QUEST, "handover", "osprey"),
		);
		const wound = {
			...TREE,
			origin,
			head: await git(tree, "rev-parse", "topic~1"),
		};
		const said: object[] = [];

		const code = await landsHere({
			exec,
			home,
			workspaces,
			hypha: QUEST,
			session: SESSION,
			handed: JSON.stringify({ from: "kestrel", trees: [wound] }),
			say: (line) => said.push(line),
			here: {
				machine: "osprey",
				trees: join(home, "trees"),
				records,
				room: undefined,
				fenceFor: () => undefined,
				runsHere: () => false,
				working: () => [],
				now: () => new Date(Date.now() + 1000),
			},
		});

		expect(said).toEqual([{ kind: "lands", refusals: [], unjudged: 0 }]);
		expect(code).toBe(0);
	});

	it("ends 64, saying its standard input couldn't be read and why, where it couldn't", async () => {
		const { code, said } = await asks({ fault: "EAGAIN" });

		expect(code).toBe(64);
		expect(said).toEqual([
			{
				kind: "failed",
				why: "pi-carry's standard input couldn't be read (EAGAIN), so no tree was looked at: hand the ask again on a pipe that is open to read.",
			},
		]);
	});

	it("reads what it is handed whole, and says the system's word where it can't", () => {
		const file = join(folder(made, "handed"), "ask.json");
		writeFileSync(file, '{"from":"kestrel","trees":[]}');
		const fd = openSync(file, "r");

		const read = handedOn(fd);
		closeSync(fd);
		const closed = handedOn(fd);

		expect(read).toBe('{"from":"kestrel","trees":[]}');
		expect(closed).toEqual({ fault: "EBADF" });
	});

	it.each([
		["nothing", ""],
		["no JSON", "{"],
		["a list", "[]"],
		["no machine", JSON.stringify({ trees: [TREE] })],
		["a machine no name could be", JSON.stringify({ from: "../x", trees: [] })],
		["no trees", JSON.stringify({ from: "kestrel" })],
		[
			"a fence that is none",
			JSON.stringify({ from: "kestrel", fence: "none", trees: [] }),
		],
		[
			"a tree with no commit",
			JSON.stringify({ from: "kestrel", trees: [{ ...TREE, head: "main" }] }),
		],
		[
			"a tree with no place",
			JSON.stringify({ from: "kestrel", trees: [{ ...TREE, path: "" }] }),
		],
		[
			"a tree that says it is clean",
			JSON.stringify({
				from: "kestrel",
				trees: [{ ...TREE, uncommitted: false }],
			}),
		],
		[
			"a tree naming a file beside a done file",
			JSON.stringify({
				from: "kestrel",
				trees: [{ ...TREE, patch: "a.patch" }],
			}),
		],
		[
			"a tree that is no object",
			JSON.stringify({ from: "kestrel", trees: [7] }),
		],
		[
			"more trees than an ask may name",
			JSON.stringify({ from: "kestrel", trees: new Array(65).fill(TREE) }),
		],
		[
			"more than an ask may hold",
			JSON.stringify({
				from: "kestrel",
				trees: [],
				pad: "x".repeat(ASKED_MOST),
			}),
		],
	])(
		"ends 64, saying how to ask, where it is handed %s",
		async (_what, handed) => {
			const { code, said } = await asks(handed);

			expect(code).toBe(64);
			expect(said).toEqual([
				{
					kind: "failed",
					why: expect.stringContaining(
						"Hand it one JSON object on standard input",
					),
				},
			]);
		},
	);

	it("takes an ask's own words and nothing beside them", () => {
		const asked = landsAskedOf(
			JSON.stringify({
				from: "kestrel",
				fence: "strict",
				more: "ignored",
				trees: [{ ...TREE, uncommitted: true, own: true, more: "ignored" }],
			}),
		);

		expect(asked).toEqual({
			from: "kestrel",
			fence: "strict",
			trees: [{ ...TREE, uncommitted: true, own: true }],
		});
	});
});
