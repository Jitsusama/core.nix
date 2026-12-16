/**
 * The quest's own record of a tree an arrival laid on this machine:
 * written from the record the quest keeps of it for the machine it
 * left, only where it keeps one, and never twice.
 */

import {
	chmodSync,
	existsSync,
	mkdirSync,
	readFileSync,
	symlinkSync,
	writeFileSync,
} from "node:fs";
import { hostname } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { listArrived } from "../../../../lib/internal/carry/listed-here.ts";
import { parseQuestFrontMatter } from "../../../../lib/internal/quest/documents/frontmatter.ts";
import type { QuestTree } from "../../../../lib/quest/types.ts";
import { listsAs } from "./support/along.ts";
import { folder, removeAll } from "./support/machines.ts";

const QUEST = "QEST-20261216-LISTED";

const made: string[] = [];
afterEach(() => removeAll(made));

/** A quest's folder whose README lists `trees`. */
function questListing(trees: readonly QuestTree[]): string {
	const quests = folder(made, "quests");
	listsAs({ quests }, QUEST, trees);
	return join(quests, QUEST);
}

/** The trees `dir`'s README lists now. */
function listed(dir: string): readonly QuestTree[] {
	const readme = readFileSync(join(dir, "README.md"), "utf8");
	return parseQuestFrontMatter(readme)?.frontMatter.trees ?? [];
}

/** A folder made as a tree an arrival laid stands. */
function laidAt(...parts: string[]): string {
	const path = join(folder(made, "machine"), ...parts);
	mkdirSync(path, { recursive: true });
	return path;
}

