/**
 * What a give-back of a tree a carry brought is held to beyond a
 * status and its head's commits: the refs that go with the tree, what
 * a status passes by, a taker that removes nothing whole, and one
 * that puts a worktree's work aside in its checkout before the tree
 * goes. What a
 * hypha's sealing does with such a tree is told in
 * `tests/extensions/quest-workflow/seal-carried-trees.test.ts`.
 */

import {
	existsSync,
	mkdirSync,
	readdirSync,
	realpathSync,
	statSync,
	utimesSync,
	writeFileSync,
} from "node:fs";
import { basename, join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { type Exec, spawnExec } from "../../../../../lib/core/exec/index.ts";
import { standsAs } from "../../../../../lib/internal/carry/stands-as.ts";
import {
	type GiveBackGit,
	givenBack,
	wouldFare,
} from "../../../../../lib/internal/quest/workspace/carried-here.ts";
import type { KeptAside } from "../../../../../lib/internal/quest/workspace/carried-kept.ts";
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

	it("is judged and left as it stands by an ask of how it would fare", async () => {
		const path = await carriedWorktree();

		expect(await wouldFare(path, RAN, records)).toEqual({});
		writeFileSync(join(path, "notes.txt"), "half a thought\n");
		expect(await wouldFare(path, RAN, records)).toEqual({
			stands: "it holds uncommitted work",
		});

		expect(standing(path)).toBe("stands");
		expect(readdirSync(records)).toHaveLength(1);
	});

	it("is read by a status that writes no index, whose time a keep reads for whether the tree lay still", async () => {
		const path = await carriedWorktree();
		const name = await trackedIn(path);
		const index = join(await ownGitFolder(path), "index");
		const long = new Date(Date.now() - 3 * 24 * 60 * 60 * 1000);
		// Its file's time moved and its bytes the same: a status that may
		// write refreshes the index for it.
		utimesSync(join(path, name), long, long);
		utimesSync(index, long, long);

		expect(await wouldFare(path, RAN, records, true)).toEqual({});

		expect(statSync(index).mtimeMs).toBe(long.getTime());
	});
});

/**
 * What a keep was told and the checkouts it noted first, and a
 * keep-first that tells both, nothing changed since a moment on.
 */
function keeping(stillSince = Date.now() + 60_000) {
	const told: KeptAside[] = [];
	const noted: string[] = [];
	return {
		told,
		noted,
		more: {
			linkedOnly: true,
			keepFirst: {
				why: "a case's sessions have ended",
				stillSince,
				now: Date.now(),
				begins: (checkout: string) => void noted.push(checkout),
				kept: (aside: KeptAside) => void told.push(aside),
			},
		},
	};
}

/** The refs the origin holds that keep a tree's work. */
const asides = async (): Promise<string[]> =>
	(await git(origin, "for-each-ref", "--format=%(refname)", "refs/pi-aside"))
		.split("\n")
		.filter((line) => line !== "");

/** Whether a git's words are the ones a case means. */
type Meant = (args: readonly string[]) => boolean;

/** The gits whose words include all of `words`. */
const saying =
	(...words: string[]): Meant =>
	(args) =>
		words.every((word) => args.includes(word));

/** `RAN`, with each git `meant` failing unrun. */
const failing = (meant: Meant): GiveBackGit => {
	const exec: Exec = async (command, args) =>
		meant(args)
			? { code: 1, stdout: "", stderr: "a case has this git fail" }
			: RAN.exec(command, args);
	return { exec, fenced: false };
};

/** `RAN`, with `late` run once, as the first git `meant` is asked for. */
const lateAt = (meant: Meant, late: () => Promise<void>): GiveBackGit => {
	let done = false;
	const exec: Exec = async (command, args) => {
		if (!done && meant(args)) {
			done = true;
			await late();
		}
		return RAN.exec(command, args);
	};
	return { exec, fenced: false };
};

/** `inner`, and the gits it was asked for that were told to force. */
function heard(inner: GiveBackGit = RAN): {
	ran: GiveBackGit;
	forced: () => string[][];
} {
	const words: string[][] = [];
	return {
		ran: {
			exec: (command, args) => {
				words.push(args);
				return inner.exec(command, args);
			},
			fenced: false,
		},
		forced: () => words.filter((args) => args.includes("--force")),
	};
}

