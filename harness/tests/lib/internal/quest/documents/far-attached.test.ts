/**
 * What a session names beneath a hypha another machine keeps, through
 * the tool's `show` as a session calls it: a document read in one
 * call, the list of what the hypha attaches, and one attachment, said
 * whole where it is short and outlined where it is long; and the
 * reading of the list a node answers.
 */

import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { createQuestState } from "../../../../../extensions/quest-workflow/state.ts";
import {
	type FarAsk,
	showFar,
} from "../../../../../extensions/quest-workflow/verbs/far/far.ts";
import { refuse } from "../../../../../lib/core/quest/verbs/shared.ts";
import { clearDiscoveryCache } from "../../../../../lib/internal/quest/discovery/discovery.ts";
import {
	attachedIn,
	attachedName,
} from "../../../../../lib/internal/quest/documents/far-attached.ts";
import type { Hypha, HyphaRecord } from "../../../../../lib/mesh/hyphae.ts";
import {
	refused,
	succeeded,
} from "../../../../extensions/quest-workflow/_helpers.ts";

const QUEST = "QEST-20261122-1OGSE7";
const PLAN = "PLAN-20261204-HB87SW";
const PLAN_TEXT = ["# The Order of Work", "", "Lay the image.", ""].join("\n");
const CHART = "attachments/chart.md";
const COUNTS = "attachments/runs/counts.json";
const LONG = "attachments/long-notes.md";
const LONG_TEXT = [
	"# Notes",
	"",
	"## Kept",
	"",
	"The seat stays.",
	"",
	"## Filler",
	"",
	"word ".repeat(6_000),
	"",
].join("\n");

/** The list a node answers for a hypha's attachments, a line a file. */
const listing = (names: readonly string[], unsaid = 0, past = 0) =>
	[
		...names.map((name) => JSON.stringify({ name, bytes: 1_200 })),
		JSON.stringify({ unsaid, past }),
		"",
	].join("\n");

const record = (): HyphaRecord => ({
	id: QUEST,
	title: "Keep Every Cell Moving",
	documents: [{ name: "README.md", size: 120 }],
	more: 0,
});

/** The room's own refusal of an id its files hold nothing by. */
const NONE = refuse("No hypha or document has the id named.");

/** A node answering each document from `texts`, and what it was asked. */
function node(texts: Record<string, string | Hypha>) {
	const asked: (readonly [string, string | undefined])[] = [];
	const ask: FarAsk = (quest, document) => {
		asked.push([quest, document]);
		const text = document === undefined ? undefined : texts[document];
		if (typeof text === "object") return Promise.resolve(text);
		return Promise.resolve({
			record: record(),
			from: "kestrel",
			...(text === undefined ? {} : { document: { said: text } }),
		});
	};
	return { ask, asked };
}

/** A node keeping the hypha's plan and what it attaches. */
const keeping = () =>
	node({
		[`plans/${PLAN}.md`]: PLAN_TEXT,
		attachments: listing([CHART, COUNTS, LONG, "attachments/../README.md"], 2),
		[CHART]: "# A Chart\n\n## Bars\n\nThree bars.\n",
		[COUNTS]: '{"runs": 3}\n',
		[LONG]: LONG_TEXT,
	});

let session = createQuestState({ questsRoot: "/nowhere" });
beforeEach(() => {
	session = createQuestState({ questsRoot: "/nowhere" });
});

/** `show` of `id` through `ask`, as a room with nothing by the id calls it. */
const show = (
	ask: FarAsk,
	id: string,
	more: { readonly title?: string; readonly query?: string } = {},
) =>
	showFar(session, { action: "show", id, ...more }, NONE, ask, undefined, () =>
		Promise.resolve([{ quest: QUEST, addresses: [], at: "" }]),
	);

