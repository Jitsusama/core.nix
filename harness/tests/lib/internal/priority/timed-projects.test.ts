/**
 * The projects whose runs are timed, as the queue is told them: which
 * commands may be such a run whatever the words, so a caller that
 * reads the config anew asks it for no other, and the words a session
 * carries in its queueing, by which a command the host's own process
 * reads for it is read too.
 */

import {
	mkdirSync,
	mkdtempSync,
	readdirSync,
	readFileSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { queueFolder } from "../../../../lib/internal/priority/folder.ts";
import { kindOf, mayBeTimed } from "../../../../lib/internal/priority/queue.ts";
import {
	queuedCommand,
	queueHeavyWork,
} from "../../../../lib/internal/priority/turn.ts";
import { ROOMY } from "./queue-folder.ts";

describe("a command that may be a timed project's run", () => {
	const home = "/home/someone";
	const there = { home, cwd: `${home}/src/tideline` };
	const tideline = { ...there, timedProjects: ["tideline"] };
	/** Whether the reading takes `command` as a timed run or a stamp there. */
	const isTimed = (command: string) =>
		["stamp", "timed-run"].includes(kindOf(command, tideline) ?? "");
	// Each as a shell takes it: a quote within the program's name, the
	// `$` of a `$'...'` with it, a shell's body whose words an escape
	// parts, and a quoted word that would part two steps unquoted
	// (council 000029, F5).
	const timed = [
		"npm test",
		"npm run test",
		"node tools/timed.mjs cold -- node bench.mjs",
		"cd x && npm test 2>&1 | tee out",
		"bash -c 'npm test'",
		"timeout 60 npm test",
		'"npm" test',
		"n'p'm test",
		"n$'p'm test",
		"np$''m run test",
		"node 'tools/timed.mjs' a -- true",
		"node tools/ti$'m'ed.mjs a -- true",
		"bash -c $'npm\\ttest'",
		"npm '|' test",
	];

	// The look is the reading itself with every folder a timed
	// project's, so each line is held to both: a spelling the reading
	// stops taking fails here as one the look passes over does.
	it.each(timed)(
		"is one the reading takes as a stamp or a timed run in its folder: %s",
		(command) => {
			expect({
				timed: isTimed(command),
				may: mayBeTimed(command),
				untold: kindOf(command, there),
			}).toEqual({ timed: true, may: true, untold: undefined });
		},
	);

	// A stamp known by its suite's file needs no word of the config, and
	// is one all the same: the look is no narrower than the reading.
	it("is a stamp by its suite's file, which the reading takes untold", () => {
		const suite = "node deploy/suite.mjs";

		expect([kindOf(suite, there), mayBeTimed(suite)]).toEqual(["stamp", true]);
	});

	// What reads a command step by step takes a shell's body as a timed
	// run though a build stands beside it, where the reading of the
	// whole command stops at the build: the look reads on, or such a
	// reader would be handed no words (council 000032, F36).
	it.each([
		"bash -c 'node tools/timed.mjs boot -- true' && cargo build",
		"cargo build; bash -c 'npm test'",
		"bash -c 'cargo build'; bash -c 'node tools/timed.mjs a -- true'",
		"cargo build && bash -c \"bash -c 'npm test'\"",
	])(
		"is one in a shell's body though the command is a build as a whole: %s",
		(command) => {
			expect({
				whole: kindOf(command, tideline),
				may: mayBeTimed(command),
			}).toEqual({ whole: "build", may: true });
		},
	);

	// Nearly every command is none, and nothing is read for it.
	it.each([
		"pnpm test",
		"ls tools",
		"cat timed.mjs",
		"npm testing",
		"nix build .#x",
		"echo 'npm test'",
		"cargo build && echo 'node tools/timed.mjs a -- true'",
		"",
	])(
		"is not one that runs neither npm's test nor the timing wrapper: %s",
		(command) => {
			expect({
				may: mayBeTimed(command),
				timed: isTimed(command),
			}).toEqual({ may: false, timed: false });
		},
	);
});

// The words are the config's now, so what a word takes in is pinned
// (council 000029, F16): a folder is the project's where any one part
// of its path holds the word, as its checkout, a tree of it and a
// folder within either do, and a word is read as written, never as a
// pattern.
describe("a timed project's folder, by a word its name holds", () => {
	const stampIn = (cwd: string, word = "tideline") =>
		kindOf("npm test", { home: "/home/someone", cwd, timedProjects: [word] });

	it.each([
		["its checkout", "/src/tideline"],
		["a folder within it", "/src/tideline/tools/deep"],
		["a tree of it, named with more", "/trees/worktree-tideline-fix-410"],
		["a folder within a folder so named", "/home/tideline-builds/other"],
	])("is %s", (_what, cwd) => {
		expect(stampIn(cwd)).toBe("stamp");
	});

	it.each([
		["a folder of another name", "/src/shoal"],
		["one whose name the word spans two parts of", "/src/tide/line"],
		// A word is read as written, its case with it (council 000032,
		// F46): `quest config` shows the words, to be set as the folder is.
		["one whose name holds the word in another case", "/src/Tideline"],
		["no folder at all", ""],
	])("is not %s", (_what, cwd) => {
		expect(stampIn(cwd)).toBeUndefined();
	});

	it("takes a word's dot as a dot", () => {
		expect([
			stampIn("/src/tide.line", "tide.line"),
			stampIn("/src/tideXline", "tide.line"),
		]).toEqual(["stamp", undefined]);
	});
});

describe("the timed projects a session's queueing tells", () => {
	let root: string;
	let dir: string;
	let undo: (() => void) | undefined;

	beforeEach(() => {
		root = mkdtempSync(join(tmpdir(), "timed-projects-"));
		dir = join(root, "jobs");
		mkdirSync(dir);
		writeFileSync(join(dir, "queue.json"), "{}\n");
	});
	afterEach(() => {
		undo?.();
		undo = undefined;
		rmSync(root, { recursive: true, force: true });
	});

	/** Keeps a queue for a session told the timed projects `told` names. */
	const queueing = (told?: () => readonly string[]) => {
		undo?.();
		undo = queueHeavyWork({
			folder: queueFolder(dir, {
				isRunning: () => true,
				cgroupOf: () => undefined,
			}),
			session: "session-a",
			room: () => ROOMY,
			cgroupFor: () => undefined,
			...(told ? { timedProjects: told } : {}),
		});
	};

	/** The jobs asked a turn for so far. */
	const asked = (): { kind: string; what: string }[] =>
		readdirSync(dir)
			.filter((name) => name.endsWith(".job"))
			.map((name) => JSON.parse(readFileSync(join(dir, name), "utf8")));

	/** The kinds of work asked a turn for so far, in order of name. */
	const kindsAsked = () =>
		asked()
			.map(({ kind }) => kind)
			.sort();

	// The job's name is what its memory and its length are kept by, so
	// a timed run named by the `cd` before it shares them with every
	// other command that opens so (council 000029, F1).
	it("name a timed run by its own step, which only they tell from the step before it", () => {
		const wrapper = "node /src/tideline/tools/timed.mjs cold -- true";
		queueing(() => ["tideline"]);

		queuedCommand(`cd /src && ${wrapper}`, root);

		expect(asked()).toMatchObject([{ kind: "timed-run", what: wrapper }]);
	});

	// A build of checks that may run a VM is asked what it will build
	// where it is the command's one heavy step. A timed run in a shell's body behind it
	// is a second, which the whole command's kind doesn't show: only
	// the words handed on with the command do (council 000032, F45).
	it("ask no plan of a build with a timed run in a shell's body beside it", () => {
		const command =
			"nix build .#checks.x86_64-linux.vm-a && bash -c 'node /src/tideline/tools/timed.mjs cold -- true'";
		/** Whether the lines put before the command ask Nix its plan. */
		const plansOnceTold = (told: string) => {
			queueing(() => [told]);
			return queuedCommand(command, root).includes("nix build --dry-run");
		};

		expect({
			toldAnother: plansOnceTold("shoal"),
			told: plansOnceTold("tideline"),
			kinds: kindsAsked(),
		}).toEqual({
			toldAnother: true,
			told: false,
			kinds: ["vm-check", "vm-check"],
		});
	});

	// This runs in the host's own process for a session's command, where
	// a reading left to find the words itself would find none and time
	// nothing, unsaid: so they are the session's, handed on with the
	// command.
	it("are the words a command read for the session is read by, at each command", () => {
		const tideline = join(root, "tideline");
		const both = () => {
			queuedCommand("npm test", tideline);
			queuedCommand("node tools/timed.mjs cold -- true", tideline);
		};

		queueing();
		both();
		const toldNone = kindsAsked();

		let told: readonly string[] = ["tideline"];
		queueing(() => told);
		both();
		const toldIt = kindsAsked();

		told = ["shoal"];
		both();

		expect({ toldNone, toldIt, toldAnotherSince: kindsAsked() }).toEqual({
			toldNone: [],
			toldIt: ["stamp", "timed-run"],
			toldAnotherSince: ["stamp", "timed-run"],
		});
	});
});
