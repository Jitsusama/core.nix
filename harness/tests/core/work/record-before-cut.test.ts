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

import {
	mkdirSync,
	mkdtempSync,
	readdirSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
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
					mkdirSync(path, { recursive: true });
					writeFileSync(join(path, "half"), "cut");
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

		expect(provider().stands?.(held)).toBe(false);
		mkdirSync(held.path, { recursive: true });
		expect(provider().stands?.(held)).toBe(true);
	});
});
