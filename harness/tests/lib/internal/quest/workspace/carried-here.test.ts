/**
 * What a give-back of a tree a carry brought is held to beyond a
 * status and its head's commits: the refs that go with the tree, what
 * a status passes by, and a taker that removes nothing whole. What a
 * hypha's sealing does with such a tree is told in
 * `tests/extensions/quest-workflow/seal-carried-trees.test.ts`.
 */

import {
	existsSync,
	mkdirSync,
	readdirSync,
	realpathSync,
	writeFileSync,
} from "node:fs";
import { basename, join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { spawnExec } from "../../../../../lib/core/exec/index.ts";
import { standsAs } from "../../../../../lib/internal/carry/stands-as.ts";
import {
	type GiveBackGit,
	givenBack,
	wouldStand,
} from "../../../../../lib/internal/quest/workspace/carried-here.ts";
import { CARRIED } from "../../../../../lib/internal/work-records.ts";
import { scratchFolder } from "../../../../support/firings-scratch.ts";
import {
	disposeRepo,
	freshRepo,
	git,
} from "../../../../support/git-fixture.ts";

/** A commit's author, where a tree has none of its own. */
const AS = [
	"-c",
	"user.name=Test",
	"-c",
	"user.email=test@example.com",
	"-c",
	"commit.gpgsign=false",
];

/** Git run as the person, with no fence laid. */
const RAN: GiveBackGit = {
	exec: spawnExec({ timeoutMs: 60_000 }),
	fenced: false,
};

const scratch = scratchFolder("carried-here-");
let root = "";
let origin = "";
let records = "";

beforeEach(async () => {
	// As the disk has it, which is how git names a worktree's folder.
	root = realpathSync(scratch());
	records = join(root, "cut");
	mkdirSync(records);
	origin = await freshRepo("origin");
});

afterEach(() => {
	disposeRepo(origin);
});

/** File the tree at `path` as an arrival does, in the folder that stands there. */
function filed(path: string): void {
	const key = `carried-${basename(path)}`;
	writeFileSync(
		join(records, `${key}.json`),
		JSON.stringify({
			identity: { key, shareable: false },
			path,
			providerId: CARRIED,
			sessions: ["sess-1"],
			arrived: { stood: standsAs(path), carries: ["a-carry"] },
		}),
	);
}

/** A worktree of the origin on a branch its remote holds, filed as carried. */
async function carriedWorktree(): Promise<string> {
	const path = join(root, "worktree");
	await git(origin, "worktree", "add", "-q", "-b", "carried", path);
	await git(origin, "update-ref", "refs/remotes/origin/carried", "carried");
	filed(path);
	return path;
}

/** A clone of the origin, filed as carried. */
async function carriedClone(): Promise<string> {
	const path = join(root, "clone");
	await git(root, "clone", "-q", origin, path);
	filed(path);
	return path;
}

/** Commits a new file in the tree at `path`, then takes its branch back off it. */
async function commitLeftBehind(path: string): Promise<void> {
	writeFileSync(join(path, "notes.txt"), "a whole thought\n");
	await git(path, "add", "notes.txt");
	await git(path, ...AS, "commit", "-qm", "a thought");
}

/** The first file the tree at `path` tracks. */
async function trackedIn(path: string): Promise<string> {
	const [name = ""] = (await git(path, "ls-files")).split("\n");
	return name;
}

/** Whether something stands at `path` or it is gone. */
const standing = (path: string): string =>
	existsSync(path) ? "stands" : "gone";

/** Its git folder, the one it shares with no other tree. */
const ownGitFolder = async (path: string): Promise<string> =>
	(await git(path, "rev-parse", "--absolute-git-dir")).trim();

describe("a worktree a carry brought, asked back", () => {
	it("goes where it holds nothing its remote lacks, its record forgotten", async () => {
		const path = await carriedWorktree();

		expect(await givenBack(path, RAN, records)).toBeUndefined();

		expect(standing(path)).toBe("gone");
		expect(readdirSync(records)).toEqual([]);
	});

	it("stands where a ref git keeps for it alone holds a commit no remote does", async () => {
		const path = await carriedWorktree();
		await commitLeftBehind(path);
		await git(path, "update-ref", "refs/worktree/kept", "HEAD");
		await git(path, "reset", "-q", "--hard", "HEAD~1");

		expect(await givenBack(path, RAN, records)).toBe(
			"1 commit on it is on no remote",
		);

		expect(await git(path, "rev-parse", "refs/worktree/kept")).not.toBe("");
	});

	it("stands where a file git is told to assume unchanged was written to", async () => {
		const path = await carriedWorktree();
		const name = await trackedIn(path);
		await git(path, "update-index", "--assume-unchanged", name);
		writeFileSync(join(path, name), "written since\n");

		expect(await givenBack(path, RAN, records)).toContain(
			"git is told to assume a file of it unchanged",
		);

		expect(standing(join(path, name))).toBe("stands");
	});

	it("stands where a file stands that git is told to pass over", async () => {
		const path = await carriedWorktree();
		const name = await trackedIn(path);
		await git(path, "update-index", "--skip-worktree", name);
		writeFileSync(join(path, name), "written since\n");

		expect(await givenBack(path, RAN, records)).toContain(
			"git is told to pass over",
		);

		expect(standing(join(path, name))).toBe("stands");
	});

	it.each(["rebase-merge", "MERGE_HEAD", "kept-aside"])(
		"stands where its own git folder holds %s",
		async (name) => {
			const path = await carriedWorktree();
			mkdirSync(join(await ownGitFolder(path), name));

			expect(await givenBack(path, RAN, records)).toContain(
				`its git folder holds ${name}`,
			);

			expect(standing(path)).toBe("stands");
		},
	);

	it("is judged and left as it stands by an ask of whether it would stand", async () => {
		const path = await carriedWorktree();

		expect(await wouldStand(path, RAN, records)).toBeUndefined();
		writeFileSync(join(path, "notes.txt"), "half a thought\n");
		expect(await wouldStand(path, RAN, records)).toBe(
			"it holds uncommitted work",
		);

		expect(standing(path)).toBe("stands");
		expect(readdirSync(records)).toHaveLength(1);
	});
});

describe("a repository of its own a carry brought, asked back", () => {
	it.each([
		[
			"a release or a history guard kept",
			"refs/pi-aside/20261218T120000Z-kept",
		],
		["a tag names", "refs/tags/kept"],
	])(
		"stands where a ref %s holds a commit no remote does",
		async (_what, ref) => {
			const path = await carriedClone();
			await commitLeftBehind(path);
			await git(path, "update-ref", ref, "HEAD");
			await git(path, "reset", "-q", "--hard", "HEAD~1");

			expect(await givenBack(path, RAN, records)).toBe(
				"1 commit on it is on no remote",
			);

			expect(standing(join(path, ".git"))).toBe("stands");
		},
	);

	it("stands, said, for a taker that removes nothing whole", async () => {
		const path = await carriedClone();

		expect(await givenBack(path, RAN, records, { linkedOnly: true })).toBe(
			"it is a repository of its own, not a worktree, which only its hypha's sealing removes whole",
		);

		expect(standing(join(path, ".git"))).toBe("stands");
		expect(readdirSync(records)).toHaveLength(1);
	});
});
