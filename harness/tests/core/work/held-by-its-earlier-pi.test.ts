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
import {
	type HolderRow,
	heldByOthers,
} from "../../../lib/core/work/holders.ts";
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

/** The pi the session ran in before, as it wrote itself on its record. */
const BEFORE = {
	pid: 2,
	startedAt: STARTED_BEFORE,
	bootId: BOOT,
	startTicks: 74_978_831,
	pidSpace: FENCE_BEFORE,
	ran: SESSION,
};

/** That row as a harness from before rows said their session wrote it. */
const { ran: _, ...UNSAID } = BEFORE;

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
	repo: { key: "github:Harbour/wharf" },
	purpose: "topic",
	branch: "topic",
};

let root: string;
let path: string;
/** The rows a memory said it set aside as its session's earlier pi. */
let aside: unknown[];
beforeEach(() => {
	aside = [];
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
 * an earlier pi left it: its `row`, and the record naming SESSION.
 */
function leftBefore(row: HolderRow = BEFORE, by: Known = RESUMED): TreeMemory {
	const memory = createTreeMemory(join(root, "records"), {
		sessions: () => by.sessions,
		own: () => by.own,
		aside: (at, set) => aside.push({ at, set }),
	});
	const record: HeldTree = {
		identity: treeIdentity(request),
		path,
		providerId: "git-worktree",
		owners: [row],
		sessions: [SESSION],
	};
	memory.remember(record);
	return memory;
}

describe("a session started anew in another fence", () => {
	it("counts the pi it ran in before as no other holder of its tree, and says so", async () => {
		const others = await leftBefore().otherHolders(path, NOW);

		expect(
			{ others, aside },
			"who else holds it, and the row it was told is set aside",
		).toEqual({ others: [], aside: [{ at: path, set: BEFORE }] });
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
	it.each<[string, HolderRow, Known, TickFacts]>([
		[
			// A record's sessions say nothing of a row: a lane that leaves
			// takes its runner's session off and leaves the runner's row,
			// so the record may name the asker alone beside another's row.
			"its row says it ran another session",
			{ ...BEFORE, ran: "session-b" },
			RESUMED,
			NOW,
		],
		[
			"its row says no session, as an older harness wrote it",
			UNSAID,
			RESUMED,
			NOW,
		],
		[
			// A lane's trees name its runner's session beside its own, and
			// the runner's own worktree is not the lane's to take.
			"its row says it ran the session that ran the subagent asking",
			BEFORE,
			{ own: "lane", sessions: ["lane", SESSION] },
			NOW,
		],
		[
			"nothing says which session is the asker's own",
			BEFORE,
			{ own: undefined, sessions: [SESSION] },
			NOW,
		],
		[
			// Of two pis on one session, only the later reads the other so.
			"it started after the asker",
			{ ...BEFORE, startedAt: STARTED_BEFORE + 9_000_000 },
			RESUMED,
			NOW,
		],
		// A session running twice is two holders.
		["it is seen running", BEFORE, RESUMED, SEES_IT_RUN],
		[
			"the asker sees every process and couldn't read them",
			BEFORE,
			RESUMED,
			ABOVE_UNREAD,
		],
	])("still counts that pi where %s", async (_, row, by, facts) => {
		const others = await leftBefore(row, by).otherHolders(path, facts);

		expect({ others, aside }).toEqual({ others: [row], aside: [] });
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
		expect(memory.recall()[0]?.owners, "the rows its record names").toEqual([
			BEFORE,
			expect.objectContaining({ pidSpace: FENCE_NOW, ran: SESSION }),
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

	it("refuses a worktree whose row says no session, as held", async () => {
		const broker = createTreeBroker({
			providers: [removing()],
			memory: inItsFence(leftBefore(UNSAID)),
		});

		await expect(broker.ensure(request)).rejects.toThrow(
			/is the worktree for this branch.*pid 2.*different branch/s,
		);
	});
});

describe("what a session is told of who else holds a worktree", () => {
	const HERE = { pid: 4242, startedAt: 1, pidSpace: FENCE_NOW };
	const RUNS = "another running session (pid 4242) is working in it";
	const UNSEEN = `its record names a session counted in another pid namespace (pid 2 in ${FENCE_BEFORE}), not seen to have ended from here`;
	const told = (holders: string): string =>
		`/trees/theirs is the worktree for this branch, and ${holders}. A worktree is one session's at a time, so name a different branch for this work.`;

	it.each([
		["a holder counted in its own pid namespace runs", [HERE], RUNS],
		[
			"a holder whose record names no namespace runs",
			[{ pid: 4242, startedAt: 1 }],
			RUNS,
		],
		[
			"a holder whose namespace isn't a name runs",
			[{ pid: 4242, startedAt: 1, pidSpace: "" }],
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
