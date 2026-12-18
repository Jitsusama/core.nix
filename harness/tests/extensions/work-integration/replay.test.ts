/**
 * Replaying a branch through the work tool: what it refuses, and how
 * it says a replay that had nothing to do or only moved the branch up.
 * A halt at a conflict is held here to the words the count of pains
 * knows it by, so neither moves without the other.
 */

import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { GLYPH } from "../../../extensions/work-integration/render.ts";
import { UNJUDGED_MOST } from "../../../lib/core/work/trunk-judged.ts";
import {
	type EndedCall,
	haltOf,
	painOf,
} from "../../../lib/internal/pain/met.ts";
import { git } from "../../support/git-fixture.ts";
import { cut, work } from "./worked.ts";

/**
 * The work tool's answer `text` as a session's count is given it: no
 * error, since the tool answers a halt as any refusal, and no more of
 * it than the count reads of an answer's opening.
 */
const asCounted = (text: string): EndedCall => ({
	tool: "work",
	isError: false,
	ran: true,
	stopped: false,
	text: text.slice(0, 2048),
});

describe("rebase", () => {
	it("refuses without a base to replay onto", async () => {
		await cut();
		expect((await work({ action: "rebase" })).text).toBe(
			`${GLYPH.refused} Name what to replay onto, with onto. A rebase has no sensible default: replaying onto the wrong base rewrites every commit on the branch.`,
		);
	});

	it("says a branch already on its base has nothing to replay", async () => {
		await cut();
		expect(await work({ action: "rebase", onto: "main" })).toEqual({
			text: `${GLYPH.clean} topic is already on top of main. Nothing to replay.`,
			details: { ok: true, branch: "topic", replayed: 0 },
		});
	});

	it("says a branch with no commits of its own was moved up", async () => {
		const { path } = await cut();
		await git(path, "checkout", "-q", "main");
		await git(path, "commit", "-q", "--allow-empty", "-m", "moved on");
		await git(path, "checkout", "-q", "topic");
		const answer = await work({ action: "rebase", onto: "main" });
		expect(answer.text).toContain(
			`${GLYPH.tree} topic moved up to main, with no commits of its own to replay.`,
		);
		expect(answer.details).toEqual({ ok: true, branch: "topic", replayed: 0 });
	});

	it("says in one line how many untracked paths a replay left where they are", async () => {
		const { path } = await cut();
		await git(path, "commit", "-q", "--allow-empty", "-m", "mine");
		await git(path, "checkout", "-q", "main");
		await git(path, "commit", "-q", "--allow-empty", "-m", "moved on");
		await git(path, "checkout", "-q", "topic");
		mkdirSync(join(path, ".tmp"));
		writeFileSync(join(path, ".tmp", "run.log"), "a test's log\n");

		const one = await work({ action: "rebase", onto: "main" });

		expect(one.details, one.text).toMatchObject({ ok: true, replayed: 1 });
		expect(one.text.split("\n")).toContain(
			"   1 untracked path was left where it is: the replay writes nothing at, under or over it.",
		);
		expect(readFileSync(join(path, ".tmp", "run.log"), "utf8")).toBe(
			"a test's log\n",
		);
	});

	it("refuses a replay that would write an untracked path, naming it and the step", async () => {
		const { path } = await cut();
		await git(path, "commit", "-q", "--allow-empty", "-m", "mine");
		await git(path, "checkout", "-q", "main");
		writeFileSync(join(path, "notes.txt"), "main's\n");
		await git(path, "add", "notes.txt");
		await git(path, "commit", "-q", "-m", "notes");
		await git(path, "checkout", "-q", "topic");
		writeFileSync(join(path, "notes.txt"), "untracked\n");

		const answer = await work({ action: "rebase", onto: "main" });

		expect(answer.text).toBe(
			`${GLYPH.refused} This tree has 1 untracked path in the way of the replay, which would write there:\n\n?? notes.txt: the base holds it\n\nRecord it, or move it out of the tree, then rebase again.`,
		);
		expect(readFileSync(join(path, "notes.txt"), "utf8")).toBe("untracked\n");
	});

	it("says a replay with no remote trunk to judge by took every commit", async () => {
		const { path } = await cut();
		await git(path, "commit", "-q", "--allow-empty", "-m", "mine");
		await git(path, "checkout", "-q", "main");
		await git(path, "commit", "-q", "--allow-empty", "-m", "moved on");
		await git(path, "checkout", "-q", "topic");
		const answer = await work({ action: "rebase", onto: "main" });
		expect(answer.text).toContain(
			"No remote trunk here to judge by, so every commit main lacks was replayed, any of trunk's among them included.",
		);
	});

	it("judges by another remote's trunk where origin has none, fetching it first", async () => {
		const { path } = await cut();
		await git(path, "remote", "add", "upstream", "/nowhere/upstream");
		await git(path, "checkout", "-q", "-b", "sibling", "main");
		await git(path, "commit", "-q", "--allow-empty", "-m", "on sibling");
		await git(path, "checkout", "-q", "main");
		await git(path, "commit", "-q", "--allow-empty", "-m", "trunk moved");
		await git(path, "update-ref", "refs/remotes/upstream/main", "main");
		await git(path, "checkout", "-q", "-b", "late", "main");
		await git(path, "commit", "-q", "--allow-empty", "-m", "mine");

		const answer = await work({ action: "rebase", onto: "sibling" });

		expect(answer.text, "trunk's commit was carried").toContain(
			"Replayed from upstream/main, leaving off 1 commit of upstream/main's that sibling lacks",
		);
		expect(answer.text, "that remote's trunk wasn't fetched").toContain(
			"Couldn't fetch upstream/main just now, so which commits are upstream/main's was judged by its last fetch.",
		);
		expect(answer.details, answer.text).toMatchObject({ replayed: 1 });
	});

	it("refuses a replay no trunk can judge past its most, until trunk is named", async () => {
		const { path } = await cut();
		for (let nth = 0; nth <= UNJUDGED_MOST; nth += 1) {
			await git(path, "commit", "-q", "--allow-empty", "-m", `mine ${nth}`);
		}
		await git(path, "checkout", "-q", "-b", "sibling", "main");
		await git(path, "commit", "-q", "--allow-empty", "-m", "on sibling");
		await git(path, "checkout", "-q", "topic");

		const refused = await work({ action: "rebase", onto: "sibling" });
		const named = await work({
			action: "rebase",
			onto: "sibling",
			trunk: "main",
		});

		expect(refused.text, "nothing says which commits are trunk's").toBe(
			`${GLYPH.refused} topic isn't replayed onto sibling: this tree has no remote trunk to judge by, or more than one, so which of the ${UNJUDGED_MOST + 1} commits sibling lacks are topic's own isn't known, and a replay of them all would carry trunk's as though they were. Name trunk with trunk, such as trunk:main, and only the commits above it are replayed.`,
		);
		expect(named.details, named.text).toEqual({
			ok: true,
			branch: "topic",
			replayed: UNJUDGED_MOST + 1,
		});
	});

	it("says a halt at a conflict as the count of pains knows one", async () => {
		const { path } = await cut();
		for (const { branch, words } of [
			{ branch: "topic", words: "mine" },
			{ branch: "main", words: "theirs" },
		]) {
			await git(path, "checkout", "-q", branch);
			writeFileSync(join(path, "notes.txt"), `${words}\n`);
			await git(path, "add", "notes.txt");
			await git(path, "commit", "-q", "-m", words);
		}
		await git(path, "checkout", "-q", "topic");
		// A halt counts the untracked paths left, and says nothing of why:
		// git may have stopped at one the judge didn't foresee.
		mkdirSync(join(path, ".tmp"));
		writeFileSync(join(path, ".tmp", "run.log"), "a test's log\n");

		const halted = asCounted(
			(await work({ action: "rebase", onto: "main" })).text,
		);
		// Resumed with its markers still in the file, it halts where it stood.
		const again = asCounted((await work({ action: "resume" })).text);

		expect(halted.text, "the halt, as the tool says it").toContain(
			`${GLYPH.refused} Replay halted: topic onto main`,
		);
		expect(haltOf(halted), halted.text).toContain(
			`\n   ${GLYPH.dirty} notes.txt`,
		);
		expect(halted.text.split("\n")).toContain(
			"   1 untracked path was left where it is.",
		);
		expect(painOf(halted), halted.text).toBeUndefined();
		expect(haltOf(again), again.text).toBe(haltOf(halted));
		expect(painOf(again, haltOf(halted)), again.text).toMatchObject({
			kind: "refused",
			tool: "work",
		});
	});
});

describe("resume and abandon", () => {
	it("refuses when no replay has stopped", async () => {
		await cut();
		for (const action of ["resume", "abandon"]) {
			const answer = await work({ action });
			expect(answer.text, action).toMatch(new RegExp(`^${GLYPH.refused} `));
			expect(answer.details.ok, action).not.toBe(true);
		}
	});
});
