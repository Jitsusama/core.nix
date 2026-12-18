/**
 * The quest's own record of the trees an arrival brought to this
 * machine: written as adopted from the record the quest keeps of each
 * for the machine it left, only where it keeps one, and never twice.
 */

import {
	chmodSync,
	existsSync,
	mkdirSync,
	readFileSync,
	symlinkSync,
	writeFileSync,
} from "node:fs";
import { hostname, userInfo } from "node:os";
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

/** The README of the quest at `dir`, as it reads now. */
function readmeOf(dir: string): string {
	return readFileSync(join(dir, "README.md"), "utf8");
}

/** The trees `dir`'s README lists now. */
function listed(dir: string): readonly QuestTree[] {
	return parseQuestFrontMatter(readmeOf(dir))?.frontMatter.trees ?? [];
}

/** A folder made as a tree an arrival laid stands. */
function laidAt(...parts: string[]): string {
	const path = join(folder(made, "machine"), ...parts);
	mkdirSync(path, { recursive: true });
	return path;
}

/** `path` as an arrival says it came, on the branch every case carries. */
const came = (path: string) => ({ path, branch: "topic" });

describe("the quest's record of a tree an arrival brought here", () => {
	it("lists it for this machine as adopted, from the record of the machine it left, on the branch it arrived on", () => {
		const path = laidAt("trees", "w-app");
		const left: QuestTree = {
			path,
			providerId: "room-tree",
			branch: "old-name",
			origin: "scaffolded",
			zones: ["//zones/app"],
			host: "kestrel",
		};
		const dir = questListing([left]);

		expect(listArrived(dir, [came(path)])).toEqual({ listed: [path] });

		expect(listed(dir)).toEqual([
			left,
			{
				path,
				providerId: "room-tree",
				branch: "topic",
				origin: "adopted",
				zones: ["//zones/app"],
				host: hostname(),
			},
		]);
	});

	it("adds no alias for the branch it arrived on, which is a done file's word", () => {
		const path = laidAt("trees", "w-app");
		const dir = questListing([{ path, providerId: "p", host: "kestrel" }]);

		listArrived(dir, [came(path)]);

		expect(parseQuestFrontMatter(readmeOf(dir))?.frontMatter.aliases).toEqual(
			[],
		);
	});

	it("lists every tree that came in one write, each from its own record", () => {
		const app = laidAt("trees", "w-app");
		const lib = laidAt("trees", "w-lib");
		const none = laidAt("trees", "w-none");
		const dir = questListing([
			{ path: app, providerId: "a", host: "kestrel" },
			{ path: lib, providerId: "b", host: "osprey" },
		]);

		expect(listArrived(dir, [came(app), came(none), came(lib)])).toEqual({
			listed: [app, lib],
		});

		expect(listed(dir).slice(2)).toMatchObject([
			{ path: app, providerId: "a", host: hostname() },
			{ path: lib, providerId: "b", host: hostname() },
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

		expect(listArrived(dir, [came(path)], home)).toEqual({ listed: [path] });

		expect(listed(dir).at(-1)).toEqual({
			path,
			providerId: "git-worktree",
			branch: "topic",
			origin: "adopted",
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

		expect(listArrived(dir, [came(path)])).toEqual({ listed: [named] });

		expect(listed(dir).at(-1)).toMatchObject({ path: named, host: hostname() });
	});

	it("takes no other folder within a listed one for it", () => {
		const named = laidAt("trees", "w-app");
		const within = join(named, "lib");
		mkdirSync(within);
		const dir = questListing([{ path: named, providerId: "p", host: "tern" }]);

		expect(listArrived(dir, [came(within)])).toEqual({ listed: [] });
	});

	it("knows a tree named through a link by where it really stands", () => {
		const stands = laidAt("trees", "w-app");
		const named = join(laidAt("home"), "world");
		symlinkSync(join(stands, ".."), named);
		const dir = questListing([
			{ path: stands, providerId: "p", host: "kestrel" },
		]);

		expect(listArrived(dir, [came(join(named, "w-app"))])).toEqual({
			listed: [stands],
		});
	});

	it("knows a tree the quest lists by its name under another machine's home, by the name it has under this one's", () => {
		// A room's home leads into its shared trees through a link, and a
		// record may spell the tree by the name under home.
		const home = laidAt("home", "worker");
		const stands = laidAt("shared", "w-app");
		mkdirSync(join(home, "shared"));
		symlinkSync(stands, join(home, "shared", "w-app"));
		const dir = questListing([
			{ path: "/home/skiff/shared/w-app", providerId: "p", host: "skiff" },
		]);
		const named = join(home, "shared", "w-app");

		expect(listArrived(dir, [came(named)], home)).toEqual({ listed: [named] });
	});

	it("takes the last the quest lists where it names the tree on several machines", () => {
		const path = laidAt("trees", "w-app");
		const dir = questListing([
			{ path, providerId: "first", zones: ["//a"], host: "kestrel" },
			{ path, providerId: "second", zones: ["//b"], host: "osprey" },
		]);

		listArrived(dir, [came(path)]);

		expect(listed(dir).at(-1)).toMatchObject({
			providerId: "second",
			zones: ["//b"],
			host: hostname(),
		});
	});

	it("names the repository the record names only where it stands on this machine, within this one's home where it lay within another's", () => {
		const home = laidAt("home", "worker");
		const app = laidAt("trees", "w-app");
		const other = laidAt("trees", "w-other");
		const within = laidAt("trees", "w-within");
		const repoRoot = laidAt("store.git");
		mkdirSync(join(home, "src", "repo.git"), { recursive: true });
		const dir = questListing([
			{ path: app, providerId: "p", repoRoot, host: "kestrel" },
			{
				path: other,
				providerId: "p",
				repoRoot: "/nowhere/x.git",
				host: "tern",
			},
			{
				path: within,
				providerId: "p",
				repoRoot: "/Users/skiff/src/repo.git",
				host: "skiff",
			},
		]);

		// Only the last is read by the made-up home, and the others by
		// the account's own, which no test is given. A case's folders lie
		// within the account's home where the temp folder does, as on a
		// room, and a repository standing there would be looked for
		// within a made-up one, where it isn't.
		listArrived(dir, [came(app), came(other)], userInfo().homedir);
		listArrived(dir, [came(within)], home);

		const [here, elsewhere, inHome] = listed(dir).slice(3);
		expect(here?.repoRoot).toBe(repoRoot);
		expect(elsewhere?.repoRoot, "a repository not here").toBeUndefined();
		expect(inHome?.repoRoot).toBe(join(home, "src", "repo.git"));
	});

	it("writes nothing for a tree the quest lists on no machine", () => {
		const dir = questListing([
			{ path: "/elsewhere/other", providerId: "p", host: "kestrel" },
		]);
		const before = readmeOf(dir);

		const path = laidAt("trees", "w-app");
		expect(listArrived(dir, [came(path)])).toEqual({ listed: [] });

		expect(readmeOf(dir)).toBe(before);
	});

	it("writes nothing from a record that names no machine, whose folder isn't here", () => {
		const dir = questListing([
			{ path: "/Users/skiff/src/app", providerId: "p" },
		]);
		const before = readmeOf(dir);
		const home = laidAt("home", "worker");
		const path = join(home, "src", "app");
		mkdirSync(path, { recursive: true });

		expect(listArrived(dir, [came(path)], home)).toEqual({ listed: [] });

		expect(readmeOf(dir)).toBe(before);
	});

	it("writes nothing for a tree the quest lists on this machine already, under the folder it names", () => {
		const named = laidAt("trees", "w-app");
		mkdirSync(join(named, "src"));
		const dir = questListing([
			{ path: named, providerId: "p", host: "kestrel" },
			{ path: named, providerId: "p", branch: "kept", host: hostname() },
		]);
		const before = readmeOf(dir);

		expect(listArrived(dir, [came(join(named, "src"))])).toEqual({
			listed: [],
		});

		expect(readmeOf(dir)).toBe(before);
	});

	it("lists a tree once, however often it arrives or is named", () => {
		const path = laidAt("trees", "w-app");
		const dir = questListing([{ path, providerId: "p", host: "kestrel" }]);

		expect(listArrived(dir, [came(path), came(path)])).toEqual({
			listed: [path],
		});
		expect(listArrived(dir, [came(path)])).toEqual({ listed: [] });

		expect(listed(dir)).toHaveLength(2);
	});

	it("makes no README where the quest has none on this machine", () => {
		const dir = join(folder(made, "quests"), QUEST);
		const path = laidAt("trees", "w-app");

		expect(listArrived(dir, [came(path)])).toEqual({ listed: [] });

		expect(existsSync(dir), "the quest's folder").toBe(false);
	});

	it("says why, of every tree that came, where its quest's README is there and reads as no quest's", () => {
		const path = laidAt("trees", "w-app");
		const dir = questListing([{ path, providerId: "p", host: "kestrel" }]);
		writeFileSync(join(dir, "README.md"), "# No front matter\n");

		expect(listArrived(dir, [came(path), came("/other")])).toEqual({
			listed: [],
			unlisted: { why: expect.any(String), of: [path, "/other"] },
		});
	});

	// Root writes through a folder's mode, so the write would go through.
	it.skipIf(process.getuid?.() === 0)(
		"says why, of every tree that came, where the quest's folder can't be written and so its record isn't read",
		() => {
			const path = laidAt("trees", "w-app");
			const dir = questListing([{ path, providerId: "p", host: "kestrel" }]);
			chmodSync(join(dir, "README.md"), 0o444);
			chmodSync(dir, 0o555);

			try {
				expect(listArrived(dir, [came(path), came("/other")])).toEqual({
					listed: [],
					unlisted: { why: expect.any(String), of: [path, "/other"] },
				});
			} finally {
				chmodSync(dir, 0o755);
			}
			expect(listed(dir)).toHaveLength(1);
		},
	);
});
