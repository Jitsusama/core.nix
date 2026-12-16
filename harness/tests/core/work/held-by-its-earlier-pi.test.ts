/**
 * A session started anew in another fence still holds its trees.
 *
 * A fence's pi is pid 2 in a pid namespace of its own, and a session
 * started again, as a park woken or a harness laid anew starts it, runs
 * in a new one. The record of a tree it cut names the pi it ran in
 * before, which its new pi can't see ended. On 16 December DATLCL's
 * release of a clean, pushed worktree so left its folder, git's entry
 * and that row, took the session's id off the record and said
 * «Released»; an hour on the session was refused its own tree as held
 * by «another running session (pid 2)».
 */

import { existsSync, mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	createTreeBroker,
	type HeldTree,
	type TreeProvider,
} from "../../../lib/core/work/broker.ts";
import { heldByOthers } from "../../../lib/core/work/holders.ts";
import {
	createTreeMemory,
	type TreeMemory,
} from "../../../lib/core/work/memory.ts";
import { type TreeRequest, treeIdentity } from "../../../lib/core/work/tree.ts";
import { MACHINES_OWN } from "../../../lib/internal/process/pid-namespace.ts";
import type { TickFacts } from "../../../lib/internal/process-ticks.ts";

/** The fence the session's pi ran in when it cut the tree. */
const FENCE_BEFORE = "pid:[4026532911]";
/** The fence it runs in now. */
const FENCE_NOW = "pid:[4026532908]";
const BOOT = "92ca7057-7c37-45d4-91e0-3f0f718b73f4";
const STARTED_BEFORE = 1_797_425_824_310;

/** The session, which outlives each pi it runs in. */
const SESSION = "session-a";

/** The pi the session ran in before, as its record names it. */
const BEFORE = {
	pid: 2,
	startedAt: STARTED_BEFORE,
	bootId: BOOT,
	startTicks: 74_978_831,
	pidSpace: FENCE_BEFORE,
};

/**
 * What the session's pi reads of the machine now: its own fence, where
 * pid 2 is itself with another start, and no process of any other.
 */
const NOW: TickFacts = {
	alive: () => true,
	startedAt: async () => STARTED_BEFORE + 7_413_090,
	startTicks: async () => 75_720_140,
	bootId: () => BOOT,
	pidSpace: () => FENCE_NOW,
};

/** A reading of the processes counted below a reader: that earlier pi. */
const below = (whole: boolean): NonNullable<TickFacts["nested"]> => {
	const { pid, startTicks, startedAt, pidSpace } = BEFORE;
	const processes = whole ? [{ pid, startTicks, startedAt, pidSpace }] : [];
	return async () => ({ began: Date.now(), whole, processes });
};

/** A fence that sees that earlier pi running in a fence below its own. */
const SEES_IT_RUN: TickFacts = { ...NOW, nested: below(true) };

/** The machine's own namespace, its reading of the processes cut short. */
const ABOVE_UNREAD: TickFacts = {
	...NOW,
	pidSpace: () => MACHINES_OWN,
	nested: below(false),
};

const request: TreeRequest = {
	intent: "worktree",
	repo: { key: "github:Harbour/world" },
	purpose: "topic",
	branch: "topic",
};

let root: string;
let path: string;
beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "earlier-pi-"));
	path = join(root, "tree");
	mkdirSync(path);
});
afterEach(() => {
	rmSync(root, { recursive: true, force: true });
});

/** Who a memory is made for: its own session, and those its trees name. */
interface Known {
	own: string | undefined;
	sessions: readonly string[];
}

/** The session started anew: its trees name it, and it is its own. */
const RESUMED: Known = { own: SESSION, sessions: [SESSION] };

/**
 * The memory of the conversation `by`, holding the worktree's record as
 * the earlier pi left it, naming `sessions`, or with none where null.
 */
function leftBefore(
	sessions: readonly string[] | null = [SESSION],
	by: Known = RESUMED,
): TreeMemory {
	const memory = createTreeMemory(join(root, "records"), {
		sessions: () => by.sessions,
		own: () => by.own,
	});
	const record: HeldTree = {
		identity: treeIdentity(request),
		path,
		providerId: "git-worktree",
		owners: [BEFORE],
		...(sessions === null ? {} : { sessions: [...sessions] }),
	};
	memory.remember(record);
	return memory;
}

