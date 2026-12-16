/**
 * A session the machine's node says ended, asked as a word that frees
 * must be, stops counting by its record alone: its record no longer
 * names it live, and its folder no longer keeps the tree it lies in.
 *
 * A record left open by a crash, one lost within a day and one parked
 * before a boot each kept a session's trees whatever the node knew of
 * it: on 16 December a Mac held 44 work trees, 8,978 MiB, for sessions
 * its node said had ended. The mesh, a process standing in the tree
 * and a host's roster still keep one, and no node, a node that says
 * nothing or a word that may not free frees nothing.
 */

import {
	mkdirSync,
	mkdtempSync,
	readFileSync,
	realpathSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { sweepAndLog } from "../../../extensions/work-integration/sweep.ts";
import {
	type NodeEnded,
	nodeEndedSaid,
	useSigns,
} from "../../../extensions/work-integration/use-signs.ts";
import {
	type ParkedAsks,
	sessionFolders,
} from "../../../lib/core/work/busy-among.ts";
import type {
	ClaimSaid,
	SessionSaid,
} from "../../../lib/core/work/node-frees.ts";
import type { UseSigns } from "../../../lib/core/work/in-use.ts";
import type { NodeStands } from "../../../lib/core/work/node-stands.ts";
import { installTestHost } from "../../support/session-host.ts";
import { presence } from "../../support/worker-node.ts";

/**
 * What the signs asked of the processes and sessions for trees about
 * to go. The reading itself is stood in for, since it answers only on
 * a machine whose every process this one sees.
 */
const busy = vi.hoisted(() => ({ asks: [] as unknown[] }));

vi.mock("../../../lib/core/work/busy-among.ts", async (original) => ({
	...(await original<typeof import("../../../lib/core/work/busy-among.ts")>()),
	busyAmong: async (_paths: readonly string[], parked: unknown) => {
		busy.asks.push(parked);
		return new Set<string>();
	},
}));

/** What this machine's own node is stood in to say, for a whole sweep. */
const machine = vi.hoisted(() => ({ said: undefined as unknown }));

vi.mock(
	"../../../extensions/work-integration/node-stands.ts",
	async (original) => {
		const real =
			await original<
				typeof import("../../../extensions/work-integration/node-stands.ts")
			>();
		return {
			...real,
			nodeSigns: () => ({
				...real.nodeSigns(),
				nodeStands: async () => machine.said,
			}),
		};
	},
);

vi.mock("../../../lib/internal/calls/probe.ts", () => ({
	askCall: async () => false,
}));

// The library's sweep is stood in for by one that asks who is live, as
// the real one does of every tree, and takes nothing.
vi.mock("../../../lib/core/work/sweep.ts", () => ({
	sweepEndedTrees: async (signs: UseSigns) => {
		await signs.liveSessions?.();
		return { taken: [], refused: [], kept: [], dropped: [], branches: [] };
	},
}));

let root: string;

beforeEach(() => {
	root = realpathSync(mkdtempSync(join(tmpdir(), "signs-node-ended-")));
	vi.stubEnv("XDG_STATE_HOME", join(root, "state"));
	vi.stubEnv("XDG_DATA_HOME", join(root, "data"));
	busy.asks.length = 0;
});

afterEach(() => {
	vi.unstubAllEnvs();
	rmSync(root, { recursive: true, force: true });
});

/** The folder the record of `sessionId` says it works in. */
const folderOf = (sessionId: string): string => join(root, "work", sessionId);

/** Writes a record nobody closed, as a crash leaves one, and its folder. */
function leftOpen(sessionId: string): void {
	const sessions = join(
		root,
		"state",
		"pi",
		"agentic-harness.pi",
		"quest-workflow",
		"sessions",
	);
	mkdirSync(sessions, { recursive: true });
	mkdirSync(folderOf(sessionId), { recursive: true });
	writeFileSync(
		join(sessions, `${sessionId}.json`),
		JSON.stringify({
			sessionId,
			instanceId: "instance",
			cwd: folderOf(sessionId),
			openedAt: new Date().toISOString(),
		}),
	);
}

/** An end the node watched leave. */
const watched: SessionSaid = { is: "ended", by: ["own", "seen", "leaving"] };

/** A record the node says free, each session it names watched leaving. */
const free = (...sessions: string[]): ClaimSaid => ({
	claim: `${sessions.join("-")}.json`,
	tree: `/trees/${sessions.join("-")}`,
	is: "free",
	sessions: new Map(sessions.map((one) => [one, watched])),
});

/** A node's reader that says `said`, counting how often it is asked. */
function node(said: Partial<NodeStands> | Error) {
	const asked = { times: 0 };
	return {
		asked,
		node: {
			nodeStands: async (): Promise<NodeStands> => {
				asked.times += 1;
				if (said instanceof Error) throw said;
				return { stands: new Map(), ...said };
			},
		},
	};
}

const booted = (): number => Date.now() - 60 * 60 * 1000;

describe("a session the node says ended", () => {
	it("is not live by its record alone, nor its folder a session's, and the run says which", async () => {
		leftOpen("gone");
		leftOpen("here");
		const ended: NodeEnded = new Set();
		const signs = useSigns(booted, undefined, {
			...node({ answers: [[free("gone")]] }),
			ended,
		});

		const live = await signs.liveSessions?.();
		const folders = await signs.sessionFolders?.();

		expect({
			live: [...(live ?? [])].sort(),
			folders: [...(folders ?? [])].sort(),
			ended: [...ended],
			said: nodeEndedSaid(ended),
			saidOfNone: nodeEndedSaid(new Set()),
		}).toEqual({
			live: ["here"],
			folders: [folderOf("here")],
			ended: ["gone"],
			said: { nodeEnded: { sessions: 1, first: ["gone"] } },
			saidOfNone: {},
		});
	});

	it.each([
		[
			"the node's word may not free, as with its switch off",
			{ unfreed: "switched off", whole: [[free("gone")]] },
		],
		["a node wasn't read", { answers: [[free("gone")]], unread: "no answer" }],
		[
			"the system's own reader was blind to a node",
			{
				answers: [[free("gone")]],
				blind: { nodes: [{ realm: "work", why: "no answer" }] },
			},
		],
		["no node says anything of it", { answers: [[]] }],
		["the node's reader fails", new Error("spawn mycelium ENOENT")],
	] as const)("still counts by its record where %s", async (_, said) => {
		leftOpen("gone");
		const ended: NodeEnded = new Set();
		const signs = useSigns(booted, undefined, { ...node(said), ended });

		const live = await signs.liveSessions?.();
		const folders = await signs.sessionFolders?.();

		expect({
			live: [...(live ?? [])],
			folders,
			ended: [...ended],
		}).toEqual({ live: ["gone"], folders: [folderOf("gone")], ended: [] });
	});

	it("keeps its folder while the mesh shows it, whatever the node says", async () => {
		leftOpen("gone");

		const folders = await sessionFolders(
			async () => [{ ...presence("gone"), cwd: folderOf("gone") }],
			{ ended: { by: async () => new Set(["gone"]) } },
		);

		expect(folders).toEqual([folderOf("gone")]);
	});

	it("is no session's folder where nothing but its record names it", async () => {
		leftOpen("gone");
		leftOpen("here");
		const passed: string[] = [];

		const folders = await sessionFolders(async () => [], {
			ended: {
				by: async () => new Set(["gone"]),
				passed: (session) => passed.push(session),
			},
		});

		expect({ folders, passed }).toEqual({
			folders: [folderOf("here")],
			passed: ["gone"],
		});
	});

	it("is handed to the reading for a tree about to go, as the run first heard it", async () => {
		leftOpen("gone");
		const reader = node({ answers: [[free("gone")]] });
		const signs = useSigns(booted, undefined, reader);

		await signs.liveSessions?.();
		await signs.busyAmong?.([folderOf("gone")]);
		const [asked] = busy.asks as ParkedAsks[];

		expect({
			ended: [...((await asked?.ended?.by()) ?? [])],
			times: reader.asked.times,
		}).toEqual({ ended: ["gone"], times: 1 });
	});
});

describe("a sweep's line", () => {
	it("says how many sessions the node's word stopped counting, and which", async () => {
		leftOpen("gone");
		machine.said = { stands: new Map(), answers: [[free("gone")]] };
		const host = installTestHost();

		try {
			await sweepAndLog({
				claimed: () => ({ held: [], untilSpent: [] }),
				swept() {},
			});
		} finally {
			host.dispose();
		}

		const line: unknown = JSON.parse(
			readFileSync(
				join(root, "state", "pi", "agentic-harness.pi", "work", "sweep.log"),
				"utf8",
			).trim(),
		);
		expect(line).toMatchObject({
			nodeEnded: { sessions: 1, first: ["gone"] },
		});
	});
});

describe("the node's word of who ended", () => {
	it("is asked once a run however often its signs are asked", async () => {
		leftOpen("gone");
		const reader = node({ answers: [[free("gone")]] });
		const signs = useSigns(booted, undefined, reader);

		await signs.liveSessions?.();
		await signs.sessionFolders?.();
		await signs.liveSessions?.();
		await signs.busyAmong?.([folderOf("gone")]);

		expect(reader.asked.times).toBe(1);
	});

	it("is not asked where no record alone counts a session", async () => {
		const reader = node({ answers: [[free("gone")]] });
		const signs = useSigns(booted, undefined, reader);

		await signs.liveSessions?.();
		await signs.sessionFolders?.();

		expect(reader.asked.times).toBe(0);
	});
});
