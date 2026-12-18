/**
 * The pass the last gate writes where the package is a folder of
 * origin's repository (gate_passed in gate-objects.sh): host-gate.sh,
 * run alone with stand-ins on a cloud machine, handed a folder for the
 * pass and what the whole gate began at, as merge-gate.sh hands them
 * down. Each case runs twice, as gate-here-folder.test.ts's do: with
 * the folder the scripts name, and with that folder one folder down.
 * The gates whole, from merge-gate.sh on, are
 * merge-gate-folder.test.ts's.
 *
 * Long because every case drives the one gate through the same room,
 * packaged main and heads cut beside it, and a second file would have
 * to copy them and keep them in step.
 */

import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { folder, removeAll } from "../lib/internal/carry/support/machines.ts";
import { git } from "../support/git-fixture.ts";
// Imported only to be named, so `--changed` runs this file when a script
// it runs changes alone; it runs copies of them, made below.
import "../../scripts/gate-objects.sh";
import "../../scripts/host-gate.sh";
import "../../scripts/lent-check-gate.sh";
// The check a gate runs on a cloud machine is the commit's own, which
// each case commits a stand-in for.
import "../../scripts/lent-check-run.sh";
import { folderPackage } from "./support/folder-package.ts";
import { folderRead } from "./support/gate-folder.ts";
import { answer, type Machine, machine as room } from "./support/room-gates.ts";

const made: string[] = [];
afterEach(() => {
	removeAll(made);
});

/** A cloud machine for one case, which goes when the case ends. */
const machine = (): Promise<Machine> => room(made);