/** What a status of the tree at `path` says, asked so that it writes no index. */
const statusOf = (path: string): Promise<string> =>
	git(path, "--no-optional-locks", "status", "--porcelain");

/** A time well before any moment a case's tree must have lain still from. */
const longAgo = (): Date => new Date(Date.now() - 3 * 24 * 60 * 60 * 1000);

describe("a worktree a carry brought that holds work, asked back by a taker that keeps it first", () => {
	it("goes once a commit no remote holds is kept by a ref in its checkout, read back there", async () => {
		const path = await carriedWorktree();
		await commitLeftBehind(path);
		const unpushed = (await git(path, "rev-parse", "HEAD")).trim();
		const { told, noted, more } = keeping();
		const { ran, forced } = heard();

		expect(await givenBack(path, ran, records, more)).toBeUndefined();

		expect(standing(path)).toBe("gone");
		expect(readdirSync(records)).toEqual([]);
		expect(told).toHaveLength(1);
		expect(noted, "the checkouts noted before the keep").toEqual([origin]);
		expect(
			forced(),
			"the gits told to force, the keep holding no file of it",
		).toEqual([]);
		const [kept] = told;
		expect(kept?.checkout).toBe(origin);
		expect(await asides()).toEqual([kept?.ref]);
		expect((await git(origin, "rev-parse", kept?.ref ?? "")).trim()).toBe(
			kept?.commit,
		);
		expect(
			(await git(origin, "rev-list", kept?.ref ?? "")).split("\n"),
			"the commits the ref holds",
		).toContain(unpushed);
	});

	it("goes once a change nobody committed and a file never added are kept so, each as it stood", async () => {
		const path = await carriedWorktree();
		const name = await trackedIn(path);
		writeFileSync(join(path, name), "written and never committed\n");
		writeFileSync(join(path, "notes.txt"), "half a thought\n");
		const { told, more } = keeping();
		const { ran, forced } = heard();

		expect(await givenBack(path, ran, records, more)).toBeUndefined();

		expect(standing(path)).toBe("gone");
		expect(forced(), "the gits told to force").toHaveLength(1);
		const [kept] = told;
		expect(kept?.files).toBe(2);
		expect(await git(origin, "show", `${kept?.ref}:${name}`)).toBe(
			"written and never committed",
		);
		expect(await git(origin, "show", `${kept?.ref}:notes.txt`)).toBe(
			"half a thought",
		);
	});

	it("says what it holds to an ask of how it would fare, and changes nothing", async () => {
		const path = await carriedWorktree();
		await commitLeftBehind(path);
		writeFileSync(join(path, "more.txt"), "and another\n");

		expect(await wouldFare(path, RAN, records, true)).toEqual({
			holds: "it holds uncommitted work, and 1 commit on it is on no remote",
		});

		expect(standing(join(path, "more.txt"))).toBe("stands");
		expect(await asides()).toEqual([]);
	});

	it("stands as it was, no ref left, where a file of it changed since the moment it must have lain still from", async () => {
		const path = await carriedWorktree();
		const long = longAgo();
		// Its index lay still, so the file alone is what changed.
		utimesSync(join(await ownGitFolder(path), "index"), long, long);
		writeFileSync(join(path, "notes.txt"), "half a thought\n");
		const before = await statusOf(path);
		const { told, more } = keeping(Date.now() - 60_000);

		expect(await givenBack(path, RAN, records, more)).toContain(
			"its work couldn't be put aside first, so it stands: a file of it changed within the day",
		);

		expect(told).toEqual([]);
		expect(await asides()).toEqual([]);
		expect(await statusOf(path)).toBe(before);
		expect(readdirSync(records)).toHaveLength(1);
	});

	it("stands as it was where git's index of it changed since that moment", async () => {
		const path = await carriedWorktree();
		const long = longAgo();
		writeFileSync(join(path, "notes.txt"), "half a thought\n");
		utimesSync(join(path, "notes.txt"), long, long);
		const { told, more } = keeping(Date.now() - 60_000);

		expect(await givenBack(path, RAN, records, more)).toContain(
			"its work couldn't be put aside first, so it stands: git's index of it changed within the day",
		);

		expect(told).toEqual([]);
		expect(await asides()).toEqual([]);
		expect(standing(join(path, "notes.txt"))).toBe("stands");
	});

	it("stands where a ref git keeps for it alone holds a commit its HEAD doesn't reach, which no keep would hold", async () => {
		const path = await carriedWorktree();
		await commitLeftBehind(path);
		await git(path, "update-ref", "refs/worktree/kept", "HEAD");
		await git(path, "reset", "-q", "--hard", "HEAD~1");
		const { told, more } = keeping();

		expect(await givenBack(path, RAN, records, more)).toContain(
			"a ref git keeps for this tree alone holds one its HEAD doesn't reach",
		);

		expect(told).toEqual([]);
		expect(await asides()).toEqual([]);
		expect(standing(path)).toBe("stands");
	});

	it("stands, nothing kept, where a file git is told to assume unchanged was written to", async () => {
		const path = await carriedWorktree();
		const name = await trackedIn(path);
		await git(path, "update-index", "--assume-unchanged", name);
		writeFileSync(join(path, name), "written since\n");
		writeFileSync(join(path, "notes.txt"), "half a thought\n");
		const { told, more } = keeping();

		expect(await givenBack(path, RAN, records, more)).toContain(
			"git is told to assume a file of it unchanged",
		);

		expect(told).toEqual([]);
		expect(await asides()).toEqual([]);
		expect(standing(join(path, "notes.txt"))).toBe("stands");
	});

	it("stands, nothing put aside, where its checkout can't be noted as one that holds kept work", async () => {
		const path = await carriedWorktree();
		writeFileSync(join(path, "notes.txt"), "half a thought\n");
		const { told, more } = keeping();
		const unnoted = {
			...more,
			keepFirst: {
				...more.keepFirst,
				begins: () => {
					throw new Error("a case can't write the note");
				},
			},
		};

		expect(await givenBack(path, RAN, records, unnoted)).toBe(
			"its checkout couldn't be noted as one that holds kept work, so nothing of it was put aside and it stands: a case can't write the note",
		);

		expect(told).toEqual([]);
		expect(await asides()).toEqual([]);
		expect(await statusOf(path)).toBe("?? notes.txt");
	});

	/** A tree holding a file never added, its index dated long ago: the tree, the index and that date. */
	async function holdingNotes(): Promise<{
		path: string;
		index: string;
		long: Date;
	}> {
		const path = await carriedWorktree();
		writeFileSync(join(path, "notes.txt"), "half a thought\n");
		const own = await ownGitFolder(path);
		const long = longAgo();
		utimesSync(join(own, "index"), long, long);
		return { path, index: join(own, "index"), long };
	}

	/** That the tree at `path` stands as it did before a keep of it: nothing staged, its index as it was. */
	async function expectAsItWas(
		path: string,
		index: string,
		long: Date,
		status = "?? notes.txt",
	): Promise<void> {
		expect(await statusOf(path), "what a status of it says").toBe(status);
		expect(
			standing(`${index}.before-aside`),
			"the copy of its index a keep leaves beside it",
		).toBe("gone");
		expect(statSync(index).mtimeMs, "the time of its index").toBe(
			long.getTime(),
		);
		expect(readdirSync(records), "its records").toHaveLength(1);
	}

	it.each<[string, Meant]>([
		["no commit above the one the tree stood at", saying("merge-base")],
		[
			"not the commit that holds its work, by the ref's own name",
			(args) =>
				args.some(
					(word) =>
						word.startsWith("refs/pi-aside/") && word.endsWith("^{commit}"),
				),
		],
	])(
		"stands as it was, the ref deleted, where its checkout reads the keep back as %s",
		async (_what, meant) => {
			const { path, index, long } = await holdingNotes();
			const { told, more } = keeping();

			expect(await givenBack(path, failing(meant), records, more)).toContain(
				"didn't read back there as the commit that holds it, so it stands: that ref is deleted, and its index is put back as it was",
			);

			expect(told).toEqual([]);
			expect(await asides()).toEqual([]);
			await expectAsItWas(path, index, long);
		},
	);

	it("stands as it was, its work kept and said, where git then won't remove it, and goes at a later ask", async () => {
		const { path, index, long } = await holdingNotes();
		const { told, more } = keeping();

		const why = await givenBack(
			path,
			failing(saying("worktree", "remove")),
			records,
			more,
		);

		expect(why).toContain("git wouldn't remove the worktree");
		expect(why).toContain(
			"; its work as it then was is kept, for 30 days, by the ref said before this, and its index is put back as it was",
		);
		expect(told).toHaveLength(1);
		expect(await asides()).toEqual([told[0]?.ref]);
		await expectAsItWas(path, index, long);

		expect(await givenBack(path, RAN, records, more)).toBeUndefined();

		expect(standing(path)).toBe("gone");
		expect(await asides(), "a ref for each keep of it").toHaveLength(2);
	});

	it.each<[string, (path: string) => Promise<void>, string, string]>([
		[
			"a file is written to it",
			async (path) => {
				writeFileSync(join(path, "late.txt"), "written as it was kept\n");
			},
			"a file of it was written as its work was put aside",
			"?? late.txt\n?? notes.txt",
		],
		[
			"a file the keep staged is written to again",
			async (path) => {
				writeFileSync(join(path, "notes.txt"), "and the rest of it\n");
			},
			"a file of it was written as its work was put aside",
			"?? notes.txt",
		],
		[
			"its index is written to",
			async (path) => {
				await git(path, "rm", "-q", "--cached", await trackedIn(path));
			},
			"its index changed as its work was put aside, or git couldn't compare it",
			"?? notes.txt",
		],
		[
			"its HEAD moves",
			async (path) => {
				// A commit of the tree its HEAD holds, so its index is as it was.
				const late = await git(
					path,
					...AS,
					"commit-tree",
					"HEAD^{tree}",
					"-p",
					"HEAD",
					"-m",
					"late",
				);
				await git(path, "update-ref", "HEAD", late.trim());
			},
			"its HEAD moved as its work was put aside, or git couldn't say where it stands",
			"?? notes.txt",
		],
	])(
		"stands, nothing forced, where %s between the keep and the removal",
		async (_what, late, moved, status) => {
			const { path, index, long } = await holdingNotes();
			const { told, more } = keeping();
			// As the checkout reads the keep back: past the keep's own
			// last look at the tree.
			const { ran, forced } = heard(
				lateAt(saying("merge-base"), () => late(path)),
			);

			const why = await givenBack(path, ran, records, more);

			expect(why).toContain(
				`${moved}; its work as it then was is kept, for 30 days, by the ref said before this, and its index is put back as it was`,
			);
			expect(forced()).toEqual([]);
			expect(told).toHaveLength(1);
			expect(
				await git(origin, "show", `${told[0]?.ref}:notes.txt`),
				"what the keep holds of it",
			).toBe("half a thought");
			await expectAsItWas(path, index, long, status);
		},
	);

	it("removes a tree that holds nothing unforced, and keeps nothing", async () => {
		const path = await carriedWorktree();
		const { told, noted, more } = keeping();
		const { ran, forced } = heard();

		expect(await givenBack(path, ran, records, more)).toBeUndefined();

		expect(told).toEqual([]);
		expect(noted).toEqual([]);
		expect(await asides()).toEqual([]);
		expect(forced(), "the gits told to force").toEqual([]);
	});
});

describe("a repository of its own a carry brought, asked back", () => {
	it("stands for the work it holds whatever keep is on offer, since no ref in it would outlast it", async () => {
		const path = await carriedClone();
		writeFileSync(join(path, "notes.txt"), "half a thought\n");
		const { told, more } = keeping();

		expect(
			await givenBack(path, RAN, records, { keepFirst: more.keepFirst }),
		).toBe("it holds uncommitted work");

		expect(told).toEqual([]);
		expect(standing(join(path, "notes.txt"))).toBe("stands");
	});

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