describe("a document named beneath a hypha another machine keeps", () => {
	it("is read in one call, its hypha never shown", async () => {
		const { ask, asked } = keeping();

		const shown = succeeded(await show(ask, `${QUEST}/${PLAN}`));

		expect(asked).toEqual([[QUEST, `plans/${PLAN}.md`]]);
		expect(shown.message).toContain(`${PLAN}: The Order of Work`);
		expect(shown.message).toContain(
			"kept on kestrel and read through this room's node",
		);
	});

	it("is read by its hypha's tag as by its long id", async () => {
		const { ask, asked } = keeping();

		const shown = succeeded(await show(ask, `1OGSE7/${PLAN}`));

		expect(asked).toEqual([[QUEST, `plans/${PLAN}.md`]]);
		expect(shown.message).toContain(`${PLAN}: The Order of Work`);
	});

	it("says the node gave no text of one the hypha doesn't hold", async () => {
		const { ask } = keeping();

		const answer = refused(await show(ask, `${QUEST}/PLAN-20261204-ABSENT`));

		expect(answer.guidance).toContain(
			`This room's node answered for ${QUEST} with no text of plans/PLAN-20261204-ABSENT.md.`,
		);
	});
});

describe("what a hypha another machine keeps attaches", () => {
	it("is listed with each file's size and the id that shows it", async () => {
		const { ask, asked } = keeping();

		const shown = succeeded(await show(ask, `${QUEST}/attachments`));

		expect(asked).toEqual([[QUEST, "attachments"]]);
		expect(shown.message.split("\n")).toEqual([
			`${QUEST} attaches 6 files, kept on kestrel and read through this room's node, with their sizes in bytes:`,
			`- ${CHART} (1,200): show it with id ${QUEST}/${CHART}`,
			`- ${COUNTS} (1,200): show it with id ${QUEST}/${COUNTS}`,
			`- ${LONG} (1,200): show it with id ${QUEST}/${LONG}`,
			"- and 3 more, not named here.",
		]);
	});

	it("is said whole where it is short, whatever kind of file it is", async () => {
		const { ask, asked } = keeping();

		const shown = succeeded(await show(ask, `1OGSE7/${COUNTS}`));

		expect(asked).toEqual([[QUEST, COUNTS]]);
		expect(shown.message).toBe(
			`${COUNTS} of ${QUEST}, 12 bytes, kept on kestrel and read through this room's node:\n\n{"runs": 3}\n`,
		);
		expect(shown.details).toMatchObject({ far: QUEST, readOnly: true });
	});

	it("is outlined where it is long, and read a section at a time", async () => {
		const { ask } = keeping();

		const outline = succeeded(await show(ask, `${QUEST}/${LONG}`));
		const section = succeeded(
			await show(ask, `${QUEST}/${LONG}`, { title: "Kept" }),
		);

		expect(outline.message).toContain("Sections, each with its size in bytes");
		expect(outline.message).toContain("- Kept (");
		expect(outline.message).not.toContain("word word");
		expect(section.message).toContain("The seat stays.");
	});

	it("reads one section of a short one where a call names it", async () => {
		const { ask } = keeping();

		const section = succeeded(
			await show(ask, `${QUEST}/${CHART}`, { title: "Bars" }),
		);

		expect(section.message).toContain("Three bars.");
		expect(section.message).toContain(`${QUEST}/${CHART}, section`);
	});

	it("says why one stays on the machine that keeps it", async () => {
		const { ask } = node({
			[CHART]: { record: record(), document: { kept: "Token" } },
		});

		const answer = refused(await show(ask, `${QUEST}/${CHART}`));

		expect(answer.guidance).toContain(
			`${CHART} of ${QUEST} stays on the machine that keeps it: it holds something shaped like a token.`,
		);
	});

	it("says its node's own no, and how the list is read, of one the hypha doesn't attach", async () => {
		const refusing = node({ [CHART]: { refused: "no hypha names it" } });
		const silent = node({});

		const told = refused(await show(refusing.ask, `${QUEST}/${CHART}`));
		const untold = refused(await show(silent.ask, `${QUEST}/${CHART}`));

		expect(told.guidance).toContain(
			`This room's files hold no ${QUEST}/${CHART}, and its node says: no hypha names it`,
		);
		expect(untold.guidance).toContain(
			`\`show\` with id ${QUEST}/attachments lists what it attaches.`,
		);
	});

	it("asks its node nothing for a name that is no document's id and no attachment", async () => {
		const { ask, asked } = keeping();

		const answers = [
			await show(ask, `${QUEST}/notes.md`),
			await show(ask, `${QUEST}/attachments/../README.md`),
			await show(ask, `${QUEST}/attachments/`),
		].map((answer) => refused(answer).guidance);

		expect(asked).toEqual([]);
		for (const guidance of answers) {
			expect(guidance).toContain(
				"Beneath a hypha another machine keeps, `show` reads a document by its id, `attachments` for the list of what it attaches, or one of those by the name the list gives.",
			);
		}
	});

	it("is named where the hypha's record is shown", async () => {
		const { ask } = node({ "README.md": "# Keep Every Cell Moving\n" });

		const shown = succeeded(await show(ask, QUEST));

		expect(shown.message).toContain(
			`What it attaches is listed by \`show\` with id ${QUEST}/attachments.`,
		);
	});
});