describe("a session started anew in another fence", () => {
	it("counts the pi it ran in before as no other holder of its tree", async () => {
		expect(
			await leftBefore().otherHolders(path, NOW),
			"the record names this session alone, and that pi is not seen running",
		).toEqual([]);
	});

	it("gives its tree back whole, leaving no record of it", async () => {
		const memory = leftBefore();
		let taken = 0;

		const kept = await memory.releaseHeldAlone(
			path,
			async () => {
				taken += 1;
				rmSync(path, { recursive: true });
			},
			NOW,
		);

		expect(
			{ kept, taken, records: memory.recall() },
			"how many still hold it, how often its folder was taken, and what is recorded",
		).toEqual({ kept: 0, taken: 1, records: [] });
	});

	// Each is a row nothing says is the asker's own earlier pi, ended.
	it.each<[string, readonly string[] | null, Known, TickFacts]>([
		[
			"the record names another session too",
			[SESSION, "session-b"],
			RESUMED,
			NOW,
		],
		["the record names no session", null, RESUMED, NOW],
		[
			// A lane's trees name its runner's session beside its own, and
			// the runner's own worktree is not the lane's to take.
			"the session named ran the subagent asking",
			[SESSION],
			{ own: "lane", sessions: ["lane", SESSION] },
			NOW,
		],
		[
			"nothing says which session is the asker's own",
			[SESSION],
			{ own: undefined, sessions: [SESSION] },
			NOW,
		],
		// A session running twice is two holders.
		["that pi is seen running", [SESSION], RESUMED, SEES_IT_RUN],
		[
			"the asker sees every process and couldn't read them",
			[SESSION],
			RESUMED,
			ABOVE_UNREAD,
		],
	])("still counts that pi where %s", async (_, sessions, by, facts) => {
		expect(await leftBefore(sessions, by).otherHolders(path, facts)).toEqual([
			BEFORE,
		]);
	});
});

/** `real`, asked as the session's pi in its fence now reads the machine. */
function inItsFence(real: TreeMemory): TreeMemory {
	const seated: Partial<TreeMemory> = {
		otherHolders: (at) => real.otherHolders(at, NOW),
		rememberHeldByUs: (held, _, how) => real.rememberHeldByUs(held, NOW, how),
		releaseHeldAlone: (at, take) => real.releaseHeldAlone(at, take, NOW),
		heldByUs: (trees) => real.heldByUs(trees, NOW),
		goingState: (tree) => real.goingState(tree, NOW),
	};
	return Object.assign(Object.create(real) as TreeMemory, seated);
}

/** A provider that finds the tree where it stands and removes its folder. */
function removing(released: string[] = []): TreeProvider {
	return {
		id: "git-worktree",
		specificity: 0,
		appliesTo: () => true,
		ensure: async () => ({ path }),
		release: async (held) => {
			released.push(held.path);
			rmSync(held.path, { recursive: true });
		},
	};
}

describe("the broker of a session started anew in another fence", () => {
	it("hands the session its own worktree again", async () => {
		const memory = leftBefore();
		const broker = createTreeBroker({
			providers: [removing()],
			memory: inItsFence(memory),
		});

		const held = await broker.ensure(request);

		expect(held.path, "the tree it is handed").toBe(path);
		expect(memory.recall()[0]?.sessions, "the sessions it names").toEqual([
			SESSION,
		]);
	});

	it("releases its worktree whole: folder, provider's entry and record", async () => {
		const memory = leftBefore();
		const released: string[] = [];
		const broker = createTreeBroker({
			providers: [removing(released)],
			memory: inItsFence(memory),
		});
		const [held] = memory.recall();
		if (held === undefined) throw new Error("the record was not written");

		const outcome = await broker.release(held);

		expect(
			{ outcome, released, stands: existsSync(path), left: memory.recall() },
			"what the release answered, what the provider removed and what is left",
		).toEqual({
			outcome: { kind: "released" },
			released: [path],
			stands: false,
			left: [],
		});
	});

	it("refuses a worktree whose record names no session, as held", async () => {
		const broker = createTreeBroker({
			providers: [removing()],
			memory: inItsFence(leftBefore(null)),
		});

		await expect(broker.ensure(request)).rejects.toThrow(
			/is the worktree for this branch.*pid 2.*different branch/s,
		);
	});
});

describe("what a session is told of who else holds a worktree", () => {
	const HERE = { pid: 4242, startedAt: 1, pidSpace: FENCE_NOW };
	const RUNS = "another running session (pid 4242) is working in it";
	const UNSEEN = `its record names a session this one can't see (pid 2, counted in ${FENCE_BEFORE}), so whether it still works in it can't be told from here`;
	const told = (holders: string): string =>
		`/trees/theirs is the worktree for this branch, and ${holders}. A worktree is one session's at a time, so name a different branch for this work.`;

	it.each([
		["a holder counted in its own pid namespace runs", [HERE], RUNS],
		[
			"a holder whose record names no namespace runs",
			[{ pid: 4242, startedAt: 1 }],
			RUNS,
		],
		["a holder in another, never that it runs", [BEFORE], UNSEEN],
		["each kind, where both hold it", [HERE, BEFORE], `${RUNS}, and ${UNSEEN}`],
	])("says %s", (_, others, holders) => {
		expect(heldByOthers("/trees/theirs", others, FENCE_NOW)).toBe(
			told(holders),
		);
	});

	it("says a holder runs to the machine's own namespace, which sees every process", () => {
		expect(heldByOthers("/trees/theirs", [BEFORE], MACHINES_OWN)).toBe(
			told("another running session (pid 2) is working in it"),
		);
	});
});
