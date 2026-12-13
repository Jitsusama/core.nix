/**
 * Carrying away a tree that is refused part-way, through real git but
 * for the one call that fails.
 *
 * A tree is weighed in steps: read as a tree, on a branch, with an
 * origin, bundled, then its changes taken. One refused while it is
 * bundled or at its changes is refused with what that step said, is
 * named in no done file and leaves no file for the share. And a quest's
 * own trees go together, so its carry asks nothing of the trees after
 * the one refused.
 *
 * One carried whole is weighed last against what the share takes: a
 * patch of exactly that goes, and one a byte over refuses its tree as
 * a bundle over it does. And what a carry places takes out only what
 * its own earlier carry named or its own session file's other form,
 * and its done file and its refusal say no more than there is.
 */

import {
	mkdirSync,
	readdirSync,
	readFileSync,
	statSync,
	writeFileSync,
} from "node:fs";
import { basename, join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
	CarryNotWhole,
	carryAway,
	carryQuestTrees,
} from "../../../../lib/internal/carry/carry-away.ts";
import { readHandover } from "../../../../lib/internal/carry/handover.ts";
import { git } from "../../../support/git-fixture.ts";
import {
	bareOrigin,
	cloneAt,
	commit,
	exec,
	folder,
	removeAll,
} from "./support/machines.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

const QUEST = "QEST-20261107-CARRY1";
const BOOM = { code: 128, stdout: "", stderr: "fatal: boom\n" };

/** A home with a clone of a fresh origin at `~/src/app`. */
async function homeWithTree() {
	const origin = await bareOrigin(made);
	const home = folder(made, "home");
	const tree = await cloneAt(origin, join(home, "src", "app"));
	const into = join(folder(made, "scratch"), QUEST, "handover", "kestrel");
	return { origin, home, tree, into };
}

/**
 * A home whose one tree holds a change never committed and no commit
 * of its own, carried once by `session`: where it went, and the patch
 * that carry left for the share, by its name and its size.
 */
async function carriedWithPatchAlone(session: string) {
	const { home, tree, into } = await homeWithTree();
	writeFileSync(join(tree, "README.md"), "changed\n");
	const first = await carryAway({
		exec,
		into,
		home,
		quest: QUEST,
		session: { id: session, cwd: home },
		trees: [tree],
	});
	const handed = first.handover.trees[0];
	expect(handed?.bundle, "no commit of its own, so no bundle").toBeUndefined();
	const patch = handed?.patch ?? "-";
	return { home, tree, into, patch, size: statSync(join(into, patch)).size };
}

/** A session file of one line, named `name`, in a folder of its own. */
function sessionFile(name: string): string {
	const file = join(folder(made, "sessions"), name);
	writeFileSync(file, '{"type":"message"}\n');
	return file;
}

/** The bundles and patches lying in `into`, where the share reads. */
function leftForShare(into: string): string[] {
	return readdirSync(into).filter((name) => /\.(bundle|patch)$/.test(name));
}

describe("carrying away a tree refused part-way", () => {
	it("refuses one git couldn't read while bundling it, with what that step said", async () => {
		const { home, tree, into } = await homeWithTree();

		const carried = await carryAway({
			exec: (command, args) =>
				args.includes("status") && args.includes("--porcelain")
					? Promise.resolve(BOOM)
					: exec(command, args),
			into,
			home,
			quest: QUEST,
			session: { id: "s-bundle", cwd: home },
			trees: [tree],
		});

		expect(carried.trees).toEqual([
			{
				kind: "refused",
				path: tree,
				why: "git couldn't say what this tree holds: fatal: boom",
			},
		]);
		expect(
			readHandover(carried.file)?.trees,
			"the done file names no tree",
		).toEqual([]);
	});

	// By its changes a tree with commits of its own has a bundle staged.
	it("refuses one whose changes git couldn't take, rather than carrying it without them", async () => {
		const { home, tree, into } = await homeWithTree();
		await git(tree, "checkout", "-q", "-b", "topic");
		await commit(tree, "work.txt", "unpushed\n");
		writeFileSync(join(tree, "README.md"), "changed\n");
		let bundled = 0;

		const carried = await carryAway({
			exec: (command, args) => {
				if (args.includes("bundle") && args.includes("create")) bundled += 1;
				return command === "env" && args.includes("add")
					? Promise.resolve(BOOM)
					: exec(command, args);
			},
			into,
			home,
			quest: QUEST,
			session: { id: "s-patch", cwd: home },
			trees: [tree],
		});

		expect(carried.trees).toEqual([
			{
				kind: "refused",
				path: tree,
				why: "git couldn't take its changes: fatal: boom",
			},
		]);
		expect(bundled, "its bundle was made before its changes failed").toBe(1);
		expect(
			readHandover(carried.file)?.trees,
			"the done file names no tree",
		).toEqual([]);
		expect(
			leftForShare(into),
			"neither its bundle nor a patch is left for the share",
		).toEqual([]);
	});

	it("asks nothing of a quest's trees after the one refused", async () => {
		const { origin, home, tree, into } = await homeWithTree();
		const beside = await cloneAt(origin, join(home, "src", "lib"));
		const asked: string[][] = [];

		const { trees } = await carryQuestTrees(
			(command, args) => {
				if (args.some((arg) => arg.includes(beside)))
					asked.push([command, ...args]);
				return args.includes("symbolic-ref") && args.includes(tree)
					? Promise.resolve(BOOM)
					: exec(command, args);
			},
			[tree, beside],
			into,
			home,
			QUEST,
		);

		expect(trees).toEqual([
			{
				kind: "refused",
				path: tree,
				why: "git couldn't read its branch: fatal: boom",
			},
			{
				kind: "refused",
				path: beside,
				why: `held back, since ${tree} was refused and a quest's own trees go together; its earlier carry stays as it was`,
			},
		]);
		expect(asked, "no git named the tree after it").toEqual([]);
	});
});

