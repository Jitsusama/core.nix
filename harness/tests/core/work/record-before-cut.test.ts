/**
 * A tree is written down before it is cut, and a record whose path
 * doesn't read is its provider's to judge.
 *
 * Two roads left a tree standing that no record named. A cut was
 * recorded only once its provider answered, so a session killed inside
 * a cut that takes minutes left whatever stood by then to nobody. And a
 * reading dropped any record whose path didn't read, though the folder
 * above it may only have been unreadable, or a provider's tree may stand
 * as more than the folder its record names.
 */

import { mkdirSync, mkdtempSync, readdirSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { standsBy } from "../../../lib/core/work/being-cut.ts";
import {
	createTreeBroker,
	type HeldTree,
	type TreeProvider,
} from "../../../lib/core/work/broker.ts";
import { createTreeMemory } from "../../../lib/core/work/memory.ts";
import { createGitTreeProvider } from "../../../lib/core/work/providers/git.ts";
import { type TreeRequest, treeIdentity } from "../../../lib/core/work/tree.ts";

let root: string;

beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "work-record-before-cut-"));
});

afterEach(() => {
	rmSync(root, { recursive: true, force: true });
});

const records = (): string => join(root, "cut");
const memoryAt = () => createTreeMemory(records());
const pathFor = (request: TreeRequest): string =>
	join(root, "trees", request.purpose);

/** The record files on disk, whatever a reading makes of them. */
function filed(): string[] {
	try {
		return readdirSync(records()).filter((name) => name.endsWith(".json"));
	} catch {
		// No folder yet is no records.
		return [];
	}
}

function asked(purpose: string, branch = purpose): TreeRequest {
	return {
		intent: "worktree",
		repo: { key: "github:o/r" },
		branch,
		purpose,
	};
}

/**
 * A provider that says where its tree will stand, and whose cut is
 * `cut`, handed the path and what another session reads of the records
 * while it runs.
 */
function saying(
	cut: (path: string, during: readonly HeldTree[]) => void,
): TreeProvider {
	return {
		id: "git",
		specificity: 0,
		appliesTo: () => true,
		willStandAt: pathFor,
		async ensure(request: TreeRequest) {
			const path = pathFor(request);
			cut(path, memoryAt().recall());
			return { path };
		},
		async release(held) {
			rmSync(held.path, { recursive: true, force: true });
		},
	};
}

