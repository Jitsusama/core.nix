/**
 * The listing of every folder under the trees as a machine stands:
 * what asks for it, what it reads of the broker's records and the last
 * sweep's file, and that it drops no record on the way.
 */

import { mkdirSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { sweepLockPath } from "../../../extensions/work-integration/sweep.ts";
import {
	foldersAsked,
	listFolders,
} from "../../../extensions/work-integration/sweep-folders.ts";
import {
	readKept,
	readRemembered,
	writeKept,
} from "../../../extensions/work-integration/sweep-kept.ts";
import { createTreeMemory } from "../../../lib/core/work/memory.ts";
import { treeIdentity } from "../../../lib/core/work/tree.ts";
import {
	cutTreeDir,
	treeRecordDir,
} from "../../../lib/internal/work-records.ts";
import { namesUnder, scratchFolder } from "../../support/firings-scratch.ts";

const scratch = scratchFolder("sweep-folders-");
beforeEach(() => {
	const root = realpathSync(scratch());
	vi.stubEnv("XDG_STATE_HOME", join(root, "state"));
	vi.stubEnv("XDG_DATA_HOME", join(root, "data"));
});
afterEach(() => {
	vi.unstubAllEnvs();
});

/** A tree's folder where the broker cuts them, and the record it would write of it. */
function cut(branch: string) {
	const identity = treeIdentity({
		intent: "worktree",
		repo: { key: "github:kestrel/skiff" },
		purpose: "a listing's tree",
		branch,
	});
	const path = join(cutTreeDir(), identity.key);
	mkdirSync(path, { recursive: true });
	writeFileSync(join(path, "a-file"), "work\n");
	return { identity, path, providerId: "git-worktree" };
}

/** The line for the folder at `path`, its fields after the path. */
function fieldsOf(lines: readonly string[], path: string): string[] {
	const line = lines.find((one) => one.startsWith(`${path}\t`));
	return line?.split("\t").slice(1) ?? ["no line for it"];
}

const noClaims = async () => new Map<string, string[]>();

it("asks for the listing only where --folders is given, for a minute unless told", () => {
	expect(foldersAsked([]), "no argument").toBeUndefined();
	expect(foldersAsked(["--within=5"]), "a time alone").toBeUndefined();
	expect(foldersAsked(["--folders"]), "the flag alone").toEqual({
		withinMs: 60_000,
	});
	expect(foldersAsked(["--folders", "--within=300"]), "with a time").toEqual({
		withinMs: 300_000,
	});
});

it("refuses a time that is none, saying how one is written", () => {
	expect(foldersAsked(["--folders", "--within=soon"])).toBe(
		"--within=soon names no time: give the seconds its sizes may take, as --within=300",
	);
});

it("reads back what a sweep's file of its kept trees says, and why where none reads", () => {
	const dir = dirname(sweepLockPath());
	expect(readKept(dir), "before any sweep wrote one").toMatch(/ENOENT/);
	mkdirSync(dir, { recursive: true });

	writeKept(
		dir,
		{ at: Date.parse("2026-12-16T16:42:30.806Z"), end: "partly" },
		[{ path: "/trees/a", why: "it has uncommitted changes" }],
		() => [],
	);

	expect(readKept(dir), "the file a run wrote").toEqual({
		at: "2026-12-16T16:42:30.806Z",
		end: "partly",
		kept: [{ path: "/trees/a", why: "it has uncommitted changes" }],
	});
});

it("lists a tree this process holds as a live session's, one a sweep kept by its word, and a folder no record names as nothing's", async () => {
	const ours = cut("ours");
	const kept = cut("kept");
	const memory = createTreeMemory(treeRecordDir());
	await memory.rememberHeldByUs(ours);
	const loose = join(cutTreeDir(), "laid-by-hand");
	mkdirSync(loose);
	writeKept(
		dirname(sweepLockPath()),
		{ at: Date.parse("2026-12-16T16:42:30.806Z"), end: "ran" },
		[{ path: kept.path, why: "it has uncommitted changes" }],
		() => [],
	);

	const listed = await listFolders({
		withinMs: 60_000,
		claimedBy: async () => new Map([[kept.path, ["QEST-1"]]]),
		platform: "linux",
	});

	expect(fieldsOf(listed.lines, ours.path).slice(0, 2)).toEqual([
		"a live session",
		"unjudged: the last sweep named it among no tree it kept",
	]);
	expect(fieldsOf(listed.lines, kept.path).slice(0, 2)).toEqual([
		"a hypha's claim (QEST-1)",
		"stays: it has uncommitted changes",
	]);
	expect(fieldsOf(listed.lines, loose)).toEqual([
		"nothing",
		"unjudged: the last sweep named it among no tree it kept",
		expect.stringMatching(/^\d+ bytes$/),
		expect.stringMatching(/; no record$/),
		expect.stringMatching(/^newest write \d{4}-/),
	]);
	expect(fieldsOf(listed.lines, ours.path)[3], "its record's times").toMatch(
		/; record last used \d{4}-/,
	);
	expect(listed.ending, "the line it ends on").toContain(
		"It reached everything it reads.",
	);
});

it("reads what each of a sweep's memories kept, naming the rule that kept it", () => {
	const dir = dirname(sweepLockPath());
	mkdirSync(dir, { recursive: true });
	writeFileSync(
		join(dir, "idle-kept.json"),
		JSON.stringify({ "/trees/a": { stamp: "s", at: 1000, why: "a why" } }),
	);
	writeFileSync(
		join(dir, "ended-kept.json"),
		JSON.stringify({ "/trees/b": { stamp: "s", at: 2000 } }),
	);

	expect(readRemembered(dir), "what the memories hold").toEqual([
		{ path: "/trees/a", by: "the idle rule", at: 1000, why: "a why" },
		{ path: "/trees/b", by: "the ended rule", at: 2000 },
	]);
});

it("lists a folder a sweep's memory holds as kept by that rule", async () => {
	const idle = cut("idle");
	const dir = dirname(sweepLockPath());
	mkdirSync(dir, { recursive: true });
	writeFileSync(
		join(dir, "idle-kept.json"),
		JSON.stringify({
			[idle.path]: { stamp: "s", at: Date.parse("2026-12-15T03:00:00.000Z") },
		}),
	);

	const listed = await listFolders({ withinMs: 60_000, claimedBy: noClaims });

	expect(fieldsOf(listed.lines, idle.path)[1], "a sweep's word of it").toBe(
		"stays by the idle rule, judged 2026-12-15T03:00:00.000Z, which kept no why",
	);
});

it("says on a Mac that each size is at most that, and ends on the claims it couldn't read", async () => {
	const loose = join(cutTreeDir(), "laid-by-hand");
	mkdirSync(loose, { recursive: true });

	const listed = await listFolders({
		withinMs: 60_000,
		claimedBy: () => Promise.reject(new Error("a realm can't be listed")),
		platform: "darwin",
	});

	expect(fieldsOf(listed.lines, loose)[2] ?? "", "its bytes").toMatch(
		/^\d+ bytes, at most: a cloned file counts whole each time$/,
	);
	expect(listed.ending, "the line it ends on").toContain(
		"the hyphae's claims (a realm can't be listed), so a folder a hypha claims doesn't say so",
	);
});

it("drops no record of a tree gone from the disk, as the broker's own recall would", async () => {
	const gone = cut("gone");
	createTreeMemory(treeRecordDir()).remember(gone);
	rmSync(gone.path, { recursive: true });
	const before = namesUnder(treeRecordDir());
	expect(before, "the record written").toHaveLength(1);

	const listed = await listFolders({
		withinMs: 60_000,
		claimedBy: noClaims,
	});

	expect(listed.ending, "the line it ends on").toContain("Listed 0 folders");
	expect(namesUnder(treeRecordDir()), "the records after").toEqual(before);
});