describe("carrying away a tree at what the share takes", () => {
	it("carries one whose patch is exactly what the share takes", async () => {
		const { home, tree, into, patch, size } =
			await carriedWithPatchAlone("s-fits");

		const carried = await carryAway({
			exec,
			into,
			home,
			quest: QUEST,
			session: { id: "s-fits", cwd: home },
			trees: [tree],
			largestFile: size,
		});

		expect(carried.trees.map((one) => one.kind)).toEqual(["carried"]);
		expect(leftForShare(into), "its patch is there to send").toEqual([patch]);
		expect(statSync(join(into, patch)).size).toBe(size);
	});

	// It has no bundle to weigh, so only its patch can refuse it.
	it("refuses one whose patch is a byte over, taking its earlier patch out", async () => {
		const { home, tree, into, patch, size } =
			await carriedWithPatchAlone("s-over");

		const carried = await carryAway({
			exec,
			into,
			home,
			quest: QUEST,
			session: { id: "s-over", cwd: home },
			trees: [tree],
			largestFile: size - 1,
		});

		expect(carried.trees).toEqual([
			{
				kind: "refused",
				path: tree,
				why: `Its ${patch} is ${size} bytes, over the ${size - 1} bytes the share carries.`,
			},
		]);
		expect(
			readHandover(carried.file)?.trees,
			"the done file names no tree",
		).toEqual([]);
		expect(
			leftForShare(into),
			"the patch its earlier done file named is not left behind unnamed",
		).toEqual([]);
	});
});

describe("carrying away over what an earlier carry left", () => {
	it("drops the gzipped form of its session file that an earlier carry left", async () => {
		const { home, into } = await homeWithTree();
		const file = sessionFile("2026-11-07_s-form.jsonl");
		mkdirSync(into, { recursive: true });
		writeFileSync(join(into, `${basename(file)}.gz`), "an earlier carry's\n");

		await carryAway({
			exec,
			into,
			home,
			quest: QUEST,
			session: { id: "s-form", cwd: home, file },
			trees: [],
		});

		expect(readdirSync(into).sort()).toEqual([
			"2026-11-07_s-form.jsonl",
			"s-form.done.json",
		]);
	});

	it("takes out the session file its earlier carry named, once its file goes by another name", async () => {
		const { home, into } = await homeWithTree();
		const carrying = {
			exec,
			into,
			home,
			quest: QUEST,
			trees: [],
		};
		await carryAway({
			...carrying,
			session: {
				id: "s-name",
				cwd: home,
				file: sessionFile("2026-11-07_s-name.jsonl"),
			},
		});

		await carryAway({
			...carrying,
			session: {
				id: "s-name",
				cwd: home,
				file: sessionFile("2026-11-08_s-name.jsonl"),
			},
		});

		expect(readdirSync(into).sort()).toEqual([
			"2026-11-08_s-name.jsonl",
			"s-name.done.json",
		]);
	});

	// A bundle under its tree's name that its done file never named
	// could be another carry's, and moving it aside would delete it.
	it("leaves a bundle beside its earlier patch that its earlier done file never named", async () => {
		const { home, into, patch } = await carriedWithPatchAlone("s-stray");
		const stray = patch.replace(/\.patch$/, ".bundle");
		writeFileSync(join(into, stray), "never named\n");

		await carryAway({
			exec,
			into,
			home,
			quest: QUEST,
			session: { id: "s-stray", cwd: home },
			trees: [],
		});

		expect(
			readdirSync(into).sort(),
			"its earlier patch is gone and the bundle it never named stays",
		).toEqual([stray, "s-stray.done.json"].sort());
	});
});

describe("what a carry says of what it took", () => {
	it("names only the refused among the trees a carry not whole kept here", () => {
		const kept = new CarryNotWhole([
			{
				kind: "skipped",
				path: "/home/dev/src/pin",
				why: "It is on no branch.",
			},
			{ kind: "refused", path: "/home/dev/src/app", why: "It has no origin." },
		]);

		expect(kept.message).toBe(
			"a tree can't go, so nothing was carried:\n/home/dev/src/app: It has no origin.",
		);
	});

	it("names no notes in its done file where its quest remembers none", async () => {
		const { home, into } = await homeWithTree();

		const carried = await carryAway({
			exec,
			into,
			home,
			quest: QUEST,
			session: { id: "s-notes", cwd: home },
			trees: [],
			notes: [],
		});

		expect(
			Object.keys(JSON.parse(readFileSync(carried.file, "utf8"))),
		).not.toContain("notes");
	});
});
