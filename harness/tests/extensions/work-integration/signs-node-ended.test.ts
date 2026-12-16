/**
 * A session the machine's node says ended, asked as a word that frees
 * must be, stops counting by its record alone: its record no longer
 * names it live, and its folder no longer keeps the tree it lies in.
 *
 * A record left open by a crash, one lost within a day and one parked
 * before a boot each kept a session's trees whatever the node knew of
 * it. The mesh, a host's roster and a record written since the word
 * was asked for still count one, and no node, a node that says
 * nothing or a word that may not free, as on a Mac, frees nothing.
 */

import {
	mkdirSync,
	mkdtempSync,
	readFileSync,
	realpathSync,
	rmSync,
	utimesSync,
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
import type { UseSigns } from "../../../lib/core/work/in-use.ts";
import type {
	ClaimSaid,
	SessionSaid,
} from "../../../lib/core/work/node-frees.ts";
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
// the real one does of every tree, and takes one tree cut for `z-went`.
vi.mock("../../../lib/core/work/sweep.ts", () => ({
	sweepEndedTrees: async (signs: UseSigns) => {
		await signs.liveSessions?.();
		return {
			taken: [{ path: "/trees/went", why: "ended", sessions: ["z-went"] }],
			refused: [],
			kept: [],
			dropped: [],
			branches: [],
		};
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

const HOUR_MS = 60 * 60 * 1000;

/** The folder the record of `sessionId` says it works in. */
const folderOf = (sessionId: string): string => join(root, "work", sessionId);

/** How a record that still counts its session was left. */
type Left = "open" | "lost" | "parked";

/**
 * Writes a record that counts its session: left open, as a crash
 * leaves one; lost an hour ago; or parked two days before a boot an
 * hour old. Its file is dated an hour back, as one nothing has written
 * since, unless `written` says when.
 */
function recorded(
	sessionId: string,
	left: Left = "open",
	written = Date.now() - HOUR_MS,
): void {
	const sessions = join(
		root,
		"state",
		"pi",
		"agentic-harness.pi",
		"quest-workflow",
		"sessions",
	);
	mkdirSync(sessions, { recursive: true });
	const ago = (ms: number) => new Date(Date.now() - ms).toISOString();
	const ended = {
		open: {},
		lost: { closedAt: ago(HOUR_MS), endReason: "died" },
		parked: { closedAt: ago(48 * HOUR_MS), endReason: "parked" },
	}[left];
	const file = join(sessions, `${sessionId}.json`);
	writeFileSync(
		file,
		JSON.stringify({
			sessionId,
			instanceId: "instance",
			cwd: folderOf(sessionId),
			openedAt: ago(72 * HOUR_MS),
			...ended,
		}),
	);
	utimesSync(file, new Date(written), new Date(written));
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

/** A word that names `sessions`, counting how often it is asked for. */
function word(...sessions: string[]) {
	const asked = { times: 0 };
	return {
		asked,
		by: async () => {
			asked.times += 1;
			return { sessions: new Set(sessions), since: Date.now() };
		},
	};
}

const booted = (): number => Date.now() - HOUR_MS;

/** What a run's signs say of who is live and where, in order. */
async function counted(signs: UseSigns) {
	const live = await signs.liveSessions?.();
	const folders = await signs.sessionFolders?.();
	return { live: [...(live ?? [])].sort(), folders: [...(folders ?? [])] };
}

describe("a session the node says ended", () => {
	const LEFT: readonly Left[] = ["open", "lost", "parked"];

	it.each(LEFT)(
		"is not live by a record left %s, nor its folder a session's, and the run says which",
		async (left) => {
			recorded("gone", left);
			recorded("here", left);
			const ended: NodeEnded = { sessions: new Set() };
			const signs = useSigns(booted, undefined, {
				...node({ answers: [[free("gone")]] }),
				ended,
			});

			expect({
				...(await counted(signs)),
				ended: [...ended.sessions],
			}).toEqual({
				live: ["here"],
				folders: [folderOf("here")],
				ended: ["gone"],
			});
		},
	);

	const DARWIN =
		"this machine lays no worker socket, and nothing shows its fence keeps a command from serving a socket in a node's place";

	it.each([
		[
			"the node's word may not free, as with its switch off",
			{ unfreed: "switched off", whole: [[free("gone")]] },
			"switched off",
		],
		[
			"the machine lays no worker socket and is not Linux, as a Mac",
			{ unfreed: DARWIN, whole: [[free("gone")]] },
			DARWIN,
		],
		[
			"a node wasn't read",
			{ answers: [[free("gone")]], unread: "no answer" },
			"no answer",
		],
		[
			"the system's own reader was blind to a node",
			{
				answers: [[free("gone")]],
				blind: { nodes: [{ realm: "work", why: "no answer" }] },
			},
			"the system's own reader couldn't read a node",
		],
		[
			"the node's reader fails",
			new Error("spawn mycelium ENOENT"),
			"the node's word couldn't be asked for",
		],
	] as const)(
		"still counts by its record where %s, and the run says why",
		async (_, said, unfreed) => {
			recorded("gone");
			const ended: NodeEnded = { sessions: new Set() };
			const signs = useSigns(booted, undefined, { ...node(said), ended });

			expect({
				...(await counted(signs)),
				ended: [...ended.sessions],
				said: nodeEndedSaid(ended),
			}).toEqual({
				live: ["gone"],
				folders: [folderOf("gone")],
				ended: [],
				said: { nodeEnded: { sessions: 0, unfreed } },
			});
		},
	);

	it("still counts where no node says anything of it, with nothing to say why", async () => {
		recorded("gone");
		const ended: NodeEnded = { sessions: new Set() };
		const signs = useSigns(booted, undefined, {
			...node({ answers: [[]] }),
			ended,
		});

		expect({ ...(await counted(signs)), said: nodeEndedSaid(ended) }).toEqual({
			live: ["gone"],
			folders: [folderOf("gone")],
			said: {},
		});
	});

	it("counts again by a record written since the word was asked for, as a restore writes it", async () => {
		recorded("gone");
		const signs = useSigns(booted, undefined, {
			...node({ answers: [[free("gone")]] }),
		});

		const before = await counted(signs);
		recorded("gone", "open", Date.now());

		expect({ before, after: await counted(signs) }).toEqual({
			before: { live: [], folders: [] },
			after: { live: ["gone"], folders: [folderOf("gone")] },
		});
	});

	it("counts by a record written since the node's readers were started, whenever the word is used", async () => {
		recorded("gone");
		const signs = useSigns(booted, undefined, {
			...node({ answers: [[free("gone")]], askedAt: Date.now() - 2 * HOUR_MS }),
		});

		expect(await counted(signs)).toEqual({
			live: ["gone"],
			folders: [folderOf("gone")],
		});
	});

	it("is live by its record while a host's roster keeps it, and the word is not asked for", async () => {
		// A roster names a session by its own id's shape.
		const hosted = "01a1b8be-44ff-77aa-be03-5ca923cefb70";
		recorded(hosted);
		const rosters = join(
			root,
			"state",
			"pi",
			"agentic-harness.pi",
			"host-rosters",
		);
		mkdirSync(rosters, { recursive: true });
		writeFileSync(
			join(rosters, "work-background.json"),
			JSON.stringify({
				v: 1,
				key: "work-background",
				sessions: [
					{
						sessionId: hosted,
						file: "/logs/hosted.jsonl",
						cwd: "/hosted",
						attended: false,
						since: "2026-11-11T00:30:00.000Z",
					},
				],
			}),
		);
		const reader = node({ answers: [[free(hosted)]] });
		const signs = useSigns(booted, undefined, reader);

		expect({ ...(await counted(signs)), asked: reader.asked.times }).toEqual({
			live: [hosted],
			folders: [folderOf(hosted), "/hosted"],
			asked: 0,
		});
	});

	it("keeps its folder while the mesh shows it, and the word is not asked for", async () => {
		recorded("gone");
		const ended = word("gone");
		const passed: string[] = [];

		const folders = await sessionFolders(
			async () => [{ ...presence("gone"), cwd: "/elsewhere" }],
			{ ended: { ...ended, passed: (session) => passed.push(session) } },
		);

		expect({ folders, passed, asked: ended.asked.times }).toEqual({
			// Where the mesh says it runs, and the folder its record names.
			folders: ["/elsewhere", folderOf("gone")],
			passed: [],
			asked: 0,
		});
	});

	it("is no session's folder where nothing but its record names it", async () => {
		recorded("gone");
		recorded("here");
		const passed: string[] = [];

		const folders = await sessionFolders(async () => [], {
			ended: { ...word("gone"), passed: (session) => passed.push(session) },
		});

		expect({ folders, passed }).toEqual({
			folders: [folderOf("here")],
			passed: ["gone"],
		});
	});
});

describe("the reading for a tree about to go", () => {
	it("is handed the word as the run first heard it, which leaves the folder out", async () => {
		recorded("gone");
		const reader = node({ answers: [[free("gone")]] });
		const signs = useSigns(booted, undefined, reader);

		await signs.liveSessions?.();
		await signs.busyAmong?.([folderOf("gone")]);
		const [asked] = busy.asks as ParkedAsks[];

		expect({
			folders: await sessionFolders(async () => [], asked),
			times: reader.asked.times,
		}).toEqual({ folders: [], times: 1 });
	});

	it("never starts the hearing: a run that heard nothing passes over nothing there", async () => {
		recorded("gone");
		const reader = node({ answers: [[free("gone")]] });
		const signs = useSigns(booted, undefined, reader);

		await signs.busyAmong?.([folderOf("gone")]);
		const [asked] = busy.asks as ParkedAsks[];

		expect({
			folders: await sessionFolders(async () => [], asked),
			times: reader.asked.times,
		}).toEqual({ folders: [folderOf("gone")], times: 0 });
	});
});

describe("a sweep's line", () => {
	it("says how many sessions the node's word stopped counting, the one a taken tree was cut for first", async () => {
		recorded("a-gone");
		recorded("z-went");
		machine.said = {
			stands: new Map(),
			answers: [[free("a-gone"), free("z-went")]],
		};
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
			nodeEnded: { sessions: 2, first: ["z-went", "a-gone"] },
		});
	});

	it("names five at the most, those a tree that went was cut for first, and nothing of a run that heard none", () => {
		const ended: NodeEnded = {
			sessions: new Set(["f", "e", "d", "c", "b", "a"]),
		};

		expect({
			said: nodeEndedSaid(ended, ["e", "elsewhere"]),
			saidOfNone: nodeEndedSaid({ sessions: new Set() }),
		}).toEqual({
			said: { nodeEnded: { sessions: 6, first: ["e", "a", "b", "c", "d"] } },
			saidOfNone: {},
		});
	});
});

describe("the node's word of who ended", () => {
	it("is asked for once a run however often its signs are asked", async () => {
		recorded("gone");
		const reader = node({ answers: [[free("gone")]] });
		const signs = useSigns(booted, undefined, reader);

		await counted(signs);
		await counted(signs);

		expect(reader.asked.times).toBe(1);
	});

	it("is not asked for after a run's first asking found no record alone counting a session", async () => {
		const reader = node({ answers: [[free("gone")]] });
		const signs = useSigns(booted, undefined, reader);

		const before = await counted(signs);
		// A session that crashes mid-run: its record counts it now, and
		// the next asking may be under a record's lock.
		recorded("gone");

		expect({
			before,
			after: await counted(signs),
			asked: reader.asked.times,
		}).toEqual({
			before: { live: [], folders: [] },
			after: { live: ["gone"], folders: [folderOf("gone")] },
			asked: 0,
		});
	});
});
