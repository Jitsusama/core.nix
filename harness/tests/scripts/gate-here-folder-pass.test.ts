/**
 * The pass the last gate writes where the package is a folder of
 * origin's repository (gate_passed in gate-objects.sh): host-gate.sh,
 * run alone with stand-ins on a cloud machine, handed a folder for the
 * pass and what the whole gate began at, as merge-gate.sh hands them
 * down. Each case runs twice, as gate-here-folder.test.ts's do: with
 * the folder the scripts name, and with that folder one folder down.
 * The gates whole, from merge-gate.sh on, are
 * merge-gate-folder.test.ts's.
 */

import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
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
	async function mainMoves(on: Machine, file: string): Promise<string> {
		await git(on.checkout, "checkout", "-q", "-B", "main", "origin/main");
		writeFileSync(join(on.checkout, file), "main's, since\n");
		await git(on.checkout, "add", file);
		await landed(on, "main moves");
		return git(on.checkout, "rev-parse", "origin/main");
	}

	/**
	 * A head that changes the package's lib/apart.ts, cut on a commit
	 * of the branch `under` that changes its lib/loaded.ts, and that
	 * commit.
	 */
	async function cutOnAnother(
		on: Machine,
	): Promise<{ under: string; sha: string }> {
		const under = await committed(on, "under", {
			[`${PKG}/lib/loaded.ts`]: "export const loaded = 2;\n",
		});
		await git(on.checkout, "checkout", "-q", "-B", "work", under);
		writeFileSync(join(on.checkout, PKG, "lib/apart.ts"), "the head's\n");
		await git(on.checkout, "add", `${PKG}/lib/apart.ts`);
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
		const first = await packaged(on);
		const { under, sha } = await cutOnAnother(on);
		const out = join(folder(made, "out"), "pass");
		const gates = gatesReading(PKG);
		const before = await begun(on, gates.lent, sha);
		const main = await mainTakes(on, under);

		const answered = await answer(on, gates.host, sha, undefined, {
			HARNESS_GATE_OUT: out,
			HARNESS_GATE_WHOLE: `${sha} ${before.main} ${first}`,
		});

		expect(answered.code, answered.said).toBe(0);
		expect(
			readFileSync(join(out, `gate-${sha.slice(0, 8)}.log`), "utf8")
				.split("\n")
				.slice(0, 2),
			"the main and the folder's commits the whole gate began on",
		).toEqual([
			`head ${sha} base ${first} tip none`,
			`the folder ${PKG}, judged as ${before.head} against ${before.main}`,
		]);
		expect(readFileSync(join(out, "rc.txt"), "utf8")).toBe("rc=0\n");
		expect(answered.said).toContain(
			`host-gate: origin's main moved under ${PKG} while the gates ran, to ${main}, and only to what ${sha} holds there, so its pass is against the main the whole gate began on.`,
		);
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
	])(
		"ends 1, writing none, where main moved the package to what the head holds and the gate is handed %s",
		async (_, handed) => {
			const on = await machine();
			await packaged(on);
			const { under, sha } = await cutOnAnother(on);
			const out = join(folder(made, "out"), "pass");
			const gates = gatesReading(PKG);
			const before = await began(on, gates.lent, sha);
			const main = await mainTakes(on, under);

			const answered = await answer(on, gates.host, sha, undefined, {
				HARNESS_GATE_OUT: out,
				HARNESS_GATE_WHOLE: `${sha} ${before}${handed(main)}`,
			});

			expect(answered.code, answered.said).toBe(1);
			expect(answered.said).toContain(
				`host-gate: ${sha} passed, but origin's main moved under ${PKG} while the gates ran (the folder as ${before} when the whole gate began, and as `,
			);
			expect(existsSync(out), "a folder made for the pass").toBe(false);
		},
	);

	it("ends 1, writing none, where origin's main moved the package after the whole gate began by what the head doesn't hold", async () => {
		const on = await machine();
		const first = await packaged(on);
		const sha = await moved(on, `${PKG}/lib/apart.ts`);
		const out = join(folder(made, "out"), "pass");
		const gates = gatesReading(PKG);
		const before = await began(on, gates.lent, sha);
		const main = await mainMoves(on, `${PKG}/lib/loaded.ts`);

		const answered = await answer(on, gates.host, sha, undefined, {
			HARNESS_GATE_OUT: out,
			HARNESS_GATE_WHOLE: `${sha} ${before} ${first}`,
		});

		expect(answered.code, answered.said).toBe(1);
		expect(answered.said).toContain(
			`host-gate: ${sha} passed, but origin's main moved under ${PKG} while the gates ran (the folder as ${before} when the whole gate began, and as `,
		);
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