/** The pass's cases, with the package kept in the folder `PKG`. */
function folderPass(PKG: string): void {
	const {
		store,
		gatesReading,
		committed,
		packaged,
		landed,
		moved,
		judgedAs,
		madeByAGate,
	} = folderPackage(made, PKG);

	/**
	 * What the gate before this one made to judge `sha`: main's
	 * package, the commit of a gate's making that is neither the
	 * head's nor the one the two were cut from, and the head's.
	 */
	async function begun(
		on: Machine,
		lent: string,
		sha: string,
	): Promise<{ main: string; head: string }> {
		const answered = await answer(on, lent, sha);
		expect(answered.code, answered.said).toBe(0);
		const { head, base } = judgedAs(answered.said, sha);
		const mains = (await madeByAGate(on)).filter(
			(commit) => commit !== head && commit !== base,
		);
		expect(mains, "main's package, as a gate made it").toHaveLength(1);
		return { main: mains[0] ?? "", head };
	}

	/** Main's package as the gate before this one made it, to judge `sha` beside. */
	async function began(
		on: Machine,
		lent: string,
		sha: string,
	): Promise<string> {
		return (await begun(on, lent, sha)).main;
	}

	/** Lands `file` on origin's main, leaving the branch `work` as it was. */
	async function mainMoves(
		on: Machine,
		file: string,
		text = "main's, since\n",
	): Promise<string> {
		await git(on.checkout, "checkout", "-q", "-B", "main", "origin/main");
		mkdirSync(dirname(join(on.checkout, file)), { recursive: true });
		writeFileSync(join(on.checkout, file), text);
		await git(on.checkout, "add", file);
		await landed(on, "main moves");
		return git(on.checkout, "rev-parse", "origin/main");
	}

	/** Where main keeps its list of the files that decide what a lane runs. */
	const LIST = "scripts/lanes-decided-by-main.txt";

	/** Where it keeps its list of what its gate judges by main's own copy. */
	const JUDGES = "scripts/judged-by-main.txt";

	/**
	 * Both lists on main, as `packaged` takes them: every script of
	 * the package is a judge, and those under scripts/lanes decide
	 * what a lane runs.
	 */
	const LISTED = {
		[LIST]: `# What decides a lane's run.\n\n  ${PKG}/scripts/lanes/**\n`,
		[JUDGES]: `# What main's gate judges by its own copy.\n\n  ${PKG}/scripts/**\n`,
	};

	/** What a gate says of a judge of main's, off the list, that moved under a pass against `base`. */
	const judgeMoved = (base: string, main: string, such: string): string =>
		`host-gate: judge moved since: ${base}: origin's main ${main} has moved 1 path(s) its gate judges by main's own copy (${PKG}/${JUDGES}) since then, such as ${such}, and none that decides what a lane runs (${PKG}/${LIST}), so the pass is written all the same.\n`;

	/**
	 * A head that changes `file`, the package's lib/apart.ts unless a
	 * case names another from the repository's top, cut on a commit of
	 * the branch `under` that changes the package's lib/loaded.ts, or
	 * what a case names of the package instead, and that commit.
	 */
	async function cutOnAnother(
		on: Machine,
		landing: Record<string, string> = {
			"lib/loaded.ts": "export const loaded = 2;\n",
		},
		file = `${PKG}/lib/apart.ts`,
	): Promise<{ under: string; sha: string }> {
		const under = await committed(
			on,
			"under",
			Object.fromEntries(
				Object.entries(landing).map(([name, text]) => [`${PKG}/${name}`, text]),
			),
		);
		await git(on.checkout, "checkout", "-q", "-B", "work", under);
		writeFileSync(join(on.checkout, file), "the head's\n");
		await git(on.checkout, "add", file);
		await git(on.checkout, "commit", "-q", "-m", "work, on another");
		return { under, sha: await git(on.checkout, "rev-parse", "HEAD") };
	}

	/** Lands the commit `under` on origin's main, by a merge of main's own. */
	async function mainTakes(on: Machine, under: string): Promise<string> {
		await git(on.checkout, "checkout", "-q", "-B", "main", "origin/main");
		await git(on.checkout, "merge", "-q", "--no-ff", "--no-commit", under);
		await landed(on, "main takes what lay under the head");
		return git(on.checkout, "rev-parse", "origin/main");
	}

	/** Lands on origin's main the undoing of its own commit `took`. */
	async function mainTakesBack(on: Machine, took: string): Promise<string> {
		await git(on.checkout, "checkout", "-q", "-B", "main", "origin/main");
		await git(on.checkout, "revert", "--no-commit", took);
		await landed(on, "main takes back its own");
		return git(on.checkout, "rev-parse", "origin/main");
	}

	/** Puts origin's main back at `commit`, which it held before. */
	async function mainGoesBackTo(on: Machine, commit: string): Promise<void> {
		await git(on.checkout, "push", "-q", "-f", "origin", `${commit}:main`);
		await git(on.checkout, "fetch", "-q", "origin");
	}

	/** What a refusal to write a pass opens with, for `sha` judged beside `before`. */
	const refusal = (sha: string, before: string): string =>
		`host-gate: ${sha} passed, but origin's main moved under ${PKG} while the gates ran (the folder as ${before} when the whole gate began, and as `;

	/** What a gate says of a pass that stands though main moved to `main`, and only to what `sha` holds. */
	const standsOnWhatLanded = (main: string, sha: string): string =>
		`host-gate: origin's main moved under ${PKG} while the gates ran, to ${main}, and only to what ${sha} holds there, so its pass is against the main the whole gate began on.\nhost-gate: that pass stands at the repository's own gate only while origin's main has moved nothing that gate holds a pass to since the whole gate began.\n`;

	/** What it says of one that stands though main moved to `main` by other paths than `sha` moved. */
	const stands = (main: string, sha: string): string =>
		`host-gate: origin's main moved under ${PKG} while the gates ran, to ${main}, by no path ${sha} moved and by nothing that decides what a lane runs, so the pass is against the main the whole gate began on.\nhost-gate: that pass stands at the repository's own gate only while origin's main has moved nothing that gate holds a pass to since the whole gate began, and what the head makes with a main that moved ${PKG} beside it is a merged run's to weigh (hgate-run.sh told MERGED=1).\n`;

	/** The lines of the pass written in `out` for `sha`. */
	const passLines = (out: string, sha: string): string[] =>
		readFileSync(join(out, `gate-${sha.slice(0, 8)}.log`), "utf8").split("\n");

	/**
	 * The folder's commits `line`, a pass's second, says the last gate
	 * judged, the head's then main's, where it says the first judged
	 * `before` and that origin's main had moved to `main` between.
	 */
	const lastJudged = (
		line: string | undefined,
		before: { main: string; head: string },
		main: string,
	): RegExpExecArray | null =>
		new RegExp(
			`^the folder ${PKG}, judged as ${before.head} against ${before.main} as the whole gate began, and as ([0-9a-f]{40}) against ([0-9a-f]{40}) by the last gate, which began after origin's main moved to ${main}$`,
		).exec(line ?? "");

	it("writes the pass once test:host has passed here", async () => {
		const on = await machine();
		const main = await packaged(on);
		const sha = await moved(on, `${PKG}/host/engine/engine.ts`);
		const out = join(folder(made, "out"), "pass");
		const gates = gatesReading(PKG);

		const answered = await answer(on, gates.host, sha, undefined, {
			HARNESS_GATE_OUT: out,
			HARNESS_GATE_WHOLE: `${sha} ${await began(on, gates.lent, sha)} ${main}`,
		});

		expect(answered.code, answered.said).toBe(0);
		expect(answered.said).toContain("test:host passed here at");
		expect(readFileSync(join(out, "rc.txt"), "utf8")).toBe("rc=0\n");
		expect(
			readFileSync(join(out, `gate-${sha.slice(0, 8)}.log`), "utf8").split(
				"\n",
			)[0],
		).toBe(`head ${sha} base ${main} tip none`);
	});

	// A kept run told a main (hgate-run.sh, MAIN_SHA) has the gates
	// judge what git makes of that main and a head: a commit of the
	// two's tree that stands on both.
	it("writes the pass of the commit that git's join of a main and a head stands as, against that main", async () => {
		const on = await machine();
		await packaged(on);
		const head = await moved(on, `${PKG}/host/engine/engine.ts`);
		const main = await mainMoves(on, `${PKG}/lib/apart.ts`);
		const tree = await git(
			on.checkout,
			"merge-tree",
			"--write-tree",
			main,
			head,
		);
		const sha = await git(
			on.checkout,
			"commit-tree",
			tree,
			"-p",
			main,
			"-p",
			head,
			"-m",
			"what git makes of main and the head",
		);
		await git(on.checkout, "checkout", "-q", "-B", "work", sha);
		const out = join(folder(made, "out"), "pass");
		const gates = gatesReading(PKG);

		const answered = await answer(on, gates.host, sha, undefined, {
			HARNESS_GATE_OUT: out,
			HARNESS_GATE_WHOLE: `${sha} ${await began(on, gates.lent, sha)} ${main}`,
		});

		expect(answered.code, answered.said).toBe(0);
		expect(answered.said).toContain("test:host passed here at");
		expect(readFileSync(join(out, "rc.txt"), "utf8")).toBe("rc=0\n");
		expect(passLines(out, sha)[0]).toBe(`head ${sha} base ${main} tip none`);
	});

	it("writes the pass against origin's newest main, where main moved only beside the folder after the whole gate began", async () => {
		const on = await machine();
		const first = await packaged(on);
		const sha = await moved(on, `${PKG}/lib/apart.ts`);
		const out = join(folder(made, "out"), "pass");
		const gates = gatesReading(PKG);
		const before = await began(on, gates.lent, sha);
		const main = await mainMoves(on, "README.md");

		const answered = await answer(on, gates.host, sha, undefined, {
			HARNESS_GATE_OUT: out,
			HARNESS_GATE_WHOLE: `${sha} ${before} ${first}`,
		});

		expect(answered.code, answered.said).toBe(0);
		expect(
			readFileSync(join(out, `gate-${sha.slice(0, 8)}.log`), "utf8").split(
				"\n",
			)[0],
		).toBe(`head ${sha} base ${main} tip none`);
		expect(readFileSync(join(out, "rc.txt"), "utf8")).toBe("rc=0\n");
	});

	// A head cut on another is gated while that one lands, so main
	// moves the package under its gates by nothing but what the head
	// was judged holding. On 14 December such a head passed every
	// gate over the whole suite and was left no pass.
	it("writes the pass against the main the whole gate began on, where origin's main has since moved the package only to what the head holds", async () => {
		const on = await machine();
		const first = await packaged(on, LISTED);
		const { under, sha } = await cutOnAnother(on);
		const out = join(folder(made, "out"), "pass");
		const gates = gatesReading(PKG);
		const before = await begun(on, gates.lent, sha);
		const main = await mainTakes(on, under);

		const answered = await answer(on, gates.host, sha, undefined, {
			HARNESS_GATE_OUT: out,
			HARNESS_GATE_WHOLE: `${sha} ${before.main} ${first}`,
			HARNESS_GATE_HELD: "nothing",
		});

		expect(answered.code, answered.said).toBe(0);
		const log = passLines(out, sha);
		expect(log[0], "the main the whole gate began on").toBe(
			`head ${sha} base ${first} tip none`,
		);
		// What lay under the head changed a module the host loads, and
		// the head none: this gate, begun once main held the first,
		// judged the head's own change and owed no run of test:host. The
		// line says both, so the pass claims no more than each gate did.
		const after = lastJudged(log[1], before, main);
		expect(after, `the folder's commits each gate judged: ${log[1]}`).not.toBe(
			null,
		);
		expect(
			[before.head, before.main].filter((commit) => after?.includes(commit)),
			"commits this gate judged that the first did too",
		).toEqual([]);
		expect(log.slice(2), "how the log ends").toEqual([
			"held against the base: nothing",
			"rc=0",
			"",
		]);
		expect(readFileSync(join(out, "rc.txt"), "utf8")).toBe("rc=0\n");
		expect(answered.said).toContain(
			`host-gate: ${sha} (the folder ${PKG} as ${after?.[1]}) touches nothing pi hosts run, so test:host isn't needed`,
		);
		expect(answered.said).toContain(standsOnWhatLanded(main, sha));
		expect(answered.said).toContain(
			`host-gate: the pass for ${sha} against ${first} is written in ${out}`,
		);
	});

	it.each([
		["no main it began on", (): string => ""],
		[
			"another main than the folder's commit it began on was made of",
			(main: string): string => ` ${main}`,
		],
		[
			"the main it began on by a ref's name",
			(_: string, first: string): string => ` refs/gate/commits/${first}`,
		],
	])(
		"ends 1, writing none, where main moved the package to what the head holds and the gate is handed %s",
		async (_, handed) => {
			const on = await machine();
			const first = await packaged(on, LISTED);
			const { under, sha } = await cutOnAnother(on);
			const out = join(folder(made, "out"), "pass");
			const gates = gatesReading(PKG);
			const before = await began(on, gates.lent, sha);
			const main = await mainTakes(on, under);
			expect(
				await git(store(on), "rev-parse", `refs/gate/commits/${first}`),
				"the main it began on, as the gates' store names it",
			).toBe(first);

			const answered = await answer(on, gates.host, sha, undefined, {
				HARNESS_GATE_OUT: out,
				HARNESS_GATE_WHOLE: `${sha} ${before}${handed(main, first)}`,
				HARNESS_GATE_HELD: "nothing",
			});

			expect(answered.code, answered.said).toBe(1);
			expect(answered.said).toContain(refusal(sha, before));
			expect(existsSync(out), "a folder made for the pass").toBe(false);
		},
	);

	// What an older main's checkout excused, the commit that landed may
	// have mended, and the repository's own gate lets no such pass stand.
	it.each([
		["said nothing of what it held against the base", undefined],
		["ran the base's own checkout", "run"],
	])(
		"ends 1, writing none, where main moved the package to what the head holds and the check %s",
		async (_, held) => {
			const on = await machine();
			const first = await packaged(on, LISTED);
			const { under, sha } = await cutOnAnother(on);
			const out = join(folder(made, "out"), "pass");
			const gates = gatesReading(PKG);
			const before = await began(on, gates.lent, sha);
			await mainTakes(on, under);

			const answered = await answer(on, gates.host, sha, undefined, {
				HARNESS_GATE_OUT: out,
				HARNESS_GATE_WHOLE: `${sha} ${before} ${first}`,
				...(held === undefined ? {} : { HARNESS_GATE_HELD: held }),
			});

			expect(answered.code, answered.said).toBe(1);
			expect(answered.said).toContain(refusal(sha, before));
			expect(existsSync(out), "a folder made for the pass").toBe(false);
		},
	);

	// A main that has moved what decides a lane's run has a gate that
	// may run more for the same head than the one the pass was made
	// by, and one that keeps no list of those files says nothing of
	// it: a pass against the main of before is one no run after mends.
	it.each([
		[
			"moved a file its list of what decides a lane's run names",
			LISTED[LIST],
			{ "scripts/lanes/other.sh": "echo other\n" },
		],
		[
			"moved its list of what decides a lane's run, and nothing the list names",
			`${PKG}/lists/**\n`,
			{ [LIST]: `# Said anew.\n${PKG}/lists/**\n` },
		],
		["keeps no list of what decides a lane's run", undefined, undefined],
		[
			"keeps a list of what decides a lane's run that names no path",
			"# Nothing decides a lane's run.\n",
			undefined,
		],
	])(
		"ends 1, writing none, where main moved the package to what the head holds and %s",
		async (_, list, landing) => {
			const on = await machine();
			const first = await packaged(on, {
				[JUDGES]: LISTED[JUDGES],
				...(list === undefined ? {} : { [LIST]: list }),
			});
			const { under, sha } = await cutOnAnother(on, landing);
			const out = join(folder(made, "out"), "pass");
			const gates = gatesReading(PKG);
			const before = await began(on, gates.lent, sha);
			await mainTakes(on, under);

			const answered = await answer(on, gates.host, sha, undefined, {
				HARNESS_GATE_OUT: out,
				HARNESS_GATE_WHOLE: `${sha} ${before} ${first}`,
				HARNESS_GATE_HELD: "nothing",
			});

			expect(answered.code, answered.said).toBe(1);
			expect(answered.said).toContain(refusal(sha, before));
			expect(existsSync(out), "a folder made for the pass").toBe(false);
		},
	);

	// A judge that decides no lane may move under a pass: what it
	// judges, a run over what git makes of the newer main and the head
	// judges again by that main's copy. The gate says which main the
	// judge moved since, and the pass holds a line of it for whoever
	// reads the pass alone.
	it("writes the pass, saying a judge moved since, where main moved the package to what the head holds and with it a file its gate judges by that decides no lane", async () => {
		const on = await machine();
		const first = await packaged(on, LISTED);
		const { under, sha } = await cutOnAnother(on, {
			"scripts/other.sh": "echo other\n",
		});
		const out = join(folder(made, "out"), "pass");
		const gates = gatesReading(PKG);
		const before = await began(on, gates.lent, sha);
		const main = await mainTakes(on, under);

		const answered = await answer(on, gates.host, sha, undefined, {
			HARNESS_GATE_OUT: out,
			HARNESS_GATE_WHOLE: `${sha} ${before} ${first}`,
			HARNESS_GATE_HELD: "nothing",
		});

		expect(answered.code, answered.said).toBe(0);
		expect(answered.said).toContain(standsOnWhatLanded(main, sha));
		expect(answered.said).toContain(
			judgeMoved(first, main, `${PKG}/scripts/other.sh`),
		);
		const log = passLines(out, sha);
		expect(log[0]).toBe(`head ${sha} base ${first} tip none`);
		expect(log.slice(2), "how the log ends").toEqual([
			"held against the base: nothing",
			`judge moved since: ${first}`,
			"rc=0",
			"",
		]);
	});

	// Such a head isn't under main, yet its package is main's own once
	// what lay under it lands: the last gate judged nothing.
	it("ends 1, writing none, where what lay under the head landed and the head's own commits change nothing of the package", async () => {
		const on = await machine();
		const first = await packaged(on, LISTED);
		const { under, sha } = await cutOnAnother(on, undefined, "NOTES.md");
		const out = join(folder(made, "out"), "pass");
		const gates = gatesReading(PKG);
		const before = await began(on, gates.lent, sha);
		await mainTakes(on, under);

		const answered = await answer(on, gates.host, sha, undefined, {
			HARNESS_GATE_OUT: out,
			HARNESS_GATE_WHOLE: `${sha} ${before} ${first}`,
			HARNESS_GATE_HELD: "nothing",
		});

		expect(answered.code, answered.said).toBe(1);
		expect(answered.said).toContain(refusal(sha, before));
		expect(existsSync(out), "a folder made for the pass").toBe(false);
	});

	// The gates after such a landing judge a head that changes nothing,
	// so none of them ran what a pass of the whole gate says was run.
	it("ends 1, writing none, where the head itself landed on origin's main after the whole gate began", async () => {
		const on = await machine();
		const first = await packaged(on, LISTED);
		const sha = await moved(on, `${PKG}/lib/apart.ts`);
		const out = join(folder(made, "out"), "pass");
		const gates = gatesReading(PKG);
		const before = await began(on, gates.lent, sha);
		await mainTakes(on, sha);

		const answered = await answer(on, gates.host, sha, undefined, {
			HARNESS_GATE_OUT: out,
			HARNESS_GATE_WHOLE: `${sha} ${before} ${first}`,
			HARNESS_GATE_HELD: "nothing",
		});

		expect(answered.code, answered.said).toBe(1);
		expect(answered.said).toContain(refusal(sha, before));
		expect(existsSync(out), "a folder made for the pass").toBe(false);
	});

	// A gate that ended clean stands where main moved the package under
	// it by paths the head never moved: every gate judged the head
	// beside a main, and what the two make together is a merged run's
	// to weigh, at each landing after. On 15 December seven clean gates
	// were left no pass by such landings, and none of the six laid
	// again showed anything the first hadn't. The second line says what
	// the last gate judged: the head's own change still where it was
	// cut on main, and the narrower one where what lay under it landed.
	it.each([
		["took a change to the package the head doesn't hold", false],
		[
			"took what lay under the head and, beside it, a change it doesn't hold",
			true,
		],
	])(
		"writes the pass against the main the whole gate began on, where origin's main %s after it began",
		async (_, onAnother) => {
			const on = await machine();
			const first = await packaged(on, LISTED);
			const { under, sha } = onAnother
				? await cutOnAnother(on)
				: { under: "", sha: await moved(on, `${PKG}/lib/apart.ts`) };
			const out = join(folder(made, "out"), "pass");
			const gates = gatesReading(PKG);
			const before = await begun(on, gates.lent, sha);
			if (onAnother) await mainTakes(on, under);
			const main = await mainMoves(on, `${PKG}/lib/other.ts`);

			const answered = await answer(on, gates.host, sha, undefined, {
				HARNESS_GATE_OUT: out,
				HARNESS_GATE_WHOLE: `${sha} ${before.main} ${first}`,
				HARNESS_GATE_HELD: "nothing",
			});

			expect(answered.code, answered.said).toBe(0);
			expect(answered.said).toContain(stands(main, sha));
			const [named, judged, ...rest] = passLines(out, sha);
			expect(named).toBe(`head ${sha} base ${first} tip none`);
			const last = lastJudged(judged, before, main);
			expect(last, `what each gate judged: ${judged}`).not.toBe(null);
			expect(last?.[1] === before.head, "the head, judged as before").toBe(
				!onAnother,
			);
			expect(last?.[2], "main, as the last gate read it").not.toBe(before.main);
			expect(rest).toEqual(["held against the base: nothing", "rc=0", ""]);
		},
	);

	/**
	 * How the last gate answers a head behind main, whose whole gate
	 * began on a main holding a change to the package the head
	 * doesn't, once origin's main `moves` again.
	 */
	async function behindMain(
		moves: (on: Machine, beganOn: string) => Promise<string>,
	) {
		const on = await machine();
		await packaged(on, LISTED);
		const sha = await moved(on, `${PKG}/lib/apart.ts`);
		const beganOn = await mainMoves(on, `${PKG}/lib/loaded.ts`);
		const out = join(folder(made, "out"), "pass");
		const gates = gatesReading(PKG);
		const before = await began(on, gates.lent, sha);
		const main = await moves(on, beganOn);
		const answered = await answer(on, gates.host, sha, undefined, {
			HARNESS_GATE_OUT: out,
			HARNESS_GATE_WHOLE: `${sha} ${before} ${beganOn}`,
			HARNESS_GATE_HELD: "nothing",
		});
		return { answered, sha, before, beganOn, main, out };
	}

	// Most heads are behind main as their gates begin. Where main then
	// moves the package further beside one, the repository's own gate
	// weighs a merged run, and asks of the pass's main only that main
	// holds it: on 16 December such a head, clean over the whole suite,
	// was left no pass by a landing of two notes and a test.
	it("writes the pass against the main the whole gate began on, though that main held a change to the package the head doesn't, where origin's main took one more after", async () => {
		const { answered, sha, beganOn, main, out } = await behindMain((on) =>
			mainMoves(on, `${PKG}/lib/other.ts`),
		);

		expect(answered.code, answered.said).toBe(0);
		expect(answered.said).toContain(stands(main, sha));
		expect(passLines(out, sha)[0]).toBe(`head ${sha} base ${beganOn} tip none`);
	});

	// Where main holds the package as the head left it, that gate weighs
	// no merged run, and refuses a pass against a main that had moved
	// the package past the head: a run that ended 0 there would say a
	// pass stands that can't.
	it("ends 1, writing none, where the whole gate began on a main holding a change to the package the head doesn't, and origin's main then took that change back", async () => {
		const { answered, sha, before, out } = await behindMain(mainTakesBack);

		expect(answered.code, answered.said).toBe(1);
		expect(answered.said).toContain(refusal(sha, before));
		expect(existsSync(out), "a folder made for the pass").toBe(false);
	});

	// The voids for a head the last gate judged nothing of hold whatever
	// else landed with it: main's package is then no longer the head's,
	// and the head still moved nothing past where it leaves main.
	it.each([
		[
			"what lay under the head, whose own commits change nothing of the package,",
			async (on: Machine): Promise<{ lands: string; sha: string }> => {
				const { under, sha } = await cutOnAnother(on, undefined, "NOTES.md");
				return { lands: under, sha };
			},
		],
		[
			"the head itself",
			async (on: Machine): Promise<{ lands: string; sha: string }> => {
				const sha = await moved(on, `${PKG}/lib/apart.ts`);
				return { lands: sha, sha };
			},
		],
	])(
		"ends 1, writing none, where %s landed after the whole gate began and a change the head doesn't hold landed after it",
		async (_, cut) => {
			const on = await machine();
			const first = await packaged(on, LISTED);
			const { lands, sha } = await cut(on);
			const out = join(folder(made, "out"), "pass");
			const gates = gatesReading(PKG);
			const before = await began(on, gates.lent, sha);
			await mainTakes(on, lands);
			await mainMoves(on, `${PKG}/lib/other.ts`);

			const answered = await answer(on, gates.host, sha, undefined, {
				HARNESS_GATE_OUT: out,
				HARNESS_GATE_WHOLE: `${sha} ${before} ${first}`,
				HARNESS_GATE_HELD: "nothing",
			});

			expect(answered.code, answered.said).toBe(1);
			expect(answered.said).toContain(refusal(sha, before));
			expect(existsSync(out), "a folder made for the pass").toBe(false);
		},
	);

	// For a path both moved the repository's own gate weighs nothing,
	// merged run or none, and the head is made again on main: here the
	// two wrote the file apart, so git can't merge them either, which
	// only the first gate, long past, would have said.
	it("ends 1, writing none and saying the head is made again on main, where origin's main moved, after the whole gate began, a path the head moved too", async () => {
		const on = await machine();
		const first = await packaged(on, LISTED);
		const sha = await moved(on, `${PKG}/lib/apart.ts`);
		const out = join(folder(made, "out"), "pass");
		const gates = gatesReading(PKG);
		const before = await began(on, gates.lent, sha);
		await mainMoves(on, `${PKG}/lib/apart.ts`);

		const answered = await answer(on, gates.host, sha, undefined, {
			HARNESS_GATE_OUT: out,
			HARNESS_GATE_WHOLE: `${sha} ${before} ${first}`,
			HARNESS_GATE_HELD: "nothing",
		});

		expect(answered.code, answered.said).toBe(1);
		expect(answered.said).toContain(refusal(sha, before));
		expect(answered.said).toContain(
			`It moved a path of ${PKG} the commit moved too, which no gate after the first judged and no merged run weighs, so asking again would leave no pass either. Rebase the branch on origin/main, push, and ask of the new head.`,
		);
		expect(answered.said).not.toContain("Ask again: ");
		expect(existsSync(out), "a folder made for the pass").toBe(false);
	});

	// Whether test:host is owed is the one thing the last gate asks of
	// main: a landing that has the host load one module fewer, undone
	// after, would leave a pass naming the main of before over a module
	// no host case ran. So the main the whole gate began on is walked
	// too.
	it("runs test:host for a module the host's program loaded on the main the whole gate began on, though origin's main has it load it no longer", async () => {
		const on = await machine();
		const first = await packaged(on, { [LIST]: `${PKG}/lists/**\n` });
		const sha = await moved(on, `${PKG}/lib/loaded.ts`);
		const out = join(folder(made, "out"), "pass");
		const gates = gatesReading(PKG);
		const before = await began(on, gates.lent, sha);
		const main = await mainMoves(
			on,
			`${PKG}/scripts/pi-host.ts`,
			"export {};\n",
		);

		const answered = await answer(on, gates.host, sha, undefined, {
			HARNESS_GATE_OUT: out,
			HARNESS_GATE_WHOLE: `${sha} ${before} ${first}`,
			HARNESS_GATE_HELD: "nothing",
		});

		expect(answered.code, answered.said).toBe(0);
		expect(answered.said).not.toContain("touches nothing pi hosts run");
		expect(answered.said).not.toContain("couldn't be walked");
		expect(answered.said).toContain("test:host passed here at");
		expect(answered.said).toContain(stands(main, sha));
	});

	// A main origin no longer holds is no base for a pass, though the
	// folder there now is the folder where the head leaves it.
	it("ends 1, writing none, where origin's main no longer holds the main the whole gate began on", async () => {
		const on = await machine();
		const first = await packaged(on, LISTED);
		const beganOn = await mainMoves(on, `${PKG}/lib/apart.ts`);
		const sha = await moved(on, `${PKG}/lib/other.ts`);
		const out = join(folder(made, "out"), "pass");
		const gates = gatesReading(PKG);
		const before = await began(on, gates.lent, sha);
		await mainGoesBackTo(on, first);

		const answered = await answer(on, gates.host, sha, undefined, {
			HARNESS_GATE_OUT: out,
			HARNESS_GATE_WHOLE: `${sha} ${before} ${beganOn}`,
			HARNESS_GATE_HELD: "nothing",
		});

		expect(answered.code, answered.said).toBe(1);
		expect(answered.said).toContain(refusal(sha, before));
		expect(existsSync(out), "a folder made for the pass").toBe(false);
	});

	it("writes the pass against the main the whole gate began on, saying a judge moved since, where origin's main moved after it began a file the head doesn't hold that its gate judges by and that decides no lane", async () => {
		const on = await machine();
		const first = await packaged(on, LISTED);
		const sha = await moved(on, `${PKG}/lib/apart.ts`);
		const out = join(folder(made, "out"), "pass");
		const gates = gatesReading(PKG);
		const before = await began(on, gates.lent, sha);
		const main = await mainMoves(on, `${PKG}/scripts/other.sh`);

		const answered = await answer(on, gates.host, sha, undefined, {
			HARNESS_GATE_OUT: out,
			HARNESS_GATE_WHOLE: `${sha} ${before} ${first}`,
			HARNESS_GATE_HELD: "nothing",
		});

		expect(answered.code, answered.said).toBe(0);
		expect(answered.said).toContain(stands(main, sha));
		expect(answered.said).toContain(
			judgeMoved(first, main, `${PKG}/scripts/other.sh`),
		);
		const log = passLines(out, sha);
		expect(log[0]).toBe(`head ${sha} base ${first} tip none`);
		expect(log.slice(2), "how the log ends").toEqual([
			"held against the base: nothing",
			`judge moved since: ${first}`,
			"rc=0",
			"",
		]);
	});

	it("ends 1, writing none, where origin's main moved, after the whole gate began, a file the head doesn't hold that its list of what decides a lane's run names", async () => {
		const on = await machine();
		const first = await packaged(on, LISTED);
		const sha = await moved(on, `${PKG}/lib/apart.ts`);
		const out = join(folder(made, "out"), "pass");
		const gates = gatesReading(PKG);
		const before = await began(on, gates.lent, sha);
		const main = await mainMoves(on, `${PKG}/scripts/lanes/other.sh`);

		const answered = await answer(on, gates.host, sha, undefined, {
			HARNESS_GATE_OUT: out,
			HARNESS_GATE_WHOLE: `${sha} ${before} ${first}`,
			HARNESS_GATE_HELD: "nothing",
		});

		expect(answered.code, answered.said).toBe(1);
		expect(answered.said).toContain(refusal(sha, before));
		expect(answered.said).toContain(` at ${main} now), so no one main`);
		expect(answered.said).toContain(
			`Ask again: HARNESS_GATE_OUT=FOLDER bash ${gates.whole} ${sha}`,
		);
		expect(existsSync(out), "a folder made for the pass").toBe(false);
	});

	it("ends 1 for a pass it can't write once the gates have run, naming the folder and the call that asks again", async () => {
		const on = await machine();
		const main = await packaged(on);
		const sha = await moved(on, `${PKG}/lib/apart.ts`);
		const file = join(folder(made, "out"), "file");
		writeFileSync(file, "");
		const out = join(file, "pass");
		const gates = gatesReading(PKG);

		const answered = await answer(on, gates.host, sha, undefined, {
			HARNESS_GATE_OUT: out,
			HARNESS_GATE_WHOLE: `${sha} ${await began(on, gates.lent, sha)} ${main}`,
		});

		expect(answered.code, answered.said).toBe(1);
		expect(answered.said).toContain(
			`host-gate: ${sha} passed, but its pass couldn't be written in ${out}, the folder HARNESS_GATE_OUT names`,
		);
		expect(answered.said).toContain(
			`ask again: HARNESS_GATE_OUT=FOLDER bash ${gates.whole} ${sha}`,
		);
	});
}

describe.each([folderRead(), `kept/${folderRead()}`])(
	"host-gate.sh, handed a folder for the pass and what the whole gate began at, where the package is the folder %s",
	folderPass,
);
