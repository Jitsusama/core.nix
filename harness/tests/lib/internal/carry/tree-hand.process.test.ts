/**
 * The hand a carry starts for each tree it leaves a cloud room with,
 * as it is started: node running pi-carry as it stands, a process a
 * tree (lib/internal/carry/tree-hand.ts). What the hands carry is
 * what the carry itself packs; a tree whose settings name a program
 * is refused alone and the program never started; one given no word
 * a carry wrote packs nothing; and one told to stop stops its git
 * and takes away what it had made.
 */

import { type ChildProcess, spawn } from "node:child_process";
import {
	existsSync,
	mkdirSync,
	readdirSync,
	readFileSync,
	statSync,
	truncateSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { carryAway } from "../../../../lib/internal/carry/carry-away.ts";
import { ASKED_WRONGLY } from "../../../../lib/internal/carry/help.ts";
import { treeHands } from "../../../../lib/internal/carry/tree-hand.ts";
import {
	HANDS_FROM,
	type HandGiven,
} from "../../../../lib/internal/carry/trees-packed.ts";
import { PI_CARRY } from "../../../scripts/support/carry-machines.ts";
import { until } from "../../../support/until.ts";
import { QUEST, SESSION } from "./support/arriving.ts";
import {
	bareOrigin,
	cloneAt,
	commit,
	exec,
	folder,
	ranAsItself,
	removeAll,
	viewOf,
	worktreesOf,
} from "./support/machines.ts";
import { roomOf, TREES } from "./support/room.ts";

const made: string[] = [];
const running: ChildProcess[] = [];
afterEach(() => {
	for (const child of running.splice(0)) child.kill("SIGKILL");
	removeAll(made);
});

/** The name and the bytes of each file in `stage`, in order. */
function staged(stage: string): [string, number][] {
	return readdirSync(stage, { recursive: true, encoding: "utf8" })
		.sort()
		.map((name): [string, number] => [name, statSync(join(stage, name)).size])
		.filter(([name]) => name.endsWith(".bundle") || name.endsWith(".patch"));
}

/** A room and `count` clones of its origin where the work tool cuts trees, each with a commit no remote has. */
async function clonesOnRoom(count: number) {
	const origin = await bareOrigin(made);
	const room = await roomOf(made, origin);
	const trees: string[] = [];
	for (let at = 0; at < count; at++) {
		const tree = await cloneAt(origin, join(room.home, TREES, `app-${at}`));
		await viewOf(tree).run("checkout", "-q", "-b", `topic-${at}`);
		await commit(tree, "work.txt", `made in ${at}\n`);
		trees.push(tree);
	}
	return { room, trees };
}

/** Whether this machine says what its processes run, as Linux does. */
const SAYS_PROCESSES = existsSync("/proc/self/cmdline");

/** The words of each process this machine runs that name `path`; none where it doesn't say. */
function runningWith(path: string): string[] {
	if (!SAYS_PROCESSES) return [];
	return readdirSync("/proc")
		.filter((name) => /^\d+$/u.test(name))
		.flatMap((pid) => {
			try {
				return [readFileSync(join("/proc", pid, "cmdline"), "utf8")];
			} catch {
				// Ended since it was listed.
				return [];
			}
		})
		.filter((words) => words.includes(path));
}

describe("a tree packed by a process of its own", () => {
	it("goes as the carry itself packs it: the same done file, the same bundles and patches, a process each", async () => {
		const origin = await bareOrigin(made);
		const room = await roomOf(made, origin);
		const checkout = await cloneAt(origin, join(room.home, "src", "origin"));
		const { trees } = await worktreesOf(
			checkout,
			join(room.home, TREES),
			HANDS_FROM,
		);
		const carrying = (into: string) => ({
			exec,
			into,
			home: room.home,
			quest: QUEST,
			session: { id: SESSION, cwd: trees[0] ?? room.home },
			trees,
			room,
		});
		const itself = join(folder(made, "itself"), QUEST, "handover", "room");
		const byHands = join(folder(made, "hands"), QUEST, "handover", "room");
		const { outside, asItself } = ranAsItself();

		const alone = await carryAway(carrying(itself));
		// By the node and the script a session's own carry starts.
		const handed = await carryAway({
			...carrying(byHands),
			hands: treeHands(asItself),
		});

		expect(
			outside.filter((words) => words.includes(" packs-tree ")).length,
			"processes started, one a tree",
		).toBe(HANDS_FROM);
		expect(
			handed.trees.map((one) => [one.kind, one.path]),
			"each carried by its hand",
		).toEqual(trees.map((tree) => ["carried", tree]));
		expect(handed.handover.trees, "the trees its done file names").toEqual(
			alone.handover.trees,
		);
		expect(staged(byHands), "the files staged").toEqual(staged(itself));
		expect(staged(byHands).length, "bundles and patches staged").toBe(
			2 * HANDS_FROM,
		);
	}, 120_000);

	// What a hand must not lose: its git is run outside every fence, on
	// a tree whose settings a fenced command writes.
	it("leaves alone a tree whose settings name a program, never starting it, and carries the others", async () => {
		const { room, trees } = await clonesOnRoom(HANDS_FROM);
		const theirs = trees[1] ?? "";
		const ran = folder(made, "ran");
		const mark = join(ran, "mark");
		const program = join(ran, "program.sh");
		writeFileSync(program, `#!/bin/sh\necho ran >> '${mark}'\ncat\n`, {
			mode: 0o755,
		});
		await viewOf(theirs).run("config", "filter.theirs.clean", program);
		writeFileSync(join(theirs, ".gitattributes"), "* filter=theirs\n");
		writeFileSync(join(theirs, "README.md"), "changed, never committed\n");
		const into = join(folder(made, "scratch"), QUEST, "handover", "room");

		const away = await carryAway({
			exec,
			into,
			home: room.home,
			quest: QUEST,
			session: { id: SESSION, cwd: room.home },
			trees,
			room,
			hands: treeHands(exec),
		});

		expect(away.trees.map((one) => [one.kind, one.path])).toEqual(
			trees.map((tree) => [tree === theirs ? "refused" : "carried", tree]),
		);
		const refused = away.trees.find((one) => one.path === theirs);
		expect(refused?.kind === "refused" ? refused.why : "").toMatch(
			/name a program for filter\.theirs\.clean.+ So it wasn't read whole, nothing of it is carried, and it stays here\.$/u,
		);
		expect(existsSync(mark), "the program ran").toBe(false);
	}, 120_000);

	it("packs nothing and ends as asked wrongly where its word is none a carry wrote", async () => {
		const given: HandGiven = {
			path: "/trees/app",
			into: "/stage",
			home: "/home/worker",
			owner: SESSION,
			room: { trees: "/trees" },
		};
		const { room, ...roomless } = given;
		const asked = [
			["x"],
			[JSON.stringify(roomless)],
			[JSON.stringify({ ...given, into: 1 })],
			[JSON.stringify(given), "more"],
			[],
		];

		for (const words of asked) {
			const ran = await exec("node", [PI_CARRY, "packs-tree", ...words]);
			expect([ran.code, ran.stdout], `for ${words.join(" ")}`).toEqual([
				ASKED_WRONGLY,
				"",
			]);
			expect(ran.stderr).toContain(
				"packs-tree takes the one word its carry wrote for it",
			);
		}
		expect(room, "the room left out of one").toEqual({ trees: "/trees" });
	}, 120_000);

	// Each git a hand starts leads a group of its own, which the signal
	// its carry stops the hand with never reaches.
	it("stops its git and takes away its copy of the index where it is told to stop", async () => {
		const { room, trees } = await clonesOnRoom(1);
		const tree = trees[0] ?? "";
		// Never added, and long to hash: its git is at work when told.
		writeFileSync(join(tree, "large.bin"), "");
		truncateSync(join(tree, "large.bin"), 3 * 1024 ** 3);
		const temporary = folder(made, "temporary");
		const into = join(folder(made, "scratch"), QUEST, "handover", "room");
		mkdirSync(into, { recursive: true });
		const given: HandGiven = {
			path: tree,
			into,
			home: room.home,
			owner: SESSION,
			room,
		};
		const copies = () =>
			readdirSync(temporary).filter((name) =>
				name.startsWith("pi-carry-index-"),
			);
		const hand = spawn(
			"node",
			[PI_CARRY, "packs-tree", JSON.stringify(given)],
			{
				env: { ...process.env, TMPDIR: temporary },
				stdio: ["ignore", "pipe", "pipe"],
			},
		);
		running.push(hand);
		let said = "";
		hand.stdout?.on("data", (chunk: Buffer) => {
			said += chunk.toString();
		});
		const ended = new Promise<[number | null, string | null]>((done) =>
			hand.once("exit", (code, signal) => done([code, signal])),
		);

		await until(
			"its git is adding the tree's files to a copy of its index",
			() =>
				copies().length > 0 &&
				(!SAYS_PROCESSES ||
					runningWith(tree).some((words) => words.includes("\0add\0"))),
			60_000,
		);
		hand.kill("SIGTERM");

		expect(await ended, "how it ended").toEqual([1, null]);
		expect(said, "what it said of the tree").toBe("");
		expect(copies(), "copies of the index left").toEqual([]);
		await until(
			"no git of it is left running",
			() => runningWith(tree).length === 0,
			10_000,
		);
	}, 120_000);
});
