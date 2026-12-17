/**
 * hgate-run.sh where the package is a folder of the repository it
 * clones, as the run is told by HGATE_PACKAGE: the install runs in
 * that folder, main's gate is laid from the folder's own scripts and
 * held to the folder its own word names, and the tree said and
 * recorded as judged is the folder's, which is what judged-main.sh
 * knows a main by where the gates read the package from one. The
 * stand-in gate reads a commit's `host` and `ends` from where it is
 * run, the clone's top, so the cases keep those there.
 */

import { mkdirSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { git } from "../support/git-fixture.ts";
// Imported only to be named, so `--changed` runs this file when the
// script it runs, its stand-in gate, or one of the three scripts of
// main's that a gate laid from a folder is told or read by name,
// changes alone.
import "../../scripts/gate-objects.sh";
import "../../scripts/hgate-run.sh";
import "../../scripts/judged-main.sh";
import "../../scripts/lent-check.sh";
import "./hgate-run-check.sh";
import { wordIn } from "./support/gate-folder.ts";
import { HARNESS } from "./support/gate-there.ts";
import {
	CHECK,
	endedAs,
	gateOf,
	type Kept,
	kept,
	keptGone,
	landed,
	ownFolder,
	pushed,
	ran,
	read,
	SLOW,
	told,
} from "./support/hgate-run.ts";

afterEach(keptGone);

/** The package's folder, two folders down so a path of parts is read. */
const PACKAGE = "pkg/inner";
const IN = { HGATE_PACKAGE: PACKAGE };
const NET = { ...IN, NET: "1", BRANCH: "main" };

/**
 * judged-main.sh's stand-in: its words, where it ran and the remote
 * said, for `move` whatever FAKE_JUDGED_DOES says happens meanwhile,
 * and for `read` the commit FAKE_JUDGED_NAMES says the ref names,
 * failing where it says none.
 */
const JUDGED =
	'#!/bin/sh\necho "$* in $(basename "$PWD") from $JUDGED_MAIN_REMOTE" >> "$FAKE_JUDGED"\n[ "$1" != move ] || [ -z "$FAKE_JUDGED_DOES" ] || sh -c "$FAKE_JUDGED_DOES"\n[ "$1" = read ] || exit "$FAKE_JUDGED_EXIT"\n[ -n "$FAKE_JUDGED_NAMES" ] || exit 1\necho "$FAKE_JUDGED_NAMES"\n';

/** What the stand-in for pnpm was told, or nothing where none ran. */
const installed = (on: Kept): string => read(join(on.bin, "pnpm-words"));

/** The gates' own word for the folder, as main's gate-objects.sh says it. */
const reading = (folder: string): string =>
	`# The gates' word.\nGATE_FOLDER=${folder}\n`;

/** A kept machine whose main holds the package, and its gate, in `folder`. */
const holding = (more: Record<string, string> = {}, folder = PACKAGE) =>
	kept({
		[`${folder}/scripts/lent-check.sh`]: CHECK,
		[`${folder}/scripts/judged-main.sh`]: JUDGED,
		[`${folder}/scripts/gate-objects.sh`]: reading(folder),
		[`${folder}/package.json`]: "{}\n",
		"beside.txt": "outside the package\n",
		host: "unowed\n",
		...more,
	});

/**
 * The folder the gates of this repository read the package from, which
 * the run's own word for it, told none, has to be: the run is held to
 * the gates' word, and reads its own from no file of theirs.
 */
const OWN = wordIn();

/**
 * A run told neither an origin nor a folder, under git's own settings
 * that send the address the gates name the harness by to `on`'s origin
 * and let git speak to files alone: such a run shows which repository
 * it reads, and one that reads another is refused by git at once
 * rather than sent to the network.
 */
const untold = (on: Kept): NodeJS.ProcessEnv => ({
	GIT_CONFIG_COUNT: "1",
	GIT_CONFIG_KEY_0: `url.file://${on.bare}.insteadOf`,
	GIT_CONFIG_VALUE_0: HARNESS,
	GIT_CONFIG_NOSYSTEM: "1",
	GIT_ALLOW_PROTOCOL: "file",
	GIT_TERMINAL_PROMPT: "0",
	HGATE_ORIGIN: undefined,
	HGATE_PACKAGE: undefined,
});

/** A gate that says what was laid beside it and above it, and passes. */
const LISTS =
	'#!/bin/sh\nls "$(dirname "$0")" > "$FAKE_LAID"\nls "$(dirname "$0")/.." >> "$FAKE_LAID"\nexit 0\n';

/**
 * A commit on `on`'s origin, off main, that holds something other than
 * a folder where the package is: what `put` leaves there once the
 * folder is out of the index and off the disk.
 */
async function swapped(
	on: Kept,
	put: (at: string) => Promise<void> | void,
): Promise<string> {
	await git(on.checkout, "checkout", "-q", "-B", "work");
	await git(on.checkout, "rm", "-r", "-q", PACKAGE);
	rmSync(join(on.checkout, PACKAGE), { recursive: true, force: true });
	mkdirSync(dirname(join(on.checkout, PACKAGE)), { recursive: true });
	await put(join(on.checkout, PACKAGE));
	await git(on.checkout, "commit", "-q", "-m", "no folder there");
	await git(on.checkout, "push", "-q", "origin", "work");
	return git(on.checkout, "rev-parse", "HEAD");
}

describe("hgate-run.sh told the package is a folder", SLOW, () => {
	it.each([PACKAGE, "pkg"])(
		"installs in the folder %j and judges the head with the gate main holds there",
		async (folder) => {
			const on = await holding({}, folder);
			const main = await git(on.checkout, "rev-parse", "HEAD");
			const sha = await pushed(on, { [`${folder}/change.txt`]: "a change\n" });
			const tree = await git(on.checkout, "rev-parse", `HEAD:${folder}`);
			const where = join(ownFolder("where"), "installed");

			const { code, result, lines } = await ran(on, sha, {
				HGATE_PACKAGE: folder,
				FAKE_INSTALL_DOES: `pwd > ${where}`,
			});

			expect(code).toBe(0);
			expect(read(where).trim()).toBe(join(on.run, "work", folder));
			expect(result).toContain(
				`lent-check-gate: main's gate judged ${sha} against ${main}, `,
			);
			expect(result).toContain(`judged: record ${tree} rc=0\n`);
			expect(lines.at(-1)).toMatch(endedAs(0));
		},
	);

	it("clones the core repository and judges its harness folder, told neither", async () => {
		const on = await holding({}, OWN);
		const sha = await pushed(on, { [`${OWN}/change.txt`]: "a change\n" });
		const tree = await git(on.checkout, "rev-parse", `HEAD:${OWN}`);

		const { code, result } = await ran(on, sha, untold(on));

		expect(code).toBe(0);
		expect(result).toContain(`judged: record ${tree} rc=0\n`);
		expect(told(on)[0]).toBe(`move in work from ${HARNESS}`);
	});

	it("ends 96 saying it was told no folder where the head holds none by the run's own name for it", async () => {
		const on = await kept();
		const sha = await pushed(on);

		const { code, result } = await ran(on, sha, { HGATE_PACKAGE: undefined });

		expect(code).toBe(96);
		expect(result).toContain(
			`stopped: the head holds no folder ${OWN}, where the package is for a run told no HGATE_PACKAGE (an empty one names the top). A branch cut before the package came there is rebased on main. `,
		);
	});

	it("ends 96 saying it was told no folder where main's gate reads another than the run's own", async () => {
		const on = await holding(
			{ [`${OWN}/scripts/gate-objects.sh`]: reading(PACKAGE) },
			OWN,
		);
		const sha = await pushed(on, { [`${OWN}/change.txt`]: "a change\n" });

		const { code, result } = await ran(on, sha, { HGATE_PACKAGE: undefined });

		expect(code).toBe(96);
		expect(result).toContain(
			`stopped: main's gate reads the package from '${PACKAGE}' (GATE_FOLDER in its gate-objects.sh), and the run was told no HGATE_PACKAGE, which means '${OWN}' (an empty one names the top)\n`,
		);
	});

	it("judges with main's gate where the head brings another in the folder", async () => {
		const on = await holding();
		const sha = await pushed(on, {
			[`${PACKAGE}/scripts/lent-check.sh`]: gateOf("the head's"),
		});

		const { code, result } = await ran(on, sha, IN);

		expect(code).toBe(0);
		expect(result).toContain(`lent-check-gate: main's gate judged ${sha}`);
		expect(result).not.toContain("the head's gate judged");
	});

	it("lays the folder's scripts alone as the gate, where a top's would lie", async () => {
		const on = await holding({
			[`${PACKAGE}/scripts/lent-check.sh`]: LISTS,
			"scripts/outside.sh": "#!/bin/sh\n",
		});
		const sha = await pushed(on);
		const laid = join(ownFolder("laid"), "names");

		await ran(on, sha, { ...IN, FAKE_LAID: laid });

		expect(read(laid).trimEnd().split("\n")).toEqual([
			"gate-objects.sh",
			"judged-main.sh",
			"lent-check.sh",
			"scripts",
		]);
	});

	it("says and records the folder's tree as the tree judged", async () => {
		const on = await holding();
		const sha = await pushed(on, { [`${PACKAGE}/change.txt`]: "a change\n" });
		const tree = await git(on.checkout, "rev-parse", `HEAD:${PACKAGE}`);
		const whole = await git(on.checkout, "rev-parse", "HEAD^{tree}");
		const from = `file://${on.bare}`;

		const { code, result } = await ran(on, sha, IN);

		expect(code).toBe(0);
		expect(result).toContain(`\ntree ${tree} main `);
		expect(result).toContain(
			`\npackage ${PACKAGE}, whose tree that is, in the commit's whole tree ${whole}\n`,
		);
		expect(told(on)).toEqual([
			`move in work from ${from}`,
			`record ${tree} in work from ${from}`,
			`move in work from ${from}`,
		]);
	});

	it("ends 96 where the head holds no such folder", async () => {
		const on = await kept();
		const sha = await pushed(on);

		const { code, result, lines } = await ran(on, sha, IN);

		expect(code).toBe(96);
		expect(result).toContain(
			`stopped: the head holds no folder ${PACKAGE}, where the run was told the package is. `,
		);
		expect(installed(on), "nothing was installed").toBe("");
		expect(lines.at(-1)).toMatch(endedAs(96));
	});

	it("takes a submodule's entry at the folder for no folder, though its id names main's own folder tree", async () => {
		const on = await holding();
		const tree = await git(on.checkout, "rev-parse", `HEAD:${PACKAGE}`);
		const sha = await swapped(on, async () => {
			await git(
				on.checkout,
				"update-index",
				"--add",
				"--cacheinfo",
				`160000,${tree},${PACKAGE}`,
			);
		});

		const { code, result } = await ran(on, sha, IN);

		expect(code).toBe(96);
		expect(result).toContain(`stopped: the head holds no folder ${PACKAGE}, `);
		expect(read(join(on.bin, "pnpm-words")), "nothing was installed").toBe("");
	});

	it.each([
		["a link", (at: string) => symlinkSync(".", at)],
		["a file", (at: string) => writeFileSync(at, "no folder\n")],
	])("takes %s at the folder for no folder", async (_what, put) => {
		const on = await holding();
		const sha = await swapped(on, async (at) => {
			put(at);
			await git(on.checkout, "add", PACKAGE);
		});

		const { code, result } = await ran(on, sha, IN);

		expect(code).toBe(96);
		expect(result).toContain(`stopped: the head holds no folder ${PACKAGE}, `);
	});

	it("ends 96 where main holds its gate at the top and none in the folder", async () => {
		const on = await kept({
			"scripts/lent-check.sh": CHECK,
			[`${PACKAGE}/package.json`]: "{}\n",
			host: "unowed\n",
		});
		const sha = await pushed(on);

		const { code, result } = await ran(on, sha, IN);

		expect(code).toBe(96);
		expect(result).toContain(
			`holds no gate to judge with in its folder ${PACKAGE}\n`,
		);
	});

	it("ends 96 where main's gate reads the package from another folder than the run was told", async () => {
		const on = await holding({
			[`${PACKAGE}/scripts/gate-objects.sh`]: reading("pkg/other"),
		});
		const sha = await pushed(on);

		const { code, result } = await ran(on, sha, IN);

		expect(code).toBe(96);
		expect(result).toContain(
			`stopped: main's gate reads the package from 'pkg/other' (GATE_FOLDER in its gate-objects.sh), and the run was told '${PACKAGE}' (HGATE_PACKAGE)\n`,
		);
		expect(result).not.toContain("part check");
		expect(told(on)).toEqual([]);
		expect(installed(on), "nothing was installed").toBe("");
	});

	it("ends 96 where main's gate in the folder reads the package from the top", async () => {
		const on = await holding({
			[`${PACKAGE}/scripts/gate-objects.sh`]: reading(""),
		});
		const sha = await pushed(on);

		const { code, result } = await ran(on, sha, IN);

		expect(code).toBe(96);
		expect(result).toContain(
			`stopped: main's gate reads the package from '' (GATE_FOLDER in its gate-objects.sh), and the run was told '${PACKAGE}' (HGATE_PACKAGE)\n`,
		);
	});

	it("judges as ever where the run is told the top and main's gate reads the package from there", async () => {
		const on = await kept({
			"scripts/lent-check.sh": CHECK,
			"scripts/gate-objects.sh": reading(""),
			host: "unowed\n",
		});
		const sha = await pushed(on);

		const { code, lines } = await ran(on, sha);

		expect(code).toBe(0);
		expect(lines.at(-1)).toMatch(endedAs(0));
	});

	it("ends 96 before any install where the run is told the top and main holds its gate in a folder alone", async () => {
		const on = await holding();
		const sha = await pushed(on);

		const { code, result } = await ran(on, sha);

		expect(code).toBe(96);
		expect(result).toContain("holds no gate to judge with\n");
		expect(installed(on), "nothing was installed").toBe("");
	});

	it("ends 96 where main's gate reads the package from a folder and the run was told the top", async () => {
		const on = await kept({
			"scripts/lent-check.sh": CHECK,
			"scripts/gate-objects.sh": reading(PACKAGE),
			host: "unowed\n",
		});
		const sha = await pushed(on);

		const { code, result } = await ran(on, sha);

		expect(code).toBe(96);
		expect(result).toContain(
			`stopped: main's gate reads the package from '${PACKAGE}' (GATE_FOLDER in its gate-objects.sh), and the run was told '' (HGATE_PACKAGE)\n`,
		);
		expect(result).not.toContain("part check");
	});

	it("ends 96 where main's gate in the folder holds no word for one", async () => {
		const on = await kept({
			[`${PACKAGE}/scripts/lent-check.sh`]: CHECK,
			[`${PACKAGE}/package.json`]: "{}\n",
			host: "unowed\n",
		});
		const sha = await pushed(on);

		const { code, result } = await ran(on, sha, IN);

		expect(code).toBe(96);
		expect(result).toContain(
			`holds no gate-objects.sh among its gate's scripts, so its gate reads no folder, and the run was told the package is in ${PACKAGE} (HGATE_PACKAGE)\n`,
		);
		expect(result).not.toContain("part check");
	});

	it.each([
		"/pkg",
		"pkg/",
		"pkg//inner",
		"../pkg",
		"pkg/../inner",
		"./pkg",
		"-pkg",
		"pkg inner",
	])(
		"refuses a package's folder said as %j, and judges nothing",
		async (said) => {
			const on = await holding();
			const sha = await pushed(on);
			mkdirSync(join(on.run, "out"), { recursive: true });
			writeFileSync(join(on.run, "out", "result.txt"), "an earlier run's\n");

			const { code, err, result } = await ran(on, sha, { HGATE_PACKAGE: said });

			expect(code).toBe(99);
			expect(err).toContain(`HGATE_PACKAGE is '${said}'`);
			expect(result, "no earlier result is left to be read").toBe("");
			expect(installed(on), "nothing was installed").toBe("");
		},
	);
});

describe("hgate-run.sh as a net, told the package is a folder", SLOW, () => {
	it("judges a landing that moved the folder against the main before it", async () => {
		const on = await holding();
		const before = await git(on.checkout, "rev-parse", "HEAD");
		const sha = await landed(on, { [`${PACKAGE}/change.txt`]: "a change\n" });
		const tree = await git(on.checkout, "rev-parse", `HEAD:${PACKAGE}`);

		const { code, result } = await ran(on, sha, NET);

		expect(code).toBe(0);
		expect(result).toContain(
			`net: main ${sha} judged against the main before it, ${before}\n`,
		);
		expect(result).toContain(`judged: record ${tree} rc=0\n`);
	});

	/** The mains a net of an unmoved landing is asked among. */
	interface Mains {
		/** The main before the folder last moved, and its tree there. */
		readonly first: string;
		readonly firstTree: string;
		/** The main that last moved the folder. */
		readonly mover: string;
		/** The landing that moved nothing there, and the folder's tree in it. */
		readonly sha: string;
		readonly tree: string;
		/** A commit off main, cut from the main before the folder last moved. */
		readonly aside: string;
		/** A commit off main that holds the same tree there. */
		readonly stray: string;
		/** A main past the landing that moved nothing there either. */
		readonly past: string;
		/** A main past both that moved the folder, and its tree there. */
		readonly moverPast: string;
		readonly moverPastTree: string;
	}

	async function mains(on: Kept): Promise<Mains> {
		const inFolder = (at: string) =>
			git(on.checkout, "rev-parse", `${at}:${PACKAGE}`);
		const first = await git(on.checkout, "rev-parse", "HEAD");
		const aside = await pushed(on, { "beside.txt": "aside\n" }, "aside");
		await git(on.checkout, "checkout", "-q", "--detach", first);
		const mover = await landed(on, {
			[`${PACKAGE}/change.txt`]: "a change\n",
		});
		const sha = await landed(on, { "beside.txt": "moved\n" });
		const stray = await pushed(on, { "beside.txt": "off main\n" });
		await git(on.checkout, "checkout", "-q", "--detach", sha);
		const past = await landed(on, { "beside.txt": "moved again\n" });
		const moverPast = await landed(on, {
			[`${PACKAGE}/change.txt`]: "another change\n",
		});
		// Main's tip is a mover past them all, so a ref past the landing
		// has a main ahead of it that the landing's own parents lack.
		await landed(on, { [`${PACKAGE}/change.txt`]: "a last change\n" });
		return {
			first,
			firstTree: await inFolder(first),
			mover,
			sha,
			tree: await inFolder(sha),
			aside,
			stray,
			past,
			moverPast,
			moverPastTree: await inFolder(moverPast),
		};
	}

	it.each([
		["that main", (at: Mains) => at.sha],
		["a main past it that moved nothing there either", (at: Mains) => at.past],
		["the main before it, which left the tree there", (at: Mains) => at.mover],
	])(
		"ends 0, installing, judging and recording nothing, where the landing moved nothing under the folder and the judged ref names %s",
		async (_which, names) => {
			const on = await holding();
			const at = await mains(on);
			const from = `file://${on.bare}`;

			const { code, result, lines } = await ran(on, at.sha, {
				...NET,
				FAKE_JUDGED_NAMES: names(at),
			});

			expect(code).toBe(0);
			expect(result).toContain(
				`net: main ${at.sha} moved nothing under ${PACKAGE}, and the judged ref names ${names(at)}, which holds the same tree there, ${at.tree}, so nothing new was judged\n`,
			);
			expect(result).toContain(
				`part install skipped: the landing moved nothing under ${PACKAGE}\n`,
			);
			expect(installed(on), "nothing was installed").toBe("");
			expect(result).not.toContain("part check");
			expect(told(on)).toEqual([
				`move in work from ${from}`,
				`read in work from ${from}`,
			]);
			expect(lines.at(-1)).toMatch(endedAs(0));
		},
	);

	it("reads main again where the judged ref names a landing made since the clone", async () => {
		const on = await holding();
		const sha = await landed(on, { "beside.txt": "moved\n" });
		writeFileSync(join(on.checkout, "beside.txt"), "moved since the clone\n");
		await git(on.checkout, "commit", "-q", "-a", "-m", "a later landing");
		const later = await git(on.checkout, "rev-parse", "HEAD");

		const { code, result } = await ran(on, sha, {
			...NET,
			FAKE_JUDGED_NAMES: later,
			FAKE_JUDGED_DOES: `git -C '${on.checkout}' push -q origin HEAD:main`,
		});

		expect(code).toBe(0);
		expect(result).toContain(
			`the judged ref names ${later}, which holds the same tree there, `,
		);
	});

	/** What a net that ends 96 says of the main that last moved the folder. */
	const askMover = (at: Mains): string =>
		`The main that last moved the folder is ${at.mover}: where its net is running still, ask this one again once it has ended, and otherwise its net is the one to ask`;

	/** What it says of `next`, the first mover ahead of a ref behind it. */
	const askNext = (next: string): string =>
		`The first main ahead of the ref that moved the folder is ${next}: where its net is running still, ask this one again once it has ended, and otherwise its net is the one to ask; out/judged.log says what this run's move did with the ref`;

	it("ends 96 naming the first mover ahead of the ref, not the main next ahead of it, where that one moved nothing under the folder", async () => {
		const on = await holding();
		const behind = await landed(on, { [`${PACKAGE}/early.txt`]: "early\n" });
		const idle = await landed(on, { "beside.txt": "idle\n" });
		const at = await mains(on);

		const { code, result } = await ran(on, at.sha, {
			...NET,
			FAKE_JUDGED_NAMES: behind,
		});

		expect(code).toBe(96);
		expect(result).toContain(
			`not this main's ${at.tree}. ${askNext(at.mover)}\n`,
		);
		expect(result, "the main that moved nothing there").not.toContain(idle);
	});

	it("ends 96 naming the first mover ahead of the ref, not the folder's last mover, where the ref is held behind both", async () => {
		const on = await holding();
		const behind = await git(on.checkout, "rev-parse", "HEAD");
		const next = await landed(on, { [`${PACKAGE}/early.txt`]: "early\n" });
		const at = await mains(on);

		const { code, result } = await ran(on, at.sha, {
			...NET,
			FAKE_JUDGED_NAMES: behind,
		});

		expect(code).toBe(96);
		expect(at.mover, "the last mover is a later main").not.toBe(next);
		expect(result).toContain(`not this main's ${at.tree}. ${askNext(next)}\n`);
		expect(result).not.toContain("The main that last moved the folder");
	});

	it.each([
		[
			"no main",
			(_at: Mains) => "",
			(_at: Mains) =>
				"no main, or couldn't be read (out/judged.log says which)",
			askMover,
		],
		[
			"the main before the folder last moved",
			(at: Mains) => at.first,
			(at: Mains) =>
				`${at.first}, which holds ${at.firstTree} there, not this main's ${at.tree}`,
			(at: Mains) => askNext(at.mover),
		],
		[
			"a main past it that moved the folder",
			(at: Mains) => at.moverPast,
			(at: Mains) =>
				`${at.moverPast}, which holds ${at.moverPastTree} there, not this main's ${at.tree}`,
			askMover,
		],
		[
			"a commit off main's landings that holds the same tree there",
			(at: Mains) => at.stray,
			(at: Mains) => `${at.stray}, which isn't among main's first parents`,
			askMover,
		],
		[
			"a commit off main's landings cut before the folder last moved",
			(at: Mains) => at.aside,
			(at: Mains) => `${at.aside}, which isn't among main's first parents`,
			askMover,
		],
	])(
		"ends 96, naming the main whose net to ask, where the landing moved nothing under the folder and the judged ref names %s",
		async (_which, names, said, ask) => {
			const on = await holding();
			const at = await mains(on);

			const { code, result, lines } = await ran(on, at.sha, {
				...NET,
				FAKE_JUDGED_NAMES: names(at),
			});

			expect(code).toBe(96);
			expect(result).toContain(
				`stopped: main ${at.sha} moved nothing under ${PACKAGE}, so it has no package of its own to judge, and the judged ref names ${said(at)}. ${ask(at)}\n`,
			);
			expect(result).not.toContain("part check");
			expect(result).not.toContain("judged: record");
			expect(lines.at(-1)).toMatch(endedAs(96));
		},
	);

	// What the folder holds was judged at the main the ref named, so the
	// tree is recorded since it and the ref can step to this main.
	it("ends 0, judging nothing and recording the tree since the judged main, where a net told SINCE_JUDGED finds the folder as that main left it", async () => {
		const on = await holding();
		const at = await mains(on);
		const from = `file://${on.bare}`;

		const { code, result, lines } = await ran(on, at.past, {
			...NET,
			SINCE_JUDGED: "1",
			FAKE_JUDGED_NAMES: at.mover,
		});

		expect(code).toBe(0);
		expect(result).toContain(
			`net: main ${at.past} holds under ${PACKAGE} the tree ${at.tree}, as ${at.mover} does, the main the judged ref named as the run began, so nothing new was judged\n`,
		);
		expect(installed(on), "nothing was installed").toBe("");
		expect(result).not.toContain("part check");
		expect(told(on)).toEqual([
			`read in work from ${from}`,
			`move in work from ${from}`,
			`record ${at.tree} ${at.mover} in work from ${from}`,
			`move in work from ${from}`,
		]);
		expect(lines.at(-1)).toMatch(endedAs(0));
	});

	it("ends 96, telling nobody to rebase, where the main it is asked of holds no such folder", async () => {
		const on = await kept();
		const sha = await landed(on);

		const { code, result } = await ran(on, sha, NET);

		expect(code).toBe(96);
		expect(result).toContain(
			`stopped: main ${sha} holds no folder ${PACKAGE}, where the run was told the package is, so there is no package of it to net. `,
		);
		expect(result).not.toContain("rebased");
	});

	it("ends 96 where the main before the landing held no such folder", async () => {
		const on = await kept();
		const before = await git(on.checkout, "rev-parse", "HEAD");
		const sha = await landed(on, {
			[`${PACKAGE}/scripts/lent-check.sh`]: CHECK,
			[`${PACKAGE}/package.json`]: "{}\n",
		});

		const { code, result } = await ran(on, sha, NET);

		expect(code).toBe(96);
		expect(result).toContain(
			`stopped: the main before it, ${before}, holds no folder ${PACKAGE}, so what the landing brought there can be judged against nothing\n`,
		);
	});
});
