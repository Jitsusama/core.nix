/**
 * A whole sweep over a real tree, the run's own signs handed to the
 * library's rules: a tree cut for a session whose record a crash left
 * open goes once the machine's node says the session ended, and stays
 * where the node says nothing of it, where its word may not free, and
 * where the record was written since the word was asked for.
 *
 * The check made as a tree is about to go is the machine's own, its
 * processes alone stood in for, so the word is shown to hold there.
 */

import {
	existsSync,
	mkdirSync,
	mkdtempSync,
	realpathSync,
	rmSync,
	utimesSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import {
	type NodeEnded,
	useSigns,
} from "../../../extensions/work-integration/use-signs.ts";
import type { ClaimSaid } from "../../../lib/core/work/node-frees.ts";
import type { NodeStands } from "../../../lib/core/work/node-stands.ts";
import { sweepEndedTrees } from "../../../lib/core/work/sweep.ts";
import {
	disposeAll,
	exec,
	machine,
	setUp,
} from "../../core/work/support/sweep-live.ts";

// One process, at the root, is all this machine is stood in to run:
// the real reading answers only where the test sees every process.
vi.mock("../../../lib/core/work/busy-among.ts", async (original) => {
	const real =
		await original<typeof import("../../../lib/core/work/busy-among.ts")>();
	const busyAmong: typeof real.busyAmong = (paths, parked) =>
		real.busyAmong(paths, parked, {
			readdir: async (path) => (path === "/proc" ? ["1"] : []),
			readlink: async (path) => {
				if (path === "/proc/self/ns/pid") return "pid:[4026531836]";
				if (path === "/proc/1/cwd") return "/";
				throw Object.assign(new Error("ENOENT"), { code: "ENOENT" });
			},
			openFiles: undefined,
		});
	return { ...real, busyAmong };
});

let root: string;

beforeEach(() => {
	root = realpathSync(mkdtempSync(join(tmpdir(), "sweep-node-ended-")));
	vi.stubEnv("XDG_STATE_HOME", join(root, "state"));
	vi.stubEnv("XDG_DATA_HOME", join(root, "data"));
	vi.stubEnv("XDG_CACHE_HOME", join(root, "cache"));
});

afterEach(() => {
	disposeAll();
	vi.unstubAllEnvs();
	rmSync(root, { recursive: true, force: true });
});

const HOUR_MS = 60 * 60 * 1000;

/** The session the tree here was cut for. */
const SESSION = "gone";

/**
 * Writes the record a crash leaves of {@link SESSION}, open and at work
 * in `tree`, its file last written when `written` says.
 */
function leftOpenIn(tree: string, written: number): void {
	const sessions = join(
		root,
		"state",
		"pi",
		"agentic-harness.pi",
		"quest-workflow",
		"sessions",
	);
	mkdirSync(sessions, { recursive: true });
	const file = join(sessions, `${SESSION}.json`);
	writeFileSync(
		file,
		JSON.stringify({
			sessionId: SESSION,
			instanceId: "instance",
			cwd: tree,
			openedAt: new Date(Date.now() - 72 * HOUR_MS).toISOString(),
		}),
	);
	utimesSync(file, new Date(written), new Date(written));
}

/** The node's line that frees the record of `tree`, its session ended. */
const free = (tree: string): ClaimSaid => ({
	claim: "done.json",
	tree,
	is: "free",
	sessions: new Map([
		[SESSION, { is: "ended", by: ["own", "seen", "leaving"] }],
	]),
});

/**
 * Cuts a merged tree for {@link SESSION}, whose record was last
 * written when `written` says, and sweeps with a node that says `said`
 * of it. Answers whether the tree stands, what the run said it took
 * and which sessions the node's word stopped counting.
 */
async function swept(
	said: (tree: string) => Partial<NodeStands>,
	written = Date.now() - HOUR_MS,
) {
	const { memory, lockPath, cut } = await setUp();
	const tree = await cut("done", ["-b", "done", "@", "main"]);
	const record = memory.recall().find((one) => one.path === tree);
	if (record === undefined) throw new Error("no record was written");
	memory.remember({ ...record, sessions: [SESSION] });
	leftOpenIn(tree, written);
	const ended: NodeEnded = { sessions: new Set() };

	const outcome = await sweepEndedTrees({
		exec,
		memory,
		claims: [],
		lockPath,
		facts: machine,
		...useSigns(() => Date.now() - HOUR_MS, undefined, {
			node: {
				nodeStands: async () => ({ stands: new Map(), ...said(tree) }),
			},
			ended,
		}),
	});

	return {
		stands: existsSync(tree),
		taken: outcome.taken.map((one) => one.sessions),
		ended: [...ended.sessions],
		unfreed: ended.unfreed,
	};
}

it("takes a tree cut for a session whose record a crash left open, once the node says it ended", async () => {
	expect(await swept((tree) => ({ answers: [[free(tree)]] }))).toEqual({
		stands: false,
		taken: [[SESSION]],
		ended: [SESSION],
		unfreed: undefined,
	});
});

it.each([
	[
		"the node says nothing of the session",
		() => ({ answers: [[]] }),
		undefined,
	],
	[
		"the node's word may not free, as on a Mac or with its switch off",
		(tree: string) => ({ whole: [[free(tree)]], unfreed: "switched off" }),
		"switched off",
	],
] as const)("keeps the tree where %s", async (_, said, unfreed) => {
	expect(await swept(said)).toEqual({
		stands: true,
		taken: [],
		ended: [],
		unfreed,
	});
});

it("keeps the tree where the session's record was written since the word was asked for", async () => {
	const said = (tree: string) => ({ answers: [[free(tree)]] });

	expect(await swept(said, Date.now() + HOUR_MS)).toEqual({
		stands: true,
		taken: [],
		ended: [],
		unfreed: undefined,
	});
});
