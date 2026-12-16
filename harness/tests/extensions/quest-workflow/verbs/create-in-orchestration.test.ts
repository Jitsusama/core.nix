/**
 * A session whose hypha sits under a marked one, or carries the mark
 * itself, makes a hypha that branches from none like any other session:
 * where a piece of work belongs is its maker's to say, and no cell
 * above it is owed a place over what it makes. Until 16 December such
 * a make was refused, so that the new one "would answer to" the marked
 * one. What it is made under is written as lineage, and only where the
 * maker names it.
 */

import { readFileSync, writeFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { handle } from "../../../../extensions/quest-workflow/transitions.ts";
import { parseQuestFrontMatter } from "../../../../lib/internal/quest/documents/frontmatter.ts";
import { fakePi } from "../../../support/fake-pi.ts";
import { fakeCtx } from "../_helpers.ts";
import { buildState, fixture } from "../support/verbs.ts";

/** A session's state and a way to run its verbs. */
function session() {
	const state = buildState();
	const run = (params: Parameters<typeof handle>[3]) =>
		handle(state, fakePi(), fakeCtx(fixture.root), params);
	return { state, run };
}

/** What a make answered with, failing the test with its guidance when refused. */
async function made(
	run: ReturnType<typeof session>["run"],
	params: Parameters<typeof handle>[3],
): Promise<{ id: string; path: string }> {
	const result = await run(params);
	if (!result.ok) throw new Error(result.guidance);
	return result.details as { id: string; path: string };
}

/** What a README at `path` says it branches from. */
function leadingOf(path: string): string | null | undefined {
	return parseQuestFrontMatter(readFileSync(path, "utf8"))?.frontMatter.parent;
}

/** Whose work a README at `path` says it was made for, as an address. */
function askerOf(path: string): unknown {
	return parseQuestFrontMatter(readFileSync(path, "utf8"))?.frontMatter._extra
		?.asker;
}

/**
 * The mark, as a README written before 16 December carries it: no
 * verb writes one now (verbs/orchestrate.ts).
 */
function markByHand(path: string): void {
	writeFileSync(
		path,
		readFileSync(path, "utf8").replace(
			"\n---\n",
			"\norchestrator: true\n---\n",
		),
	);
	expect(
		parseQuestFrontMatter(readFileSync(path, "utf8"))?.frontMatter
			.orchestrator,
		"the mark written by hand reads",
	).toBe(true);
}

/** A session on a hypha under a marked one, and both ids. */
async function underAMark() {
	const { state, run } = session();
	const { id: marked, path: markedAt } = await made(run, {
		action: "create",
		kind: "quest",
		title: "Marked",
	});
	markByHand(markedAt);
	const { id: under } = await made(run, {
		action: "create",
		kind: "subquest",
		title: "Under",
		parent: marked,
	});
	await run({ action: "load", id: under });
	expect(state.questId, "the one under the mark is loaded").toBe(under);
	return { state, run, marked, under };
}

describe("making a hypha from under a marked one", () => {
	it("makes one that branches from none", async () => {
		const { run } = await underAMark();

		const { path } = await made(run, { action: "create", title: "Its Own" });

		expect(leadingOf(path), "it branches from none").toBeNull();
	});

	// What the refusal guarded, on 15 November, was a cell nobody could
	// trace: one made at the top says in its own record whose work made it.
	it("says in its record which hypha's session made it", async () => {
		const { run, under } = await underAMark();

		const { path } = await made(run, { action: "create", title: "Its Own" });

		expect(askerOf(path), "it names the one its maker was on").toBe(
			under.split("-").pop(),
		);
	});

	it("makes one whose leading hypha is given as null the same way", async () => {
		const { run } = await underAMark();

		const { path } = await made(run, {
			action: "create",
			title: "Its Own",
			parent: null as unknown as string,
		});

		expect(leadingOf(path), "it branches from none").toBeNull();
	});

	it("makes one that branches from none where the session's own carries the mark", async () => {
		const { run } = session();
		const own = await made(run, {
			action: "create",
			kind: "quest",
			title: "Marked",
		});
		markByHand(own.path);

		const { path } = await made(run, { action: "create", title: "Its Own" });

		expect(leadingOf(path), "it branches from none").toBeNull();
	});

	it("makes one under the hypha it names", async () => {
		const { run, under } = await underAMark();

		const { path } = await made(run, {
			action: "create",
			kind: "sidequest",
			title: "Kept",
			parent: under,
		});

		expect(leadingOf(path), "it branches from the one named").toBe(under);
	});
});

describe("making a hypha from under no mark", () => {
	it("makes one that branches from none while another is loaded", async () => {
		const { state, run } = session();
		await made(run, { action: "create", kind: "quest", title: "Plain" });
		expect(state.questId, "one is loaded").toBeDefined();

		const { path } = await made(run, { action: "create", title: "Another" });

		expect(leadingOf(path), "it branches from none").toBeNull();
	});

	it("makes one that branches from none with nothing loaded", async () => {
		const { state, run } = session();
		expect(state.questId, "nothing is loaded").toBeFalsy();

		const { path } = await made(run, { action: "create", title: "First" });

		expect(leadingOf(path), "it branches from none").toBeNull();
	});
});