describe("a tree's record is written before its cut", () => {
	it("names the tree as being cut while its provider cuts it", async () => {
		let during: readonly HeldTree[] = [];
		const broker = createTreeBroker({
			providers: [
				saying((path, read) => {
					during = read;
					mkdirSync(path, { recursive: true });
				}),
			],
			memory: memoryAt(),
		});

		const cut = await broker.ensure(asked("fix-410"));

		expect(during.map((one) => one.path)).toEqual([cut.path]);
		expect(during[0]?.identity).toEqual(cut.identity);
		expect(during[0]?.providerId).toBe("git");
		expect(during[0]?.cutting, "marked as being cut").toBeDefined();
		expect(during[0]?.owners, "held by its cutter").toHaveLength(1);
	});

	it("is made whole once the cut ends", async () => {
		let marked = false;
		const broker = createTreeBroker({
			providers: [
				saying((path, read) => {
					marked = read.some((one) => one.cutting !== undefined);
					mkdirSync(path, { recursive: true });
				}),
			],
			memory: memoryAt(),
		});

		const cut = await broker.ensure(asked("fix-410"));

		expect(marked, "marked while it was cut").toBe(true);
		expect(cut.cutting).toBeUndefined();
		const after = memoryAt().recall();
		expect(after.map((one) => one.path)).toEqual([cut.path]);
		expect(after[0]?.cutting).toBeUndefined();
	});

	it("is cleared when the cut fails with nothing standing", async () => {
		let during = 0;
		const broker = createTreeBroker({
			providers: [
				saying((_, read) => {
					during = read.length;
					throw new Error("the remote refused");
				}),
			],
			memory: memoryAt(),
		});

		await expect(broker.ensure(asked("fix-410"))).rejects.toThrow(
			"the remote refused",
		);

		expect(during, "written down while it was cut").toBe(1);
		expect(memoryAt().recall()).toEqual([]);
		expect(filed()).toEqual([]);
		expect(broker.held()).toEqual([]);
	});

	it("stays, marked, when the cut fails with a tree standing", async () => {
		const broker = createTreeBroker({
			providers: [
				saying((path) => {
					mkdirSync(join(path, "half-cut"), { recursive: true });
					throw new Error("the disk filled");
				}),
			],
			memory: memoryAt(),
		});
		const request = asked("fix-410");

		await expect(broker.ensure(request)).rejects.toThrow("the disk filled");

		const after = memoryAt().recall();
		expect(after.map((one) => one.path)).toEqual([pathFor(request)]);
		expect(after[0]?.cutting, "still marked as being cut").toBeDefined();
	});

	it("names a killed cut's tree to the next session, which makes it whole", async () => {
		// A kill can't be caught, so nothing after the cut runs: what it
		// leaves is what a cut that throws with the tree standing leaves.
		const killed = createTreeBroker({
			providers: [
				saying((path) => {
					mkdirSync(path, { recursive: true });
					throw new Error("killed");
				}),
			],
			memory: memoryAt(),
		});
		const request = asked("fix-410");
		await expect(killed.ensure(request)).rejects.toThrow("killed");

		let asks = 0;
		const next = createTreeBroker({
			providers: [
				saying(() => {
					asks += 1;
				}),
			],
			memory: memoryAt(),
		});

		expect(next.held().map((one) => one.path)).toEqual([pathFor(request)]);
		const taken = await next.ensure(request);
		expect(taken.path).toBe(pathFor(request));
		expect(asks, "its provider asked to finish it").toBe(1);
		expect(taken.cutting).toBeUndefined();
		expect(memoryAt().recall()[0]?.cutting).toBeUndefined();
	});

	it("is written after the cut for a provider that can't say where", async () => {
		let during = -1;
		const { willStandAt: _, ...silent } = saying((path, read) => {
			during = read.length;
			mkdirSync(path, { recursive: true });
		});
		const broker = createTreeBroker({
			providers: [silent],
			memory: memoryAt(),
		});

		const cut = await broker.ensure(asked("fix-410"));

		expect(during).toBe(0);
		expect(memoryAt().recall()).toEqual([
			expect.objectContaining({ path: cut.path }),
		]);
	});

	it("leaves a twin's record when a failed cut clears its own", async () => {
		// Two keys filed at one path, as a provider that hands one tree to
		// two branches files it: the first's record is not the cut's to take.
		const shared = join(root, "trees", "shared");
		let fail = false;
		const provider: TreeProvider = {
			...saying(() => undefined),
			willStandAt: () => shared,
			async ensure() {
				if (fail) throw new Error("refused");
				mkdirSync(shared, { recursive: true });
				return { path: shared };
			},
		};
		const broker = createTreeBroker({
			providers: [provider],
			memory: memoryAt(),
		});
		const first = await broker.ensure(asked("one"));
		fail = true;

		await expect(broker.ensure(asked("two"))).rejects.toThrow("refused");

		expect(memoryAt().recall()).toEqual([
			expect.objectContaining({ identity: first.identity, path: shared }),
		]);
	});

	it("keeps no mark a copy read before the cut ended carries", async () => {
		let stale: HeldTree | undefined;
		const broker = createTreeBroker({
			providers: [
				saying((path, read) => {
					[stale] = read;
					mkdirSync(path, { recursive: true });
				}),
			],
			memory: memoryAt(),
		});
		await broker.ensure(asked("fix-410"));
		if (stale === undefined) throw new Error("no record was read mid-cut");
		expect(stale.cutting).toBeDefined();

		await memoryAt().rememberHeldByUs(stale);

		expect(memoryAt().recall()[0]?.cutting).toBeUndefined();
	});

	it("is released without its provider when the cut made nothing", async () => {
		// What a cut killed before its folder was made leaves: a record alone.
		const request = asked("fix-410");
		await memoryAt().rememberHeldByUs(
			{
				identity: treeIdentity(request),
				path: pathFor(request),
				providerId: "git",
			},
			undefined,
			{ cut: { at: 1 } },
		);
		let released = 0;
		const broker = createTreeBroker({
			providers: [
				{
					...saying(() => undefined),
					async release() {
						released += 1;
						throw new Error("nothing is there to remove");
					},
				},
			],
			memory: memoryAt(),
		});
		const [left] = broker.held();
		if (left === undefined) throw new Error("the record wasn't listed");

		expect((await broker.release(left)).kind).toBe("released");
		expect(released).toBe(0);
		expect(filed()).toEqual([]);
	});
});