describe("a hypha this machine's own files hold, named with something beneath it", () => {
	let root = "";
	beforeEach(() => {
		root = mkdtempSync(join(tmpdir(), "far-attached-"));
		mkdirSync(join(root, QUEST));
		writeFileSync(
			join(root, QUEST, "README.md"),
			[
				"---",
				`id: ${QUEST}`,
				"kind: quest",
				"parent: null",
				"status: active",
				"priority: active",
				"rank: 1",
				"started: 2026-11-22",
				"updated: 2026-11-22",
				"aliases: []",
				"sessions: []",
				"---",
				"",
				"# Keep Every Cell Moving",
				"",
			].join("\n"),
		);
		clearDiscoveryCache();
		session = createQuestState({ questsRoot: root });
	});
	afterEach(() => {
		rmSync(root, { recursive: true, force: true });
		clearDiscoveryCache();
	});

	it("is read from its own files, its node asked nothing", async () => {
		const { ask, asked } = keeping();
		mkdirSync(join(root, QUEST, "attachments"));
		writeFileSync(join(root, QUEST, "attachments", "here.md"), "held\n");

		const listed = succeeded(await show(ask, `${QUEST}/attachments`));

		expect(asked).toEqual([]);
		expect(listed.message).toContain(
			`${QUEST} attaches 1 file, kept on this machine under `,
		);
		expect(listed.message).toContain(
			`- attachments/here.md (5): show it with id ${QUEST}/attachments/here.md`,
		);
	});
});

describe("a node's list of what a hypha attaches", () => {
	it("names each file with its size and counts those it leaves out", () => {
		expect(attachedIn(listing([CHART, COUNTS], 2, 1))).toEqual({
			files: [
				{ name: CHART, bytes: 1_200 },
				{ name: COUNTS, bytes: 1_200 },
			],
			unnamed: 3,
		});
	});

	it("passes over a line that names no file and counts none left out where it ends on no count", () => {
		const list = ["not json", '{"bytes": 4}', `{"name": "${CHART}"}`].join(
			"\n",
		);

		expect(attachedIn(list)).toEqual({
			files: [{ name: CHART, bytes: 0 }],
			unnamed: 0,
		});
	});

	it("takes as a node's name the list itself or a plain path beneath it", () => {
		expect(attachedName("attachments")).toBe("attachments");
		expect(attachedName(COUNTS)).toBe(COUNTS);
		expect(attachedName("attachments/")).toBeUndefined();
		expect(attachedName("attachments/../README.md")).toBeUndefined();
		expect(attachedName("plans/chart.md")).toBeUndefined();
		expect(attachedName(`attachments/${"a".repeat(250)}`)).toBeUndefined();
	});
});
