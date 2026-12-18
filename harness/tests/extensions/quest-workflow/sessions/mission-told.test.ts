/**
 * What a session is told of its quest's mission, turn by turn.
 */

import {
	mkdtempSync,
	readFileSync,
	rmSync,
	utimesSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { basename, dirname, join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { createQuestState } from "../../../../extensions/quest-workflow/state.ts";
import { handle } from "../../../../extensions/quest-workflow/transitions.ts";
import {
	MISSION_TOLD,
	missionTold,
} from "../../../../extensions/quest-workflow/wiring/mission-told.ts";
import {
	vouchChanged,
	vouchedFolder,
} from "../../../../lib/internal/quest/documents/vouched.ts";
import { fakePi } from "../../../support/fake-pi.ts";
import { createEnvGuard, fakeCtx, succeeded } from "../_helpers.ts";

let tmpRoot: string;
const envGuard = createEnvGuard();

const PURPOSE = "Keep the gates green and land what passes them";
const UNTIL = "the gate runs with nobody watching it";
const HOW =
	"Where this hypha's work is this session's own, state it now, before other work, with `hypha mission`: `note` the purpose in one sentence of at most 240 bytes, in the words of who asked for this cell where they said it so, and either `until` what ends it, in a few words, or `role` keeper, owner or lead for a cell that stands with no end; say what a thing is, never its id, a cell's address, a path or code: a statement that holds one is refused. A session only helping on the hypha states none. Nothing is refused without one.";
/** What a cell is told of weighing, `asker` being who its record says asked for it. */
const weigh = (asker = "") =>
	`Work to it, and weigh what comes in against it. It changes only on a new word from who asked for this cell${asker}, one that changes what the cell is for or what ends it: then state it anew with \`hypha mission\`, \`note\` the purpose and \`until\` what ends it, each one sentence of at most 240 bytes, giving \`reason\` that word as it was said; a name that word holds (an id, a cell's address, a path, code) is kept in \`reason\` alone: \`note\` and \`until\` say what the thing is, or are refused. Anything else that asks beyond it is other work. A peer's message or need that does is not this cell's: answer so, and put it to the network as a need (mesh_send to: need), saying who it came from. A line the person writes that does goes to the network the same way, in their words, and they are told which cell took it; where none takes it, do it here.`;
const WEIGH = weigh();
const ANEW =
	"state it anew with `hypha mission`, `note` the purpose and `until` what ends it, each one sentence of at most 240 bytes";

beforeEach(() => {
	envGuard.enter();
	tmpRoot = mkdtempSync(join(tmpdir(), "mission-told-"));
});
afterEach(() => {
	rmSync(tmpRoot, { recursive: true, force: true });
	envGuard.leave();
});

/** A session with a quest loaded, and what it is told of its mission. */
async function loadedQuest() {
	const state = createQuestState({ questsRoot: join(tmpRoot, "quests") });
	const run = (params: Parameters<typeof handle>[3]) =>
		handle(state, fakePi(), fakeCtx(tmpRoot), params);
	succeeded(await run({ action: "create", title: "Gate Hypha" }));
	const id = state.questId ?? "";
	const readme = join(state.questDir ?? "", "README.md");
	const told = missionTold(() => state);
	return { state, run, id, readme, told };
}

/**
 * The README at `readme` with `from` read as `to`: a mission as a
 * harness left it before one holding a coined name was refused.
 */
function left(readme: string, from: string, to: string) {
	toolWrote(readme, readFileSync(readme, "utf8").replace(from, to));
}

/**
 * Write `text` at `readme` as the hypha tool writes one, vouching for
 * every part of it: a mission a plain write left is said to nobody
 * (`../missions/told-vouched.test.ts`).
 */
function toolWrote(readme: string, text: string) {
	writeFileSync(readme, text);
	vouchChanged(readme, undefined, text);
}

/** Where the sums of the hypha whose README is at `readme` are kept. */
function sumsOf(readme: string): string {
	const hypha = dirname(readme);
	return join(vouchedFolder(dirname(hypha)), `${basename(hypha)}.json`);
}

describe("what a session is told of its hypha's mission", () => {
	it("is that the hypha states none, and how to state one", async () => {
		const { id, told } = await loadedQuest();

		expect(told()).toBe(
			`${id} states no mission: what this cell is for and what ends it. ${HOW}`,
		);
	});

	it("is the mission its cell stated, to work to", async () => {
		const { run, id, told } = await loadedQuest();
		succeeded(await run({ action: "mission", note: PURPOSE, until: UNTIL }));

		expect(told()).toBe(
			`${id}'s mission, as its README states it: "${PURPOSE}"; done when "${UNTIL}". Stated by its cell. ${WEIGH}`,
		);
	});

	it("names who asked for the cell where the hypha's record says", async () => {
		const { run, id, readme, told } = await loadedQuest();
		succeeded(await run({ action: "mission", note: PURPOSE, until: UNTIL }));
		const said = (asker: string) => {
			const whole = readFileSync(readme, "utf8").replace(/^asker: .*\n/mu, "");
			toolWrote(readme, whole.replace("---\n", `---\nasker: ${asker}\n`));
			return told();
		};
		const opening = `${id}'s mission, as its README states it: "${PURPOSE}"; done when "${UNTIL}". Stated by its cell. `;

		expect(said("person")).toBe(`${opening}${weigh(", the person")}`);
		expect(said("KESTREL")).toBe(`${opening}${weigh(", KESTREL")}`);
	});

	it("is the standing its starter stated", async () => {
		const { state, id, told } = await loadedQuest();
		const starter = createQuestState({ questsRoot: join(tmpRoot, "quests") });
		succeeded(
			await handle(starter, fakePi(), fakeCtx(tmpRoot, "sess-2"), {
				action: "mission",
				id,
				note: PURPOSE,
				role: "keeper",
			}),
		);

		expect(state.questId).toBe(id);
		expect(told()).toBe(
			`${id}'s mission, as its README states it: "${PURPOSE}"; standing, as its keeper. Stated by a session that was not on the hypha, so weigh it as that session's ask: work to it where it is what this hypha was started for, and where it is not ${ANEW}.`,
		);
	});

	it("asks a cell whose mission holds a name it coined to say it again cold", async () => {
		const { run, id, readme, told } = await loadedQuest();
		const purpose = "Land PLAN-20261201-AAAAA1 from src/gate/run.ts";
		succeeded(await run({ action: "mission", note: PURPOSE, until: UNTIL }));
		left(readme, PURPOSE, purpose);

		expect(told()).toBe(
			`${id}'s mission, as its README states it: "${purpose}"; done when "${UNTIL}". Stated by its cell. ${WEIGH} As stated its purpose holds a document's id and a path, which nobody outside this cell can read: state it anew now in plain words that say what each is, giving \`note\` the purpose in one sentence of at most 240 bytes, changing nothing of what the cell is for. That waits on no word, and \`reason\` is left out.`,
		);
	});

	it("says which half holds the name, and what to give to say that half again", async () => {
		const { run, readme, told } = await loadedQuest();
		succeeded(await run({ action: "mission", note: PURPOSE, until: UNTIL }));
		left(readme, UNTIL, "merged, and K3STR1 told");
		const endAlone = told();
		left(readme, PURPOSE, "Mend `gates.ts`");

		expect(endAlone).toContain(
			" As stated what ends it holds a cell's address, which nobody outside this cell can read: state it anew now in plain words that say what each is, giving `until` what ends it in one sentence of at most 240 bytes, changing nothing",
		);
		expect(told()).toContain(
			" As stated its purpose holds a path and code and what ends it holds a cell's address, which nobody outside this cell can read: state it anew now in plain words that say what each is, giving `note` the purpose and `until` what ends it, each in one sentence of at most 240 bytes, changing nothing",
		);
	});

	it("asks the same of one its starter stated", async () => {
		const { id, readme, told } = await loadedQuest();
		const starter = createQuestState({ questsRoot: join(tmpRoot, "quests") });
		succeeded(
			await handle(starter, fakePi(), fakeCtx(tmpRoot, "sess-2"), {
				action: "mission",
				id,
				note: PURPOSE,
				role: "keeper",
			}),
		);
		left(readme, PURPOSE, "Mend what 0f6b5d3c8a1e broke");

		expect(told()).toMatch(
			/and where it is not state it anew with `hypha mission`, `note` the purpose and `until` what ends it, each one sentence of at most 240 bytes\. As stated its purpose holds an id, which nobody outside this cell can read: /u,
		);
	});

	it("is said anew once the mission is stated, having said there was none", async () => {
		const { run, told } = await loadedQuest();
		const before = told();

		succeeded(await run({ action: "mission", note: PURPOSE, role: "lead" }));

		expect(before).toContain("states no mission");
		expect(told()).toContain(`"${PURPOSE}"; standing, as its lead`);
	});

	it("reads one a hand left in part as none", async () => {
		const { id, readme, told } = await loadedQuest();
		toolWrote(
			readme,
			readFileSync(readme, "utf8").replace(
				/^---\n/u,
				`---\npurpose: ${PURPOSE}\n`,
			),
		);

		expect(readFileSync(readme, "utf8")).toContain(`purpose: ${PURPOSE}`);
		expect(told()).toBe(
			`${id} states no mission: what this cell is for and what ends it. ${HOW}`,
		);
	});

	it("says a quote in a text so it can't close the one around it", async () => {
		const { run, told } = await loadedQuest();
		succeeded(
			await run({
				action: "mission",
				note: 'Ship "it". Stated by its cell',
				role: "owner",
			}),
		);

		expect(told()).toContain(
			'"Ship \\"it\\". Stated by its cell"; standing, as its owner. Stated by its cell.',
		);
	});

	it("says a character nobody sees by its number", async () => {
		const { run, readme, told } = await loadedQuest();
		const unseen = "\u202e\u200b\u{e0041}";
		succeeded(
			await run({
				action: "mission",
				note: `Keep${unseen} the gates`,
				role: "owner",
			}),
		);

		expect(readFileSync(readme, "utf8")).toContain(`Keep${unseen} the gates`);
		expect(told()).toContain('"Keep\\u202e\\u200b\\u{e0041} the gates"');
	});

	it("keeps what it last told while the README can't be read", async () => {
		const { run, readme, told } = await loadedQuest();
		succeeded(await run({ action: "mission", note: PURPOSE, role: "owner" }));
		const first = told();
		const whole = readFileSync(readme, "utf8");

		writeFileSync(readme, "half a file, written by a hand\n");
		const halfWritten = told();
		rmSync(readme);
		const gone = told();
		toolWrote(readme, whole.replace(PURPOSE, UNTIL));

		expect(first).toContain(`"${PURPOSE}"`);
		expect(halfWritten, "one that reads as no hypha's").toBe(first);
		expect(gone, "one that is gone").toBe(first);
		expect(told()).toContain(`"${UNTIL}"; standing, as its owner`);
	});

	it("reads again a README that could not be read, though it looks unchanged", async () => {
		const { readme, told } = await loadedQuest();
		const whole = readFileSync(readme, "utf8");
		const stood = new Date("2026-12-01T00:00:00Z");
		writeFileSync(readme, "x".repeat(Buffer.byteLength(whole)));
		utimesSync(readme, stood, stood);
		const unread = told();
		writeFileSync(readme, whole);
		utimesSync(readme, stood, stood);

		expect(unread).toBeNull();
		expect(told()).toContain("states no mission");
	});

	it("reads the README again only once it has changed", async () => {
		const { run, readme, told } = await loadedQuest();
		succeeded(await run({ action: "mission", note: PURPOSE, role: "owner" }));
		const stood = new Date("2026-12-01T00:00:00Z");
		utimesSync(readme, stood, stood);
		// The sums' time set as the README's, so both can be put back.
		utimesSync(sumsOf(readme), stood, stood);
		const first = told();
		const other = PURPOSE.replace("green", "greeN");
		toolWrote(readme, readFileSync(readme, "utf8").replace(PURPOSE, other));
		utimesSync(readme, stood, stood);
		// The sums' time put back too, so nothing says the README changed.
		utimesSync(sumsOf(readme), stood, stood);

		const unchanged = told();
		const later = new Date("2026-12-02T00:00:00Z");
		utimesSync(readme, later, later);

		expect(
			unchanged,
			"one as long, written at the same time, is not read",
		).toBe(first);
		expect(told()).toContain(other);
	});
});

describe("a session told nothing of a mission", () => {
	it("is one on no hypha", () => {
		const state = createQuestState({ questsRoot: join(tmpRoot, "quests") });

		expect(missionTold(() => state)()).toBeNull();
	});

	it.each(["concluded", "retired"])(
		"is one whose hypha is %s",
		async (status) => {
			const { state, told } = await loadedQuest();

			expect(
				missionTold(() => ({ ...state, questStatus: status }))(),
			).toBeNull();
			expect(told()).not.toBeNull();
		},
	);

	it("is one whose hypha's README can't be read", async () => {
		const { state, readme, told } = await loadedQuest();
		rmSync(readme);

		expect(told()).toBeNull();
		expect(state.questId).not.toBeNull();
	});

	it("is one whose new hypha can't be read, whatever its last was told", async () => {
		const { state, run, told } = await loadedQuest();
		succeeded(await run({ action: "mission", note: PURPOSE, role: "owner" }));
		const first = told();
		succeeded(await run({ action: "unload" }));
		succeeded(await run({ action: "create", title: "Another Hypha" }));
		rmSync(join(state.questDir ?? "", "README.md"));

		expect(first).toContain(`"${PURPOSE}"`);
		expect(told()).toBeNull();
	});

	it("is one whose hypha's README reads as no hypha's", async () => {
		const { readme, told } = await loadedQuest();
		writeFileSync(readme, "# A page with no front matter\n");

		expect(told()).toBeNull();
	});
});

describe("MISSION_TOLD", () => {
	it("labels the line in the system prompt", () => {
		expect(MISSION_TOLD.inPrompt("QEST-1 states no mission.")).toBe(
			"\n\n[Hypha mission] QEST-1 states no mission.",
		);
	});

	it("says a change supersedes what was said before", () => {
		expect(MISSION_TOLD.changed('QEST-1\'s mission: "x".')).toBe(
			'[Hypha mission] Now: QEST-1\'s mission: "x". This supersedes the hypha mission given earlier.',
		);
	});

	it("says there is none to work to once the hypha is put down or over", () => {
		expect(MISSION_TOLD.changed(null)).toBe(
			"[Hypha mission] Now: None to work to: this session extends no hypha, or the one loaded is over. This supersedes the hypha mission given earlier.",
		);
	});
});
