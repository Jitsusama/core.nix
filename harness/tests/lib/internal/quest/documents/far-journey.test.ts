/**
 * Words searched in a hypha another machine keeps, through the tool's
 * `show` as a session calls it: `show` with a
 * `query` no item reads asks the node for the hypha's Journey files
 * too, names the file beside each line found, and says what of the
 * Journey it did not read and how a session reads it.
 */

import { beforeEach, describe, expect, it } from "vitest";
import { createQuestState } from "../../../../../extensions/quest-workflow/state.ts";
import {
	type FarAsk,
	showFar,
} from "../../../../../extensions/quest-workflow/verbs/far/far.ts";
import { refuse } from "../../../../../lib/core/quest/verbs/shared.ts";
import type { Hypha, HyphaRecord } from "../../../../../lib/mesh/hyphae.ts";
import {
	refused,
	succeeded,
} from "../../../../extensions/quest-workflow/_helpers.ts";

const QUEST = "QEST-20261122-1OGSE7";
const PLAN = "PLAN-20261204-HB87SW";
const README = [
	"---",
	`id: ${QUEST}`,
	"status: active",
	"---",
	"# Keep Every Cell Moving",
	"",
	"## Summary",
	"",
	"What the velocity cell holds.",
	"",
	"## Milestones",
	"",
	"- [ ] Second thing",
	"",
].join("\n");
const PLAN_TEXT = ["# The Order of Work", "", "Lay the image.", ""].join("\n");

const NEWER = "attachments/journey/2026-12-17-from-kestrel.md";
const OLDER = "attachments/journey/2026-12-16-from-osprey.md";
const FILES: Record<string, string> = {
	[NEWER]: [
		"# Journey",
		"",
		"- **2026-12-17 09:40 +00:00**: Chose the node's own socket.",
		"- **2026-12-17 08:02 +00:00**: Read the plan again.",
		"",
	].join("\n"),
	[OLDER]: [
		"# Journey",
		"",
		"- **2026-12-16 21:15 -05:00**: The socket was refused twice.",
		"",
	].join("\n"),
};

/** The list a node answers for a hypha's attachments, a line a file. */
const listing = (names: readonly string[], unsaid = 0, past = 0) =>
	[
		...names.map((name) => JSON.stringify({ name, bytes: 120 })),
		JSON.stringify({ unsaid, past }),
		"",
	].join("\n");

/** How every answer that read less than the whole Journey ends. */
const RECALL =
	"`mesh_recall` with the words sought names each record that says them, with the passage.";

const record = (documents = ["README.md"]): HyphaRecord => ({
	id: QUEST,
	title: "Keep Every Cell Moving",
	documents: documents.map((name) => ({ name, size: 120 })),
	more: 0,
});

/** The room's own refusal of an id its files hold nothing by. */
const NONE = refuse(`No hypha with id "${QUEST}".`);

/** A node answering each document from `texts`, and what it was asked. */
function node(
	texts: Record<string, string | Hypha>,
	documents: string[] = ["README.md"],
) {
	const asked: (string | undefined)[] = [];
	const ask: FarAsk = (_, document) => {
		asked.push(document);
		const text = document === undefined ? undefined : texts[document];
		if (typeof text === "object") return Promise.resolve(text);
		return Promise.resolve({
			record: record(documents),
			...(text === undefined ? {} : { document: { said: text } }),
		});
	};
	return { ask, asked };
}

/** A node keeping the hypha's README and both days of its Journey. */
const keeping = () =>
	node({
		"README.md": README,
		attachments: listing(["attachments/notes.md", OLDER, NEWER]),
		...FILES,
	});

let session = createQuestState({ questsRoot: "/nowhere" });
beforeEach(() => {
	session = createQuestState({ questsRoot: "/nowhere" });
});

const show = (ask: FarAsk, query: string, id = QUEST) =>
	showFar(session, { action: "show", id, query }, NONE, ask);