describe("the quest's record of a tree an arrival laid here", () => {
	it("lists it for this machine from the record of the machine it left, on the branch it arrived on", () => {
		const path = laidAt("trees", "w-app");
		const left: QuestTree = {
			path,
			providerId: "room-world-tree",
			branch: "old-name",
			origin: "scaffolded",
			zones: ["//areas/app"],
			host: "kestrel",
		};
		const dir = questListing([left]);

		expect(listArrived(dir, { path, branch: "topic" })).toBe("listed");

		expect(listed(dir)).toEqual([
			left,
			{
				path,
				providerId: "room-world-tree",
				branch: "topic",
				origin: "scaffolded",
				zones: ["//areas/app"],
				host: hostname(),
			},
		]);
	});

	it("knows a tree within another machine's home as the one within this one's", () => {
		const home = laidAt("home", "worker");
		const path = join(home, "src", "app");
		mkdirSync(path, { recursive: true });
		const dir = questListing([
			{
				path: "/Users/skiff/src/app",
				providerId: "git-worktree",
				host: "skiff",
			},
		]);

		expect(listArrived(dir, { path, branch: "topic" }, home)).toBe("listed");

		expect(listed(dir).at(-1)).toEqual({
			path,
			providerId: "git-worktree",
			branch: "topic",
			host: hostname(),
		});
	});

	it("lists the folder the quest names where the checkout laid stands in its src", () => {
		const named = laidAt("trees", "w-app");
		const path = join(named, "src");
		mkdirSync(path);
		const dir = questListing([
			{ path: named, providerId: "world-dev-tree", host: "osprey" },
		]);

		expect(listArrived(dir, { path, branch: "topic" })).toBe("listed");

		expect(listed(dir).at(-1)).toMatchObject({ path: named, host: hostname() });
	});

	it("knows a tree named through a link by where it really stands", () => {
		const stands = laidAt("trees", "w-app");
		const named = join(laidAt("home"), "world");
		symlinkSync(join(stands, ".."), named);
		const dir = questListing([
			{ path: stands, providerId: "p", host: "kestrel" },
		]);

		const laid = { path: join(named, "w-app"), branch: "topic" };
		expect(listArrived(dir, laid)).toBe("listed");

		expect(listed(dir).at(-1)).toMatchObject({ path: stands });
	});

	it("takes the last the quest lists where it names the tree on several machines", () => {
		const path = laidAt("trees", "w-app");
		const dir = questListing([
			{ path, providerId: "first", origin: "adopted", host: "kestrel" },
			{ path, providerId: "second", origin: "scaffolded", host: "osprey" },
		]);

		expect(listArrived(dir, { path, branch: "topic" })).toBe("listed");

		expect(listed(dir).at(-1)).toMatchObject({
			providerId: "second",
			origin: "scaffolded",
			host: hostname(),
		});
	});

	it("keeps the repository the record names only where it is on this machine", () => {
		const path = laidAt("trees", "w-app");
		const other = laidAt("trees", "w-other");
		const repoRoot = laidAt("world.git");
		const dir = questListing([
			{ path, providerId: "p", repoRoot, host: "kestrel" },
			{
				path: other,
				providerId: "p",
				repoRoot: "/nowhere/x.git",
				host: "tern",
			},
		]);

		listArrived(dir, { path, branch: "topic" });
		listArrived(dir, { path: other, branch: "topic" });

		const [, , here, elsewhere] = listed(dir);
		expect(here?.repoRoot).toBe(repoRoot);
		expect(elsewhere?.repoRoot, "a repository not here").toBeUndefined();
	});

	it("writes nothing for a tree the quest lists on no machine", () => {
		const dir = questListing([
			{ path: "/elsewhere/other", providerId: "p", host: "kestrel" },
		]);
		const before = readFileSync(join(dir, "README.md"), "utf8");

		const path = laidAt("trees", "w-app");
		expect(listArrived(dir, { path, branch: "topic" })).toBe("none");

		expect(readFileSync(join(dir, "README.md"), "utf8")).toBe(before);
	});

	it("writes nothing for a tree the quest lists on this machine already", () => {
		const path = laidAt("trees", "w-app");
		const dir = questListing([
			{ path, providerId: "p", host: "kestrel" },
			{ path, providerId: "p", branch: "kept", host: hostname() },
		]);
		const before = readFileSync(join(dir, "README.md"), "utf8");

		expect(listArrived(dir, { path, branch: "topic" })).toBe("none");

		expect(readFileSync(join(dir, "README.md"), "utf8")).toBe(before);
	});

	it("lists a tree once, however often it arrives", () => {
		const path = laidAt("trees", "w-app");
		const dir = questListing([{ path, providerId: "p", host: "kestrel" }]);

		expect(listArrived(dir, { path, branch: "topic" })).toBe("listed");
		expect(listArrived(dir, { path, branch: "topic" })).toBe("none");

		expect(listed(dir)).toHaveLength(2);
	});

	it("makes no README where the quest has none on this machine", () => {
		const dir = join(folder(made, "quests"), QUEST);
		const path = laidAt("trees", "w-app");

		expect(listArrived(dir, { path, branch: "topic" })).toBe("none");

		expect(existsSync(dir), "the quest's folder").toBe(false);
	});

	it("says why where its quest's README is there and reads as no quest's", () => {
		const path = laidAt("trees", "w-app");
		const dir = questListing([{ path, providerId: "p", host: "kestrel" }]);
		writeFileSync(join(dir, "README.md"), "# No front matter\n");

		expect(listArrived(dir, { path, branch: "topic" })).toEqual({
			unlisted: expect.any(String),
		});
	});

	it("says why where the record can't be written", () => {
		const path = laidAt("trees", "w-app");
		const dir = questListing([{ path, providerId: "p", host: "kestrel" }]);
		chmodSync(join(dir, "README.md"), 0o444);
		chmodSync(dir, 0o555);

		try {
			expect(listArrived(dir, { path, branch: "topic" })).toEqual({
				unlisted: expect.any(String),
			});
		} finally {
			chmodSync(dir, 0o755);
		}
		expect(listed(dir)).toHaveLength(1);
	});
});
