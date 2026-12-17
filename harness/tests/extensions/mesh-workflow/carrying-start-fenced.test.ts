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
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import { carryThisSession } from "../../../extensions/mesh-workflow/carrying.ts";
import { arrivalFolder } from "../../../lib/internal/carry/arrive.ts";
import {
	credentialsRead,
	type ReadsCredentials,
} from "../../../lib/internal/carry/credential-files.ts";
import { underHome } from "../../../lib/internal/carry/handover.ts";
import type { Sandbox } from "../../../lib/internal/sandbox/sandbox.ts";
import { KEY, standIn } from "../../lib/internal/carry/support/gitleaks.ts";
import {
	bareOrigin,
	cloneAt,
	commit,
	folder,
} from "../../lib/internal/carry/support/machines.ts";
import { git } from "../../support/git-fixture.ts";
import { loaded, session } from "./support/carrying.ts";
import { carriedStart, treesOf } from "./support/carrying-start.ts";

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
// An id as pi makes one, begun at the epoch: every file a case makes
// was made since, so each file never added goes.
const ID = "00000000-0000-7000-8000-0000000fe2ce";

/**
 * A carry that reads no file for a credential, as a room's doesn't,
 * so a case that isn't about that read goes the one way on every
 * machine, with a gitleaks in its system's own profile or none.
 */
const UNREAD = () => undefined;

/** The one session these cases carry, and the folders they make. */
const leaving = carriedStart(ID, QUEST);
const { made } = leaving;

afterEach(() => {
	leaving.cleared();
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
 * wrote it down; its carry reads for a credential where `reads`
 * says a read.
 */
async function carriedFrom(
	home: string,
	cwd: string,
	reads: () => ReadsCredentials | undefined = UNREAD,
) {
	loaded(ID, QUEST);
	const told: string[] = [];
	const path = process.env.PATH;
	const log = witnessedGit();
	try {
		await carryThisSession(session(ID, cwd, fileOf(cwd)), "skiff", {
			home,
			trees: treesOf(home),
			reads,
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
	return { told, gits, done: leaving.done() };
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
			expect(
				await leaving.arrivedAt(arriving),
				"the arrival goes through whole",
			).toBe(true);
			const placed = underHome(named?.path ?? "", arriving);
			await leaving.cameAsLeft(placed, head);
			expect(
				done === undefined
					? undefined
					: arrivalFolder(done, arriving, leaving.scratch()),
				"and the session starts in it",
			).toBe(placed);
		},
		120_000,
	);

	// The run inside the fence takes gitleaks from the system's own
	// profile and from nowhere a session's command could write, the
	// path among them: a stand-in put first on the path, which names
	// no file, is never the one that reads. So the key stays on every
	// machine: read as one where that profile has a gitleaks, and read
	// by nothing where it has none.
	it("has the session's own runs read each file that would go for a credential, by no gitleaks the path names, and leaves a key where it lies, named to nobody", async () => {
		const home = folder(made, "home");
		const { tree } = await started(home, "projects/app");
		writeFileSync(join(tree, "deploy.key"), KEY);
		const { dir, saw } = await standIn(made, [
			'touch "$saw/ran"',
			'printf \'[{"File":"read/staged/2","RuleID":"private-key"},{"File":"read/staged/0","RuleID":"carry-laid"},{"File":"read/staged/1","RuleID":"carry-laid"},{"File":"read/staged/2","RuleID":"carry-laid"}]\' > report.json',
		]);
		vi.stubEnv("PATH", `${dir}:${process.env.PATH}`);

		const { done, told } = await carriedFrom(home, tree, () =>
			credentialsRead(),
		);

		expect(existsSync(join(saw, "ran")), "the one on the path never ran").toBe(
			false,
		);
		const patch = readFileSync(
			join(leaving.handover(), done?.trees[0]?.patch ?? ""),
			"utf8",
		);
		expect(patch, "its change goes").toContain("+changed, never committed");
		expect(patch, "and the key doesn't").not.toContain("deploy.key");
		expect(patch, "by its name or by what it holds").not.toContain(
			"PRIVATE KEY",
		);
		const said = told.join("\n");
		expect(said, "the session is told, by a count").toContain(
			"Of its files never added that would have gone,",
		);
		expect(said, "and by no name").toContain(
			"The read was made inside this session's fence, which passes out no name of",
		);
		expect(said).not.toContain("deploy.key");
		expect(
			done?.neverAdded,
			"and its done file counts what its pack's own read kept back, and names no file",
		).toMatchObject({ kept: expect.anything() });
		expect(done?.neverAdded).not.toHaveProperty("files");
	}, 120_000);

	it("keeps the session where the read inside its fence finds a checkout the carry can't bring whole, saying why", async () => {
		const home = folder(made, "home");
		const { tree } = await started(home, "projects/app");
		await git(tree, "remote", "remove", "origin");
		loaded(ID, QUEST);

		await expect(
			carryThisSession(session(ID, tree, fileOf(tree)), "skiff", {
				home,
				trees: treesOf(home),
				reads: UNREAD,
			}),
		).rejects.toThrow(
			`can't go with it whole, so nothing was carried: Its read, run inside this session's fence, said, in words nothing checked: "It has no origin, so the other machine has nowhere to clone it from."`,
		);
	}, 120_000);
});