describe("words searched in a hypha kept on another machine", () => {
	it("finds them in its Journey's files, the newest day first, naming each line's file", async () => {
		const { ask, asked } = keeping();

		const shown = succeeded(await show(ask, "socket"));

		expect(asked).toEqual(["README.md", "attachments", NEWER, OLDER]);
		expect(shown.message).toContain(
			`${QUEST}: No line of the README holds "socket", and no item reads it.`,
		);
		expect(shown.message).toContain(
			"Its Journey, 2 lines holding it, the newest day first, kept on another machine and read through this room's node, each numbered as its file counts them:",
		);
		expect(shown.message).toContain(
			`${NEWER}:\n- 3, 2026-12-17 09:40 +00:00: Chose the node's own socket.`,
		);
		expect(shown.message).toContain(
			`${OLDER}:\n- 3, 2026-12-16 21:15 -05:00: The socket was refused twice.`,
		);
		expect(shown.message).not.toContain("not read");
		expect(shown.details).toMatchObject({ far: QUEST, readOnly: true });
		expect(shown.details?.journey).toHaveLength(2);
	});

	it("lists its README's lines and then its Journey's", async () => {
		const { ask } = keeping();

		const shown = succeeded(await show(ask, "plan|velocity"));

		const readme = shown.message.indexOf("What the velocity cell holds.");
		const journey = shown.message.indexOf("Read the plan again.");
		expect(readme).toBeGreaterThan(-1);
		expect(journey).toBeGreaterThan(readme);
	});

	it("finds them in its README's front matter", async () => {
		const { ask } = keeping();

		const shown = succeeded(await show(ask, "status"));

		expect(shown.message).toContain(
			"- 3, under its front matter: status: active",
		);
	});

	it("refuses words neither holds, saying it read both", async () => {
		const { ask } = keeping();

		const result = refused(await show(ask, "nowhere"));

		expect(result.guidance).toContain(
			"No line holds it either, nor does its Journey.",
		);
	});

	it("reads the whole Journey file its record names, after each day's", async () => {
		const { ask, asked } = node(
			{
				"README.md": README,
				attachments: listing([NEWER]),
				...FILES,
				"JOURNEY.md": "# Journey\n\n- **2026-11-30**: An older socket.\n",
			},
			["JOURNEY.md", "README.md"],
		);

		const shown = succeeded(await show(ask, "socket"));

		expect(asked).toEqual(["README.md", "attachments", NEWER, "JOURNEY.md"]);
		expect(shown.message).toContain(
			"JOURNEY.md:\n- 3, 2026-11-30: An older socket.",
		);
	});

	it("asks for each file of the Journey once, the former whole file last, and for no other attachment", async () => {
		const former = "attachments/journey.md";
		const { ask, asked } = node({
			"README.md": README,
			attachments: [
				"no line of JSON",
				JSON.stringify({ name: "attachments/journey/lines.md", bytes: 9 }),
				listing([NEWER, former, NEWER]),
			].join("\n"),
			...FILES,
			[former]: "# Journey\n\n- **2026-10-02**: The first socket.\n",
		});

		const shown = succeeded(await show(ask, "socket"));

		expect(asked).toEqual(["README.md", "attachments", NEWER, former]);
		expect(shown.message).toContain("Its Journey, 2 lines holding it,");
		expect(shown.message).toContain(
			`${former}:\n- 3, 2026-10-02: The first socket.`,
		);
		expect(shown.message).not.toContain("not read");
	});

	it("says a hypha with no file of a Journey holds the words nowhere", async () => {
		const { ask, asked } = node({
			"README.md": README,
			attachments: listing(["attachments/notes.md"]),
		});

		const result = refused(await show(ask, "socket"));

		expect(asked).toEqual(["README.md", "attachments"]);
		expect(result.guidance).toContain(
			"No line holds it either, nor does its Journey.",
		);
	});

	it("ends as the call's stop does where an ask is stopped", async () => {
		const { ask } = keeping();
		const stopping: FarAsk = (quest, document) =>
			document === NEWER
				? Promise.reject(new Error("stopped"))
				: ask(quest, document);

		await expect(show(stopping, "socket")).rejects.toThrow("stopped");
	});

	it("asks for no Journey where an item reads the words", async () => {
		const { ask, asked } = keeping();

		const shown = succeeded(await show(ask, "Second thing"));

		expect(asked).toEqual(["README.md"]);
		expect(shown.message).toContain("- [ ] Second thing");
	});

	it("says where the Journey is searched when its plan holds no such line", async () => {
		const { ask, asked } = node(
			{ "README.md": README, [`plans/${PLAN}.md`]: PLAN_TEXT },
			["README.md", `plans/${PLAN}.md`],
		);
		await showFar(session, { action: "show", id: QUEST }, NONE, ask);

		const result = refused(await show(ask, "socket", PLAN));

		expect(asked).toEqual(["README.md", `plans/${PLAN}.md`]);
		expect(result.guidance).toContain(
			`No line holds it either. Its hypha's Journey is searched by \`show\` with \`id\` ${QUEST} and the same \`query\`.`,
		);
	});
});