describe("a record whose path doesn't read is its provider's to judge", () => {
	const tree = (name: string): HeldTree => ({
		identity: treeIdentity(asked(name)),
		path: join(root, "trees", name),
		providerId: "git",
	});

	it("is kept and listed when its provider says the tree stands", () => {
		// As a tree that is a container with its checkout inside: the
		// checkout the record names has gone and the container stands.
		createTreeMemory(records()).remember(tree("contained"));
		const asking: string[] = [];
		const memory = createTreeMemory(records(), {
			stands: (held) => {
				asking.push(held.path);
				return true;
			},
		});

		expect(memory.recall().map((one) => one.path)).toEqual([
			tree("contained").path,
		]);
		expect(asking).toEqual([tree("contained").path]);
		expect(filed()).toHaveLength(1);
	});

	it("stays on disk, unlisted, when nobody can say whether it stands", () => {
		// The trees folder unreadable, or the tree's provider not loaded:
		// a record dropped here is a tree no record names.
		const memory = createTreeMemory(records());
		memory.remember(tree("unread"));

		expect(memory.recall()).toEqual([]);
		expect(filed()).toHaveLength(1);
	});

	it("is dropped when its provider says the tree is gone", () => {
		createTreeMemory(records()).remember(tree("removed"));
		const memory = createTreeMemory(records(), { stands: () => false });

		expect(memory.recall()).toEqual([]);
		expect(filed()).toEqual([]);
	});

	it("asks the provider that cut it, and the folder where it can't say", () => {
		const cut = saying(() => undefined);
		const contained: TreeProvider = { ...cut, stands: () => true };
		const gone = tree("gone");

		expect(standsBy(() => [contained])(gone), "its provider's word").toBe(true);
		expect(standsBy(() => [cut])(gone), "the folder's word").toBe(false);
		expect(standsBy(() => [])(gone), "its provider not loaded").toBe(undefined);
		const carried = { ...gone, providerId: "carried" };
		expect(
			standsBy(() => [], ["carried"])(carried),
			"a carried tree's folder",
		).toBe(false);
	});
});

describe("the git provider answers for its trees", () => {
	const provider = () =>
		createGitTreeProvider({
			exec: async () => ({ code: 1, stdout: "", stderr: "" }),
			stateDir: join(root, "trees"),
		});
	const request = asked("fix-410", "topic");

	it("says where a tree will stand before it is cut", () => {
		expect(provider().willStandAt?.(request)).toBe(
			join(root, "trees", treeIdentity(request).key),
		);
	});

	it("says a tree whose folder is gone no longer stands", () => {
		const held: HeldTree = {
			identity: treeIdentity(request),
			path: join(root, "trees", treeIdentity(request).key),
			providerId: "git-worktree",
		};

		expect(provider().stands?.(held), "its folder gone").toBe(false);
		mkdirSync(held.path, { recursive: true });
		expect(provider().stands?.(held), "its folder made").toBe(true);
	});
});
