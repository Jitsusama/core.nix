/**
 * A steered session's carry and the checkout it was started in, where
 * that checkout's git settings are ones a fenced command can write: a
 * clone a person keeps outside `~/src`, or one in a hypha's scratch.
 *
 * Such a checkout was left behind, since the carry's own git runs as
 * the person and would start what those settings name. Here the
 * session has a fence, so the carry reads and packs the checkout by
 * this package's pi-carry, run as the session's commands run, through
 * real git and a real node: it arrives as a tree of the session's
 * own, as a checkout under `src` does. The fence here is the one a
 * session has whose pi is itself inside a sandbox, so its commands
 * run as they are; that a fence holds what runs in it is the fence's
 * own to prove. What is proven here is whose run starts git in the
 * checkout: a git first on `PATH` writes down each start, and across
 * the whole carry every one in the checkout is the session's.
 */

import { execFileSync } from "node:child_process";
import { existsSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import { carryThisSession } from "../../../extensions/mesh-workflow/carrying.ts";
import { arrivalFolder, arrive } from "../../../lib/internal/carry/arrive.ts";
import {
	doneFileOf,
	handoverOf,
	readHandover,
	underHome,
} from "../../../lib/internal/carry/handover.ts";
import { closeLanded } from "../../../lib/internal/carry/under-way.ts";
import { thisMachine } from "../../../lib/internal/machine/machine.ts";
import { questsDir } from "../../../lib/internal/paths.ts";
import { sessionRegistryDir } from "../../../lib/internal/quest/sessions/loaded.ts";
import { questWorkspacesRoot } from "../../../lib/internal/quest/workspace/workspace-root.ts";
import type { Sandbox } from "../../../lib/internal/sandbox/sandbox.ts";
import { treeRecordDir } from "../../../lib/internal/work-records.ts";
import { fakeClock } from "../../lib/internal/carry/support/arriving.ts";
import {
	bareOrigin,
	cloneAt,
	commit,
	exec,
	folder,
	removeAll,
} from "../../lib/internal/carry/support/machines.ts";
import { git } from "../../support/git-fixture.ts";
import { loaded, session } from "./support/carrying.ts";

// The fence of every session here: its pi is inside a sandbox, so its
// commands run as they are, and a carry has a fence to read in.
vi.mock("../../../lib/internal/sandbox/sandbox.ts", async (original) => ({
	...(await original<
		typeof import("../../../lib/internal/sandbox/sandbox.ts")
	>()),
	sandboxFor: (): Sandbox => ({ kind: "none", asked: "fence" }),
}));

const QUEST = "QEST-20261216-FENCED";

/** Where a machine keeps its hyphae's scratch folders, from its home. */
const SCRATCHES = join(".cache", "pi", "scratch");
const ID = "s-fenced";

const made: string[] = [];
afterEach(() => {
	// A carried hold stays until its session's close lands.
	closeLanded(ID);
	for (const kept of [
		sessionRegistryDir(),
		treeRecordDir(),
		questsDir(),
		questWorkspacesRoot(),
	])
		rmSync(kept, { recursive: true, force: true });
	removeAll(made);
	vi.unstubAllEnvs();
});

/** This machine's git, as `PATH` finds it before a case puts another first. */
const GIT = execFileSync("sh", ["-c", "command -v git"], {
	encoding: "utf8",
}).trim();

/**
 * Puts a git first on `PATH` that writes down whose run started it,
 * in which folder and with which words, then runs this machine's;
 * answers the file it writes to. A session's run names its session,
 * and a git the carry starts itself names none.
 */
function witnessedGit(): string {
	const bin = folder(made, "bin");
	const log = join(bin, "started");
	writeFileSync(
		join(bin, "git"),
		`#!/bin/sh\nprintf '%s\\t%s\\t%s\\n' "${"$"}{PI_SESSION_ID:-outside}" "$PWD" "$*" >> ${log}\nexec ${GIT} "$@"\n`,
		{ mode: 0o755 },
	);
	vi.stubEnv("PATH", `${bin}:${process.env.PATH}`);
	// The session's id is its run's alone to say.
	vi.stubEnv("PI_SESSION_ID", "");
	return log;
}

/** Where the work tool cuts its trees under `home`, on either machine. */
const treesOf = (home: string) => join(home, "state", "work", "trees");

/** This machine's handover folder for the hypha. */
const handover = () => handoverOf(questWorkspacesRoot(), QUEST, thisMachine());

/** The session's file, as pi keeps one, saying where it ran. */
function fileOf(cwd: string): string {
	const file = join(folder(made, "sessions"), `2026-12-16_${ID}.jsonl`);
	writeFileSync(file, `${JSON.stringify({ type: "session", id: ID, cwd })}\n`);
	return file;
}

/**
 * A checkout of its own at `at` under `home`, where the fence keeps
 * no repository's settings, on a branch with a commit no remote has,
 * a change never committed and a file never added.
 */
async function started(home: string, at: string) {
	// The machine's scratches lie under its home, as they do on one.
	vi.stubEnv("PI_QUEST_WORKSPACES", join(home, SCRATCHES));
	const tree = await cloneAt(await bareOrigin(made), join(home, at));
	await git(tree, "checkout", "-q", "-b", "topic");
	const head = await commit(tree, "work.txt", "unpushed\n");
	writeFileSync(join(tree, "README.md"), "changed, never committed\n");
	writeFileSync(join(tree, "draft.txt"), "never added\n");
	return { tree, head };
}

/**
 * Carries the session started in `cwd` to skiff, keeping what it is
 * told and each git started while it went, as {@link witnessedGit}
 * wrote it down.
 */
async function carriedFrom(home: string, cwd: string) {
	loaded(ID, QUEST);
	const told: string[] = [];
	const path = process.env.PATH;
	const log = witnessedGit();
	try {
		await carryThisSession(session(ID, cwd, fileOf(cwd)), "skiff", {
			home,
			trees: treesOf(home),
			note: (text) => {
				told.push(text);
			},
		});
	} finally {
		// What the case itself asks of git afterwards is no carry's.
		vi.stubEnv("PATH", path ?? "");
	}
	const gits = existsSync(log)
		? readFileSync(log, "utf8").split("\n").filter(Boolean)
		: [];
	return { told, gits, done: readHandover(doneFileOf(handover(), ID)) };
}

/** The session's arrival on the machine whose home is `arriving`: whether it went through whole. */
function arrivedAt(arriving: string): Promise<boolean> {
	return arrive({
		exec,
		from: handover(),
		session: ID,
		home: arriving,
		scratch: join(questWorkspacesRoot(), QUEST),
		clock: fakeClock(),
		say: () => {},
		timed: () => undefined,
		takeNotes: async (_quest, notes) => notes.length,
		inUse: () => undefined,
		sessions: folder(made, "store"),
		trees: treesOf(arriving),
		records: join(arriving, "state", "work", "cut"),
	});
}

/** What git says stands changed in `tree`, and the commit it is at. */
async function stoodAs(tree: string): Promise<string> {
	return `${await git(tree, "rev-parse", "HEAD")}\n${await git(tree, "status", "--porcelain")}`;
}

describe("a fenced session's carry and a start checkout whose git settings a fenced command can write", () => {
	it.each([
		[
			"a folder the person keeps outside the ones the fence guards",
			"projects/app",
		],
		// Its own, which a fence lets its commands write: another's is
		// read-only inside one, and a pack there can't write its objects.
		["its own hypha's scratch", join(SCRATCHES, QUEST, "app")],
	])(
		"takes one in %s through the session's own runs, and it arrives as a tree of the session's own with its branch, its commit no remote has and its changes",
		async (_where, at) => {
			const home = folder(made, "home");
			const { tree, head } = await started(home, at);
			const before = await stoodAs(tree);

			const { done, told, gits } = await carriedFrom(home, tree);

			const inIt = gits.filter((started) => started.includes(tree));
			expect(
				inIt.filter((started) => started.startsWith(`${ID}\t`)).length,
				"git was started in the checkout by the session's own runs",
			).toBeGreaterThan(0);
			expect(
				inIt.filter((started) => !started.startsWith(`${ID}\t`)),
				"and by nothing else: no git of the carry's own, start to end",
			).toEqual([]);
			expect(
				told.filter((text) =>
					text.includes("git couldn't list what it ignores"),
				),
				"and the session is told nothing git ignores in it was listed",
			).toEqual([
				expect.stringContaining(
					`- ${tree}: git couldn't list what it ignores there: a sandboxed command can write its git settings`,
				),
			]);

			expect(done?.trees, "its done file names the one tree").toHaveLength(1);
			const named = done?.trees[0];
			expect(named?.path, "directly within the work tool's trees").toMatch(
				/^~\/state\/work\/trees\/app-[0-9a-f]{16}$/,
			);
			expect(done?.cwd, "and the session's folder is that tree").toBe(
				named?.path,
			);
			expect(named?.head, "at the commit no remote has").toBe(head);
			expect(named?.own, "marked the session's own").toBe(true);
			expect(
				told.filter((text) =>
					text.includes("a carry took the checkout it was started in"),
				)[0],
				"and the session is told how many files never added go",
			).toContain("its changes, 1 file never added among them, arrive");
			expect(await stoodAs(tree), "the checkout stands as it stood").toBe(
				before,
			);

			const arriving = folder(made, "arriving");
			expect(await arrivedAt(arriving), "the arrival goes through whole").toBe(
				true,
			);
			const placed = underHome(named?.path ?? "", arriving);
			expect(await git(placed, "rev-parse", "HEAD"), "its commit came").toBe(
				head,
			);
			expect(
				await git(placed, "rev-parse", "--abbrev-ref", "HEAD"),
				"on its branch",
			).toBe("topic");
			expect(
				readFileSync(join(placed, "README.md"), "utf8"),
				"with its change never committed",
			).toBe("changed, never committed\n");
			expect(
				readFileSync(join(placed, "draft.txt"), "utf8"),
				"and its file never added",
			).toBe("never added\n");
			expect(
				done === undefined
					? undefined
					: arrivalFolder(done, arriving, join(questWorkspacesRoot(), QUEST)),
				"and the session starts in it",
			).toBe(placed);
		},
		120_000,
	);

	it("keeps the session where the read inside its fence finds a checkout the carry can't bring whole, saying why", async () => {
		const home = folder(made, "home");
		const { tree } = await started(home, "projects/app");
		await git(tree, "remote", "remove", "origin");
		loaded(ID, QUEST);

		await expect(
			carryThisSession(session(ID, tree, fileOf(tree)), "skiff", {
				home,
				trees: treesOf(home),
			}),
		).rejects.toThrow(
			`can't go with it whole, so nothing was carried: Its read, run inside this session's fence, said, in words nothing checked: "It has no origin, so the other machine has nowhere to clone it from."`,
		);
	}, 120_000);
});
