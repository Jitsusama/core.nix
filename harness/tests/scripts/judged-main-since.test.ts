/**
 * A tree a net judged since a judged main, many landings behind it,
 * and what the ref does with it: the script steps the ref over the
 * mains between to the newest main so judged, only where the main it
 * was judged since is one of main's landings at or behind where the
 * ref has reached, so that one net answers for every landing between.
 */

import { afterEach, describe, expect, it } from "vitest";
import { commit, removeAll } from "../lib/internal/carry/support/machines.ts";
import { git } from "../support/git-fixture.ts";
// Imported only to be named, so `--changed` runs this file when the
// script it runs changes alone.
import "../../scripts/judged-main.sh";
import {
	landing,
	lines,
	machine,
	made,
	named,
	run,
} from "./support/judged-main.ts";

afterEach(() => {
	removeAll(made);
});

describe("a tree a net judged since a judged main, recorded", () => {
	it("is written with the main it was judged since, the two on one line, once", async () => {
		const on = await machine();
		const since = await landing(on, "one");
		const { tree } = await landing(on, "two");

		const first = await run(on, ["record", tree, since.commit]);
		const again = await run(on, ["record", tree, since.commit]);
		const alone = await run(on, ["record", tree]);

		expect([first.code, again.code, alone.code]).toEqual([0, 0, 0]);
		expect(lines(on)).toEqual([`${tree} ${since.commit}`, tree]);
		expect(first.out).toContain(`since ${since.commit} in ${on.list}`);
		expect(again.out).toContain("already");
	});

	it.each([
		["a short id", "abc1234"],
		["a branch's name", "main"],
	])(
		"is refused where the main it was judged since is %s, and nothing is written",
		async (_what, since) => {
			const on = await machine();
			const { tree } = await landing(on, "one");

			const said = await run(on, ["record", tree, since]);

			expect([said.code, lines(on)]).toEqual([1, []]);
			expect(said.err).toContain("judged-main.sh record TREE [SINCE]");
		},
	);
});

describe("the ref, at a main whose tree no run recorded", () => {
	/**
	 * A machine whose ref names its first main, `at`, with three
	 * landings past it that no run judged.
	 */
	async function ahead() {
		const on = await machine();
		const at = await landing(on, "at");
		await run(on, ["record", at.tree]);
		await run(on, ["move"]);
		const two = await landing(on, "two");
		const three = await landing(on, "three");
		return { on, at, two, three, four: await landing(on, "four") };
	}

	// A tree judged against a judged main holds every landing between
	// the two, so one run answers for them all.
	it("steps over mains no run judged to one whose tree a run judged since the main it names", async () => {
		const { on, at, four } = await ahead();
		await run(on, ["record", four.tree, at.commit]);

		const said = await run(on, ["move"]);

		expect([said.code, await named(on)]).toEqual([0, four.commit]);
		expect(said.out).toContain(
			`moved from ${at.commit} to ${four.commit}, stepping over 2 main(s)`,
		);
	});

	it("steps to the newest main judged so, and walks on from it a main at a time", async () => {
		const { on, at, two, four } = await ahead();
		const five = await landing(on, "five");
		await landing(on, "six");
		await run(on, ["record", two.tree, at.commit]);
		await run(on, ["record", four.tree, at.commit]);
		await run(on, ["record", five.tree]);

		const said = await run(on, ["move"]);

		expect([said.code, await named(on)]).toEqual([0, five.commit]);
		expect(said.out).toContain("stepping over 2 main(s)");
	});

	// Another run moved the ref on while this tree's run judged it: the
	// main it was judged since is behind the ref still, and judged.
	it("steps on a tree judged since a main the ref has since moved past", async () => {
		const { on, at, two, four } = await ahead();
		await run(on, ["record", two.tree]);
		await run(on, ["move"]);
		await run(on, ["record", four.tree, at.commit]);

		const said = await run(on, ["move"]);

		expect([said.code, await named(on)]).toEqual([0, four.commit]);
		expect(said.out).toContain(
			`moved from ${two.commit} to ${four.commit}, stepping over 1 main(s)`,
		);
	});

	it("steps nothing on a tree judged since a main ahead of it, until it reaches that main", async () => {
		const { on, at, two, four } = await ahead();
		await run(on, ["record", four.tree, two.commit]);

		const held = await run(on, ["move"]);
		const stood = await named(on);
		await run(on, ["record", two.tree]);
		await run(on, ["move"]);

		expect([held.code, stood]).toEqual([0, at.commit]);
		expect(held.out).toContain(
			`stays at ${at.commit}: ${two.commit}, the main next ahead of it`,
		);
		expect(await named(on)).toBe(four.commit);
	});

	it("steps nothing on a tree judged since a commit main reaches by a second parent alone", async () => {
		const on = await machine();
		await landing(on, "one");
		await git(on.clone, "checkout", "-q", "-b", "head");
		const head = await commit(on.clone, "head", "head\n");
		await git(on.clone, "checkout", "-q", "main");
		await git(on.clone, "merge", "-q", "--no-ff", "-m", "land", "head");
		const landed = await git(on.clone, "rev-parse", "HEAD");
		await run(on, ["record", await git(on.clone, "rev-parse", "HEAD^{tree}")]);
		await landing(on, "two");
		const three = await landing(on, "three");
		await run(on, ["move"]);
		await run(on, ["record", three.tree, head]);

		const said = await run(on, ["move"]);

		expect([said.code, await named(on)]).toEqual([0, landed]);
		expect(said.out).toContain(`stays at ${landed}`);
	});

	// With the ref naming nothing there is no reach to hold the main
	// it was judged since to.
	it("names no main first by a tree judged since another", async () => {
		const on = await machine();
		const one = await landing(on, "one");
		const two = await landing(on, "two");
		await run(on, ["record", two.tree, one.commit]);

		const said = await run(on, ["move"]);

		expect([said.code, await named(on)]).toEqual([0, ""]);
		expect(said.out).toContain("stays at nothing");
	});
});
