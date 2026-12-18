/**
 * A session whose trees can't be told is held from an ordered carry,
 * saying why, and in words even where what was thrown says nothing: a
 * carry that can't see a tree mustn't leave it behind unasked. One
 * holding a tree the room it would go to doesn't take is held too,
 * naming the tree, while it still runs here, and so is one holding a
 * tree bound for a room's shared trees where the room's own word, as
 * its order holds it, doesn't say its pi-carry makes one.
 */

import { execFileSync } from "node:child_process";
import { mkdirSync, mkdtempSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import type { ExtensionContext } from "@earendil-works/pi-coding-agent";
import { describe, expect, it, vi } from "vitest";
import { orderedHolds } from "../../../extensions/mesh-workflow/peer/ordered-holds.ts";
import { createBoard } from "../../../lib/mesh/lease.ts";

// What reading the trees a session holds throws, or the trees it reads,
// while a test sets them.
const reading = vi.hoisted(() => ({
	throws: undefined as Error | undefined,
	trees: undefined as string[] | undefined,
	/** Whether this machine reads as a room. */
	room: false,
	/** The gits out now, and the most there were at once. */
	out: 0,
	most: 0,
}));
vi.mock("../../../lib/internal/room/place.ts", async (importOriginal) => {
	const place =
		await importOriginal<
			typeof import("../../../lib/internal/room/place.ts")
		>();
	const at = "/skiff/trees";
	const room = { trees: at, store: at, making: at, aside: at };
	return {
		...place,
		roomShared: () => (reading.room ? room : place.roomShared()),
	};
});
vi.mock("../../../lib/core/exec/index.ts", async (importOriginal) => {
	const execs =
		await importOriginal<typeof import("../../../lib/core/exec/index.ts")>();
	return {
		...execs,
		spawnExec: (): ReturnType<typeof execs.spawnExec> => {
			const run = execs.spawnExec();
			return async (...args) => {
				reading.out += 1;
				reading.most = Math.max(reading.most, reading.out);
				try {
					return await run(...args);
				} finally {
					reading.out -= 1;
				}
			};
		},
	};
});
vi.mock("../../../lib/internal/work-records.ts", async (importOriginal) => {
	const records =
		await importOriginal<
			typeof import("../../../lib/internal/work-records.ts")
		>();
	return {
		...records,
		treesHeldByNow: async (
			...args: Parameters<typeof records.treesHeldByNow>
		) => {
			if (reading.throws) throw reading.throws;
			if (reading.trees) return reading.trees;
			return records.treesHeldByNow(...args);
		},
	};
});

/** A fresh git tree with no rebase under way. */
function gitTree(): string {
	const tree = mkdtempSync(join(tmpdir(), "ordered-trees-git-"));
	execFileSync("git", ["init", "-q", tree]);
	return tree;
}

/** Said for what was thrown that said nothing, as carrying's messageOf words it. */
const SILENT = "something was thrown that said nothing of why";

const SESSION = "01a19111-trees";

/** An idle session with nothing typed, no messages waiting and no jobs. */
const ctx = {
	hasUI: false,
	isIdle: () => true,
	hasPendingMessages: () => false,
	sessionManager: { getSessionId: () => SESSION },
} as unknown as ExtensionContext;

/** A room, as its provider names one. */
const ROOM = "skiff-cloud-room-lane-1";

/**
 * What is said of a tree made here that `ROOM` doesn't take: named as
 * it lies under home where the temporary folder is within it.
 */
const UNTAKEN = new RegExp(
	`it holds \\S*ordered-trees-git-\\w+, which ${ROOM} doesn't take`,
);

/**
 * What holds a session holding nothing else, as an ordered carry asks
 * after its run, of the machine `to` where it names one.
 */
const holds = (to?: string, takes?: string) =>
	orderedHolds(
		{
			ctx,
			events: undefined,
			prompts: 0,
			board: createBoard(mkdtempSync(join(tmpdir(), "ordered-trees-"))),
			session: SESSION,
			...(to === undefined
				? {}
				: { going: { to, ...(takes === undefined ? {} : { takes }) } }),
		},
		true,
	);

describe("a session whose trees can't be told", () => {
	it("is held, saying why", async () => {
		reading.throws = new Error("the records folder is gone");
		try {
			expect(await holds()).toBe(
				"the trees it holds can't be told: the records folder is gone",
			);
		} finally {
			reading.throws = undefined;
		}
	});

	it("is held in words where what was thrown says nothing", async () => {
		reading.throws = Object.assign(new Error("said"), { message: "" });
		try {
			expect(await holds()).toBe(`the trees it holds can't be told: ${SILENT}`);
		} finally {
			reading.throws = undefined;
		}
	});

	it("isn't held when they can be told and none has a rebase halted", async () => {
		reading.trees = [gitTree()];
		try {
			expect(await holds()).toBeUndefined();
		} finally {
			reading.trees = undefined;
		}
	});

	it("is held, naming the tree, when one it holds has a rebase halted", async () => {
		const clean = gitTree();
		const halted = gitTree();
		mkdirSync(join(halted, ".git", "rebase-merge"));
		reading.trees = [clean, halted];
		try {
			expect(await holds()).toBe(`a rebase is halted part-way in ${halted}`);
		} finally {
			reading.trees = undefined;
		}
	});

	/** Twelve trees, the fourth, eighth and twelfth with a rebase halted. */
	const twelve = () => {
		const trees = Array.from({ length: 12 }, gitTree);
		for (const at of [3, 7, 11]) {
			mkdirSync(join(trees[at] ?? "", ".git", "rebase-apply"));
		}
		return trees;
	};

	// What is said is still the first of them as they were given.
	it("looks at its trees several at a time on a room, and names the first given with a rebase halted", async () => {
		const trees = twelve();
		reading.trees = trees;
		reading.room = true;
		reading.most = 0;
		try {
			expect(await holds()).toBe(`a rebase is halted part-way in ${trees[3]}`);
			expect(reading.most, "the most gits out at once").toBeGreaterThan(1);
		} finally {
			reading.trees = undefined;
			reading.room = false;
		}
	});

	// A person's machine is given no more gits at once for a carry.
	it("looks at each alone off a room, up to the first with a rebase halted", async () => {
		const trees = twelve();
		reading.trees = trees;
		reading.most = 0;
		try {
			expect(await holds()).toBe(`a rebase is halted part-way in ${trees[3]}`);
			expect(reading.most, "the most gits out at once").toBe(1);
		} finally {
			reading.trees = undefined;
		}
	});
});

describe("a session holding a tree a room doesn't take", () => {
	it("is held from a carry to a room, naming the tree and the room", async () => {
		reading.trees = [gitTree()];
		try {
			expect(await holds(ROOM)).toMatch(new RegExp(`^${UNTAKEN.source}$`));
		} finally {
			reading.trees = undefined;
		}
	});

	// A carry leaves a tree on no branch here (carry-away.ts), so the
	// room is never asked to take it.
	it("isn't held from a carry to a room for a tree on no branch, which stays here", async () => {
		const tree = gitTree();
		const as = ["-c", "user.name=Test", "-c", "user.email=t@example.com"];
		const run = (...args: string[]) =>
			execFileSync("git", ["-C", tree, "-c", "commit.gpgsign=false", ...args]);
		run(...as, "commit", "-q", "--allow-empty", "-m", "one");
		run("checkout", "-q", "--detach");
		reading.trees = [tree];
		try {
			expect(await holds(ROOM)).toBeUndefined();
		} finally {
			reading.trees = undefined;
		}
	});

	it("isn't held from a carry to a machine that is no room", async () => {
		reading.trees = [gitTree()];
		try {
			expect(await holds("skiff")).toBeUndefined();
		} finally {
			reading.trees = undefined;
		}
	});

	it("is held for a rebase halted in it and for the room, both said", async () => {
		const halted = gitTree();
		mkdirSync(join(halted, ".git", "rebase-merge"));
		reading.trees = [halted];
		try {
			const why = await holds(ROOM);

			expect(why).toContain(`a rebase is halted part-way in ${halted}`);
			expect(why).toMatch(UNTAKEN);
		} finally {
			reading.trees = undefined;
		}
	});

	// A leaving machine can't see a room, so the room's own word comes
	// in the order: a tree bound for its shared trees is carried only
	// where that word says its pi-carry makes one.
	it("is held for a tree bound for the room's shared trees where the order holds the room's word and it says nothing, and goes where it says so or no word came", async () => {
		const home = mkdtempSync(join(tmpdir(), "ordered-trees-home-"));
		const tree = join(home, "wharf", "trees", "app", "src");
		mkdirSync(tree, { recursive: true });
		execFileSync("git", ["init", "-q", tree]);
		vi.stubEnv("HOME", home);
		reading.trees = [tree];
		try {
			expect(await holds(ROOM, "unsaid"), "a room that says nothing").toBe(
				`it holds ~/wharf/trees/app/src, which ${ROOM} makes in the trees its sessions share only with a pi-carry that says so, and the room declared nothing of its pi-carry: \`pi-carry takes\`, run there, prints what to declare`,
			);
			expect(
				await holds(ROOM, '{"takes":1,"roomTrees":true}'),
				"a room that says it makes one",
			).toBeUndefined();
			expect(await holds(ROOM), "an order with no word").toBeUndefined();
		} finally {
			reading.trees = undefined;
			vi.unstubAllEnvs();
		}
	});

	it("is held once, for trees that can't be told, where they can't be read for a room", async () => {
		reading.throws = new Error("the records folder is gone");
		try {
			expect(await holds(ROOM)).toBe(
				"the trees it holds can't be told: the records folder is gone",
			);
		} finally {
			reading.throws = undefined;
		}
	});
});