describe("a Journey the node did not give", () => {
	const UNLISTED = `This room's node gave no list of its attachments, where its Journey is kept (the quest's hypha names no such document), so its Journey was not read: ${RECALL}`;

	/** A node from before a hypha's attachments were listed. */
	const unlisting = () =>
		node({
			"README.md": README,
			attachments: { refused: "the quest's hypha names no such document" },
		});

	it("says so beside the README's lines, and the way to read it", async () => {
		const { ask } = unlisting();

		const shown = succeeded(await show(ask, "velocity"));

		expect(shown.message).toContain("What the velocity cell holds.");
		expect(shown.message).toContain(UNLISTED);
		expect(shown.details).toMatchObject({ journey: [], unread: UNLISTED });
	});

	it("refuses words the README doesn't hold, saying its Journey was not read", async () => {
		const { ask } = unlisting();

		const result = refused(await show(ask, "socket"));

		expect(result.guidance).toContain(
			`No line of its README holds it either. ${UNLISTED}`,
		);
		expect(result.guidance).not.toContain("nor does its Journey");
	});

	it("says a list kept where it is, and why", async () => {
		const { ask } = node({
			"README.md": README,
			attachments: { record: record(), document: { kept: "Home" } },
		});

		const result = refused(await show(ask, "socket"));

		expect(result.guidance).toContain(
			"gave no list of its attachments, where its Journey is kept (its hypha keeps its documents at home), so",
		);
	});

	it("asks for the forty newest files and counts the rest as not read", async () => {
		const day = (at: number) => String(at + 1).padStart(2, "0");
		const from = (machine: string, length: number) =>
			Array.from(
				{ length },
				(_, at) => `attachments/journey/2026-12-${day(at)}-from-${machine}.md`,
			);
		const days = [...from("kestrel", 31), ...from("osprey", 12)];
		const texts = Object.fromEntries(
			days.map((name) => [name, "# Journey\n\n- **2026-12-01**: A socket.\n"]),
		);
		const { ask, asked } = node({
			"README.md": README,
			attachments: listing(days),
			...texts,
		});

		const shown = succeeded(await show(ask, "socket"));

		expect(asked.slice(2)).toEqual([...days].sort().reverse().slice(0, 40));
		expect(shown.message).toContain("Its Journey, 40 lines holding it,");
		expect(shown.message).toContain("And 20 more, stored in $.journey");
		expect(shown.message).toContain(
			`This room's node gave 40 of the 43 Journey files it names: it is asked for no more than the 40 newest in one search. The rest of its Journey was not read: ${RECALL}`,
		);
		expect(shown.details?.journey).toHaveLength(40);
	});

	// A day is kept in parts, and as text part 10 sorts before part 2:
	// the forty newest would leave out a day's last parts for its first.
	it("asks for a day's parts with its last part first, each read as the day's first file is", async () => {
		const part = (number: number) =>
			`attachments/journey/2026-12-17.${number}-from-kestrel.md`;
		const parts = [NEWER, ...[2, 3, 9, 10, 11].map(part)];
		const nearly = "attachments/journey/2026-12-17.1-from-kestrel.md";
		const texts = Object.fromEntries(
			parts.map((name) => [
				name,
				"# Journey\n\n- **2026-12-17 09:40 +00:00**: A socket.\n",
			]),
		);
		const { ask, asked } = node({
			"README.md": README,
			attachments: listing([OLDER, nearly, ...parts]),
			[OLDER]: FILES[OLDER] ?? "",
			...texts,
		});

		const shown = succeeded(await show(ask, "socket"));

		expect(asked.slice(2), "the newest part first, the older day last").toEqual(
			[part(11), part(10), part(9), part(3), part(2), NEWER, OLDER],
		);
		expect(shown.message).toContain("Its Journey, 7 lines holding it,");
	});

	it("counts a file its node keeps where it is as not read", async () => {
		const { ask } = node(
			{
				"README.md": README,
				attachments: listing([NEWER]),
				...FILES,
				"JOURNEY.md": { record: record(), document: { kept: "Long" } },
			},
			["JOURNEY.md", "README.md"],
		);

		const shown = succeeded(await show(ask, "socket"));

		expect(shown.message).toContain("Chose the node's own socket.");
		expect(shown.message).toContain(
			`This room's node gave 1 of the 2 Journey files it names: 1 stayed on the machine that keeps it. The rest of its Journey was not read: ${RECALL}`,
		);
	});

	it("counts a file its node gives no text of, and says what the part read holds", async () => {
		const { ask, asked } = node({
			"README.md": README,
			attachments: listing([OLDER, NEWER]),
			[NEWER]: { refused: "the quest's hypha names no such document" },
			[OLDER]: FILES[OLDER] ?? "",
		});
		const GAVE = `This room's node gave 1 of the 2 Journey files it names: it gave no text of 1. The rest of its Journey was not read: ${RECALL}`;

		const shown = succeeded(await show(ask, "socket"));
		const result = refused(await show(ask, "nowhere"));

		expect(asked.slice(0, 4)).toEqual([
			"README.md",
			"attachments",
			NEWER,
			OLDER,
		]);
		expect(shown.message).toContain("The socket was refused twice.");
		expect(shown.message).toContain(GAVE);
		expect(result.guidance).toContain(
			`No line of its README holds it either, nor does the part of its Journey that was read. ${GAVE}`,
		);
	});

	it("says a list that leaves files unnamed is no whole Journey", async () => {
		const { ask } = node({
			"README.md": README,
			attachments: listing([NEWER], 2, 30),
			...FILES,
		});

		const result = refused(await show(ask, "nowhere"));

		expect(result.guidance).toContain(
			`nor does the part of its Journey that was read. This room's node gave 1 of the 1 Journey file it names: it left 32 files of the hypha's unnamed, any of which may be its Journey's. The rest of its Journey was not read: ${RECALL}`,
		);
	});

	it("stops asking once its node doesn't answer, and counts what is left", async () => {
		const { ask, asked } = node({
			"README.md": README,
			attachments: listing([OLDER, NEWER]),
			[NEWER]: { unanswered: "its node took the ask and hung up" },
			[OLDER]: FILES[OLDER] ?? "",
		});

		const result = refused(await show(ask, "socket"));

		expect(asked).toEqual(["README.md", "attachments", NEWER]);
		expect(result.guidance).toContain(
			`No line of its README holds it either. This room's node gave 0 of the 2 Journey files it names: an ask for one failed (its node took the ask and hung up), after which none was asked for. Its Journey was not read: ${RECALL}`,
		);
	});
});
