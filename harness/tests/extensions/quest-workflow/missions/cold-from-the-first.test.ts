/**
 * A mission is kept only in words that read cold, from its first
 * statement on.
 */

import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { createQuestState } from "../../../../extensions/quest-workflow/state.ts";
import { handle } from "../../../../extensions/quest-workflow/transitions.ts";
import { mission } from "../../../../extensions/quest-workflow/verbs/mission.ts";
import { missionTold } from "../../../../extensions/quest-workflow/wiring/mission-told.ts";
import { parseQuestFrontMatter } from "../../../../lib/internal/quest/documents/frontmatter.ts";
import { fakePi } from "../../../support/fake-pi.ts";
import { createEnvGuard, fakeCtx, refused, succeeded } from "../_helpers.ts";

let tmpRoot: string;
const envGuard = createEnvGuard();

const PURPOSE = "Keep the gates green and land what passes them";
const UNTIL = "the gate runs with nobody watching it";
const UNREAD = "which nobody outside this cell can read.";
const PLAINLY =
	"Say it again in plain words: what each thing is, not its name.";
const IN_REASON = "Only the word in `reason` keeps its names.";

/**
 * The most characters a refusal runs to where it names one thing, by
 * the mycelium lead's ruling of 16 December 2026: a session in the
 * middle of its work skims a longer one.
 */
const HELD_MOST = 240;

/** The cells a machine's mesh knows, one of them by letters alone. */
const known = () => new Set(["KESTRL"]);

beforeEach(() => {
	envGuard.enter();
	tmpRoot = mkdtempSync(join(tmpdir(), "mission-cold-"));
});
afterEach(() => {
	rmSync(tmpRoot, { recursive: true, force: true });
	envGuard.leave();
});

/** A session with a hypha loaded, and what that hypha's README states. */
async function loadedHypha() {
	const state = createQuestState({ questsRoot: join(tmpRoot, "quests") });
	const run = (params: Parameters<typeof handle>[3]) =>
		handle(state, fakePi(), fakeCtx(tmpRoot), params);
	succeeded(await run({ action: "create", title: "Gate Hypha" }));
	const readme = join(state.questDir ?? "", "README.md");
	const stated = () =>
		parseQuestFrontMatter(readFileSync(readme, "utf8"))?.frontMatter._extra ??
		{};
	return { state, run, stated };
}

describe("a mission stated in words its cell coined", () => {
	it("is refused for a purpose that holds one, saying its kind and the way", async () => {
		const { run, stated } = await loadedHypha();

		const held = refused(
			await run({
				action: "mission",
				note: "Land PLAN-20261201-AAAAA1 from src/gate/run.ts",
				until: UNTIL,
			}),
		);

		expect(held.guidance).toBe(
			`⊘ The purpose can't be kept: it holds a document's id (PLAN-20261201-AAAAA1) and a path (src/gate/run.ts), ${UNREAD} ${PLAINLY}`,
		);
		expect(stated()).not.toHaveProperty("purpose");
	});

	it("is refused for what ends it, where the purpose reads cold", async () => {
		const { run, stated } = await loadedHypha();

		const held = refused(
			await run({
				action: "mission",
				note: PURPOSE,
				until: "merged, and K3STR1 told",
			}),
		);

		expect(held.guidance).toBe(
			`⊘ What ends it can't be kept: it holds a cell's address (K3STR1), ${UNREAD} ${PLAINLY}`,
		);
		expect(stated()).not.toHaveProperty("purpose");
	});

	it("is refused the same on a new word from who asked, and told the word alone keeps its names", async () => {
		const { run, stated } = await loadedHypha();
		succeeded(await run({ action: "mission", note: PURPOSE, until: UNTIL }));

		const held = refused(
			await run({
				action: "mission",
				note: "Mend `gates.ts`",
				reason: "mend the gates file",
			}),
		);

		expect(held.guidance).toBe(
			`⊘ The purpose can't be kept: it holds a path (gates.ts) and code (\`gates.ts\`), ${UNREAD} ${PLAINLY} ${IN_REASON}`,
		);
		expect(stated()).toMatchObject({ purpose: PURPOSE, "mission-changes": 0 });
	});

	it("is kept on that word once each name is said as what it is, the word whole in the Journey", async () => {
		const { run, stated } = await loadedHypha();
		succeeded(await run({ action: "mission", note: PURPOSE, until: UNTIL }));
		const word = "K3STR1: «end once K3STR1 is told the gate is green»";

		const held = refused(
			await run({
				action: "mission",
				until: "K3STR1 is told the gate is green",
				reason: word,
			}),
		);
		const kept = succeeded(
			await run({
				action: "mission",
				until: "the gate's keeper is told the gate is green",
				reason: word,
			}),
		);

		expect(held.guidance).toBe(
			`⊘ What ends it can't be kept: it holds a cell's address (K3STR1), ${UNREAD} ${PLAINLY} ${IN_REASON}`,
		);
		expect(held.guidance.length).toBeLessThanOrEqual(HELD_MOST);
		expect(kept.message).toContain("K3STR1: «end once K3STR1 is told");
		expect(stated()).toMatchObject({
			"done-when": "the gate's keeper is told the gate is green",
			"mission-changes": 1,
		});
	});

	it("is refused for a cell named by an address of letters alone, where the mesh knows it", async () => {
		const { state, stated } = await loadedHypha();
		const say = (cells?: () => ReadonlySet<string>) =>
			mission(
				state,
				{ action: "mission", note: "Land what KESTRL asked", until: UNTIL },
				{ log: [], ...(cells === undefined ? {} : { known: cells }) },
			);

		const held = refused(say(known));

		expect(held.guidance).toBe(
			`⊘ The purpose can't be kept: it holds a cell's address (KESTRL), ${UNREAD} ${PLAINLY}`,
		);
		expect(stated()).not.toHaveProperty("purpose");
		// A word of capitals alone is a word where no cell goes by it.
		succeeded(say());
	});

	it("is asked again cold of a cell whose mission names one so", async () => {
		const { state, run } = await loadedHypha();
		succeeded(
			await run({
				action: "mission",
				note: "Land what KESTRL asked",
				until: UNTIL,
			}),
		);

		const unknown = missionTold(() => state)();
		const told = missionTold(() => state, known)();

		expect(unknown).not.toContain("As stated");
		expect(told).toContain(
			" As stated its purpose holds a cell's address, which nobody outside this cell can read: state it anew now in plain words",
		);
	});
});
