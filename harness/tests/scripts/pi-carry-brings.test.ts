/**
 * pi-carry brings FOLDER: whether a session's own carry would bring
 * the checkout it was started in, asked on the machine it would leave
 * by whatever moves idle sessions off it. That program runs outside
 * every fence, as the person, for each such session again and again,
 * so the answer is one line and an exit it can read, and asking
 * changes nothing in the checkout.
 */

import { execFile, spawn } from "node:child_process";
import { randomBytes } from "node:crypto";
import {
	existsSync,
	mkdirSync,
	readdirSync,
	statSync,
	utimesSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { createTreeMemory } from "../../lib/core/work/memory.ts";
import {
	bareOrigin,
	cloneAt,
	commit,
	folder,
	removeAll,
} from "../lib/internal/carry/support/machines.ts";
import { git } from "../support/git-fixture.ts";
import { machineIn, PI_CARRY, piCarrySaid } from "./support/carry-machines.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

/** A machine, and a checkout of its own there with work no remote has. */
async function machine() {
	const one = machineIn(made, "kestrel", folder(made, "cache"));
	const tree = await cloneAt(
		await bareOrigin(made),
		// Under `src`, where the fence keeps a repository's settings.
		join(one.home, "src", "app"),
	);
	await git(tree, "checkout", "-q", "-b", "topic");
	await commit(tree, "work.txt", "unpushed\n");
	writeFileSync(join(tree, "README.md"), "changed, never committed\n");
	writeFileSync(join(tree, "draft.txt"), "never added\n");
	return { ...one, tree };
}

/** The lines `stdout` holds. */
const linesOf = (stdout: string) =>
	stdout.split("\n").filter((line) => line !== "");

/** Every file under `dir`, with its size and when it was last written. */
function filesIn(dir: string): string[] {
	return readdirSync(dir, { recursive: true, encoding: "utf8" })
		.sort()
		.map((name) => {
			const at = statSync(join(dir, name));
			return `${name} ${at.isDirectory() ? "" : `${at.size} ${at.mtimeMs}`}`;
		});
}

describe("pi-carry brings", () => {
	it("exits 0 and says in one line that the carry brings a checkout with work no remote has", async () => {
		const { env, tree } = await machine();

		const said = await piCarrySaid(env, "brings", tree);

		expect(said.code, said.stderr).toBe(0);
		expect(linesOf(said.stdout), "one line").toHaveLength(1);
		expect(said.stdout).toContain(tree);
		expect(said.stdout).toContain("whole");
	});

	it("exits 0 for a checkout that holds nothing of its own, saying its session leaves nothing of it behind", async () => {
		const { env, home } = await machine();
		const clean = await cloneAt(
			await bareOrigin(made),
			join(home, "src", "clean"),
		);

		const said = await piCarrySaid(env, "brings", clean);

		expect(said.code, said.stderr).toBe(0);
		expect(linesOf(said.stdout), "one line").toHaveLength(1);
		expect(said.stdout).toContain("leaves nothing of it behind");
	});

	it("says how many worktrees linked to it stay", async () => {
		const { env, home, tree } = await machine();
		await git(tree, "worktree", "add", "-q", join(home, "linked"), "-b", "a");

		const said = await piCarrySaid(env, "brings", tree);

		expect(said.code, said.stderr).toBe(0);
		expect(said.stdout).toContain("the 1 worktree linked to it");
	});

	it("exits 1 and says in one line what it would not bring, a bisect half done", async () => {
		const { env, tree } = await machine();
		await git(tree, "bisect", "start");

		const said = await piCarrySaid(env, "brings", tree);

		expect(said.code, said.stderr).toBe(1);
		expect(linesOf(said.stdout), "one line").toHaveLength(1);
		expect(said.stdout).toContain("a bisect is half done in it");
	});

	it("exits 1 for a folder in no checkout, one that is gone, and a checkout's own git folder", async () => {
		const { env, home, tree } = await machine();
		mkdirSync(join(home, "notes"));

		const plain = await piCarrySaid(env, "brings", join(home, "notes"));
		const gone = await piCarrySaid(env, "brings", join(home, "nowhere"));
		const inside = await piCarrySaid(env, "brings", join(tree, ".git"));

		const all = [plain, gone, inside];
		expect(all.map((said) => said.code)).toEqual([1, 1, 1]);
		expect(
			all.map((said) => linesOf(said.stdout).length),
			"each in one line",
		).toEqual([1, 1, 1]);
	});

	// It runs as the person, with no session's fence to read such a
	// checkout in, and git started in it would start what a fenced
	// command wrote in its settings. Not 0: a session with no fence
	// leaves such a checkout behind, and 0 never means that.
	it("exits 2 for a checkout whose git settings the fence doesn't keep, starting no git, and says its session's carry reads it inside that session's fence or goes without it", async () => {
		const { env, home } = await machine();
		const unkept = await cloneAt(
			await bareOrigin(made),
			join(home, "projects", "app"),
		);
		writeFileSync(join(unkept, "draft.txt"), "never added\n");
		// A git first on its PATH that says it was started.
		const bin = join(home, "bin");
		mkdirSync(bin);
		writeFileSync(
			join(bin, "git"),
			`#!/bin/sh\necho started >> ${join(home, "git-started")}\nexit 1\n`,
			{ mode: 0o755 },
		);

		const said = await piCarrySaid(
			{ ...env, PATH: `${bin}:${env.PATH}` },
			"brings",
			unkept,
		);

		expect(said.code, said.stderr).toBe(2);
		expect(linesOf(said.stdout), "one line").toHaveLength(1);
		expect(said.stdout).toContain("inside that session's fence");
		expect(said.stdout).toContain("no git was started in it here");
		expect(said.stdout).toContain(
			"A session whose commands run in no fence goes without it",
		);
		expect(existsSync(join(home, "git-started")), "a git was started").toBe(
			false,
		);
	});

	it("exits 1 for such a checkout with a merge half done, which it tells with no git", async () => {
		const { env, home } = await machine();
		const unkept = await cloneAt(
			await bareOrigin(made),
			join(home, "projects", "app"),
		);
		writeFileSync(join(unkept, ".git", "MERGE_HEAD"), "0".repeat(40));

		const said = await piCarrySaid(env, "brings", unkept);

		expect(said.code, said.stderr).toBe(1);
		expect(said.stdout).toContain("a merge is half done in it");
	});

	it("says how many files never added go with a checkout it brings", async () => {
		const { env, tree } = await machine();

		const said = await piCarrySaid(env, "brings", tree);

		expect(said.stdout).toContain(
			"and its changes, 1 file never added among them, go as a tree of that session's own, and the checkout stays",
		);
	});

	// A session that holds its start checkout by a record takes it by
	// that, whole, and weighs no file in it by age: a mover that lets a
	// session leave on the word that its carry leaves an older file must
	// not read this line as the one it knows.
	it("says files never added go whole by the work tool's record of a checkout one names, and as before of one with none", async () => {
		const { env, home, tree } = await machine();
		const records = join(
			home,
			".local",
			"state",
			"pi",
			"agentic-harness.pi",
			"work",
			"cut",
		);
		createTreeMemory(records).remember({
			identity: { key: "app", shareable: false },
			path: tree,
			providerId: "git",
			sessions: ["s-holds"],
		});
		mkdirSync(join(tree, "deep"));

		const said = await piCarrySaid(env, "brings", join(tree, "deep"));

		expect(said.code, said.stderr).toBe(0);
		expect(said.stdout).toContain(
			"and its changes, 1 file never added among them, go whole by the work tool's record of it where that session or its hypha holds one, each file never added with them, and else as a tree of that session's own, and the checkout stays",
		);

		await git(tree, "add", "draft.txt");
		const added = await piCarrySaid(env, "brings", tree);
		expect(added.stdout, "none never added").toContain(
			"and its changes go as a tree of that session's own",
		);
	});

	it("exits 66, with why on stderr and nothing on stdout, for a checkout git can't read", async () => {
		const { env, tree } = await machine();
		// A head git can't follow: every question of it ends 128.
		writeFileSync(join(tree, ".git", "HEAD"), "no head\n");

		const said = await piCarrySaid(env, "brings", tree);

		expect(said.code, said.stdout).toBe(66);
		expect(said.stdout).toBe("");
		expect(said.stderr).toContain("wasn't read: Git ended 128 reading it");
	});

	it.each([
		["no folder", []],
		["two folders", ["/a", "/b"]],
		["a folder not named whole", ["projects/app"]],
		["a word it doesn't take", ["/a", "--session", "s-1"]],
	])("exits 64 when asked with %s", async (_how, words) => {
		const { env } = await machine();

		const said = await piCarrySaid(env, "brings", ...words);

		expect(said.code, said.stdout).toBe(64);
	});

	it("writes nothing in the checkout, or in its git folder", async () => {
		const { env, home, tree } = await machine();
		await git(tree, "worktree", "add", "-q", join(home, "linked"), "-b", "a");
		const before = filesIn(tree);

		const said = await piCarrySaid(env, "brings", tree);

		expect(said.code, said.stderr).toBe(0);
		expect(filesIn(tree), "no file of it, or of its git, changed").toEqual(
			before,
		);
	});
});

describe("pi-carry reads and pi-carry packs, which a session's carry runs inside that session's fence", () => {
	/** What pi-carry wrote to its standard output, as bytes, and exited with. */
	function wrote(env: NodeJS.ProcessEnv, ...words: string[]) {
		return new Promise<{ code: number | null; stdout: Buffer }>((done) => {
			execFile(
				"node",
				["--disable-warning=MODULE_TYPELESS_PACKAGE_JSON", PI_CARRY, ...words],
				{ env, encoding: "buffer", maxBuffer: 64 * 1024 * 1024 },
				(error, stdout) =>
					done({
						code: error === null ? 0 : ((error.code as number) ?? null),
						stdout,
					}),
			);
		});
	}

	it("reads: one JSON line saying what a carry would do with the checkout, and exit 0 whatever it says", async () => {
		const { env, home, tree } = await machine();
		mkdirSync(join(home, "notes"));

		const brought = await wrote(env, "reads", tree);
		const none = await wrote(env, "reads", join(home, "notes"));

		expect([brought.code, none.code], "each said, so each ends 0").toEqual([
			0, 0,
		]);
		expect(JSON.parse(brought.stdout.toString())).toEqual({
			kind: "brought",
			folder: tree,
			linked: 0,
			inside: [],
			added: 1,
		});
		expect(JSON.parse(none.stdout.toString()).kind, "no checkout").toBe(
			"unread",
		);
	});

	// The session's own carry tells the run when its session began.
	// What stays for its age is said as a count: thousands of names
	// would pass what the carry takes of a line.
	it.each([
		["after every file there", () => String(Date.now() + 60_000)],
		["at no moment anything says", () => "unknown"],
	])(
		"reads: told its session began %s, it says how many files never added stay, names none, and packs none",
		async (_when, word) => {
			const { env, tree } = await machine();
			const began = word();

			const read = await wrote(env, "reads", tree, began);
			const packed = await wrote(env, "packs", tree, began);

			expect([read.code, packed.code], "each said").toEqual([0, 0]);
			expect(JSON.parse(read.stdout.toString())).toMatchObject({
				kind: "brought",
				added: 0,
				older: 1,
			});
			expect(read.stdout.toString(), "no name of it").not.toContain(
				"draft.txt",
			);
			const patch = packed.stdout.toString("latin1");
			expect(patch, "the change to a file git tracks").toContain(
				"+changed, never committed",
			);
			expect(patch, "and no older file").not.toContain("+never added");
		},
	);

	it("packs: one JSON line, then the bundle and the patch at the sizes it gives, and nothing after", async () => {
		const { env, tree } = await machine();

		const said = await wrote(env, "packs", tree);

		expect(said.code).toBe(0);
		const end = said.stdout.indexOf(0x0a);
		const line = JSON.parse(said.stdout.subarray(0, end).toString());
		expect(line).toMatchObject({
			kind: "packed",
			branch: "topic",
			head: await git(tree, "rev-parse", "HEAD"),
		});
		expect(line.bundle, "a bundle").toBeGreaterThan(0);
		expect(line.patch, "a patch").toBeGreaterThan(0);
		expect(said.stdout.length, "the whole of what it wrote").toBe(
			end + 1 + line.bundle + line.patch,
		);
		expect(
			said.stdout
				.subarray(end + 1 + line.bundle)
				.toString()
				.includes("+never added"),
			"the patch last",
		).toBe(true);
		expect(filesIn(tree).length, "the checkout stands").toBeGreaterThan(0);
	});

	// A run exits as it answers, and what its reader hasn't taken by
	// then is lost: the carry then counts fewer bytes than the line
	// gives and refuses a checkout that packed well.
	it("packs: every byte the line gives reaches a reader that is slow to take them", async () => {
		const { env, tree } = await machine();
		// Past what a pipe holds, and nothing git can make smaller.
		await commit(
			tree,
			"large.bin",
			randomBytes(2 * 1024 * 1024).toString("hex"),
		);

		const child = spawn(
			"node",
			[
				"--disable-warning=MODULE_TYPELESS_PACKAGE_JSON",
				PI_CARRY,
				"packs",
				tree,
			],
			{ env, stdio: ["ignore", "pipe", "ignore"] },
		);
		const pieces: Buffer[] = [];
		const code = new Promise<number | null>((done) =>
			child.once("close", done),
		);
		// The reader takes nothing for a moment, so the pipe fills and
		// the run waits on it, as a carry busy writing to disk makes it.
		await new Promise((taken) => setTimeout(taken, 1500));
		child.stdout.on("data", (piece: Buffer) => pieces.push(piece));

		expect(await code).toBe(0);
		const wrote = Buffer.concat(pieces);
		const end = wrote.indexOf(0x0a);
		const line = JSON.parse(wrote.subarray(0, end).toString());
		expect(line.bundle, "a bundle past what a pipe holds").toBeGreaterThan(
			1024 * 1024,
		);
		expect(wrote.length, "the whole of what the line gives").toBe(
			end + 1 + line.bundle + line.patch,
		);
	}, 120_000);

	// A pack its carry stopped at its clock is killed, and takes away
	// nothing: every try of that carry would leave another bundle.
	it("packs: takes away the folder a pack killed long ago left in the temporary folder, and leaves a young one", async () => {
		const { env, home, tree } = await machine();
		const temporary = join(home, "tmp");
		const old = join(temporary, "pi-carry-packs-killed");
		const young = join(temporary, "pi-carry-packs-going");
		mkdirSync(old, { recursive: true });
		mkdirSync(young);
		writeFileSync(join(old, "packed.bundle"), "half a bundle");
		const anHourAgo = new Date(Date.now() - 60 * 60_000);
		utimesSync(old, anHourAgo, anHourAgo);

		const said = await wrote({ ...env, TMPDIR: temporary }, "packs", tree);

		expect(said.code).toBe(0);
		expect(readdirSync(temporary), "its own folder gone too").toEqual([
			"pi-carry-packs-going",
		]);
	});

	it("packs: the read's own line, and no bytes, for a checkout a carry would not bring", async () => {
		const { env, tree } = await machine();
		await git(tree, "remote", "remove", "origin");

		const said = await wrote(env, "packs", tree);

		expect(said.code).toBe(0);
		expect(JSON.parse(said.stdout.toString())).toEqual({
			kind: "refused",
			why: "It has no origin, so the other machine has nowhere to clone it from.",
		});
	});

	it.each([
		["reads", []],
		["reads", ["projects/app"]],
		["packs", ["/a", "/b"]],
		["packs", ["/a", "--session", "s-1"]],
		// A start that is neither a count of milliseconds nor `unknown`.
		["reads", ["/a", "yesterday"]],
		["packs", ["/a", "1e9"]],
		["reads", ["/a", "12", "13"]],
	])(
		"exits 64 with a JSON line when %s is asked wrongly",
		async (form, words) => {
			const { env } = await machine();

			const said = await wrote(env, form, ...words);

			expect(said.code).toBe(64);
			expect(JSON.parse(said.stdout.toString()).kind).toBe("failed");
		},
	);
});
