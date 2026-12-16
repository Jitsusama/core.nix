/**
 * No hypha is marked as orchestrating, and a mark one still carries
 * is cleared.
 */

import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { createQuestState } from "../../../../extensions/quest-workflow/state.ts";
import { handle } from "../../../../extensions/quest-workflow/transitions.ts";
import { parseQuestFrontMatter } from "../../../../lib/internal/quest/documents/frontmatter.ts";
import { fakePi } from "../../../support/fake-pi.ts";
import { createEnvGuard, journeyOf, refused, succeeded } from "../_helpers.ts";

let tmpRoot: string;
const envGuard = createEnvGuard();

function fakeCtx() {
	return {
		cwd: tmpRoot,
		sessionManager: {
			getSessionId: () => undefined,
			isPersisted: () => false,
			getEntries: () => [],
		},
	} as unknown as Parameters<typeof handle>[2];
}

beforeEach(() => {
	envGuard.enter();
	tmpRoot = mkdtempSync(join(tmpdir(), "orchestrate-"));
});
afterEach(() => {
	rmSync(tmpRoot, { recursive: true, force: true });
	envGuard.leave();
});

async function loadedQuest() {
	const state = createQuestState({ questsRoot: join(tmpRoot, "quests") });
	const run = (params: Parameters<typeof handle>[3]) =>
		handle(state, fakePi(), fakeCtx(), params);
	succeeded(await run({ action: "create", title: "Mission Quest" }));
	const readme = join(state.questDir ?? "", "README.md");
	const marked = () =>
		parseQuestFrontMatter(readFileSync(readme, "utf8"))?.frontMatter
			.orchestrator;
	/** The mark as a README written before 16 December carries it. */
	const markByHand = () =>
		writeFileSync(
			readme,
			readFileSync(readme, "utf8").replace(
				"\n---\n",
				"\norchestrator: true\n---\n",
			),
		);
	return { state, run, marked, markByHand };
}

describe("orchestrate", () => {
	// Until 16 December it marked the hypha, and every session on a
	// hypha below named its session as the one it answered to.
	it("marks no hypha, writes nothing and names what a cell does in its place", async () => {
		const { state, run, marked } = await loadedQuest();
		const journeyBefore = journeyOf(state.questDir ?? "");

		const said = refused(await run({ action: "orchestrate" }));

		expect(marked(), "no mark is written").toBeUndefined();
		expect(journeyOf(state.questDir ?? "")).toBe(journeyBefore);
		expect(said.guidance).toContain(
			"Not marked: no session answers to one above it",
		);
		expect(said.guidance, "what a cell does in its place").toContain(
			"works-to=",
		);
		expect(said.guidance, "what clears an old mark").toContain("unorchestrate");
	});

	it("marks none that already carries the mark, and says the same", async () => {
		const { run, marked, markByHand } = await loadedQuest();
		markByHand();

		const said = refused(await run({ action: "orchestrate" }));

		expect(marked(), "the old mark is left for unorchestrate").toBe(true);
		expect(said.guidance).toContain("Not marked");
	});
});

describe("unorchestrate", () => {
	it("clears a mark a hypha still carries, and journals it", async () => {
		const { state, run, marked, markByHand } = await loadedQuest();
		markByHand();
		expect(marked(), "the mark written by hand reads").toBe(true);

		succeeded(await run({ action: "unorchestrate" }));

		expect(marked()).toBeUndefined();
		expect(journeyOf(state.questDir ?? "")).toContain(
			"Its orchestrator mark is cleared",
		);
	});

	it("says so and writes nothing where there is no mark", async () => {
		const { run } = await loadedQuest();

		const said = succeeded(await run({ action: "unorchestrate" }));

		expect(said.message).toContain("nothing to clear");
	});

	it("refuses a document: only a hypha carries a mark", async () => {
		const { state, run } = await loadedQuest();
		succeeded(await run({ action: "think", kind: "plan", note: "x" }));
		succeeded(await run({ action: "draft", title: "A Plan" }));

		refused(await run({ action: "unorchestrate", id: state.documentId ?? "" }));
	});
});
