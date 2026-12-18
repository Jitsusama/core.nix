/**
 * A quest this room's files don't hold, read through its node: what
 * `show` and `load` say of one, and that nothing is asked where the
 * files hold the id or the machine names no node.
 */

import {
	mkdirSync,
	mkdtempSync,
	readdirSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { createServer } from "node:net";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { createQuestState } from "../../../../../extensions/quest-workflow/state.ts";
import { handle } from "../../../../../extensions/quest-workflow/transitions.ts";
import {
	type FarAsk,
	type FarPresent,
	loadFar,
	showFar,
} from "../../../../../extensions/quest-workflow/verbs/far/far.ts";
import { refuse } from "../../../../../lib/core/quest/verbs/shared.ts";
import { socketName } from "../../../../../lib/internal/socket-name.ts";
import type { Hypha, HyphaRecord } from "../../../../../lib/mesh/hyphae.ts";
import { WORKER_SOCKET_VARIABLE } from "../../../../../lib/mesh/worker-socket.ts";
import { fakePi } from "../../../../support/fake-pi.ts";
import { until } from "../../../../support/until.ts";
import { caseFolder, refused, succeeded } from "../../_helpers.ts";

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
	"- [x] First thing",
	"- [ ] Second thing",
	"",
].join("\n");
const PLAN_TEXT = [
	"---",
	`id: ${PLAN}`,
	"stage: build",
	"---",
	"# The Order of Work",
	"",
	"## Work",
	"",
	"- [ ] Lay the image",
	"",
].join("\n");

const record = (over: Partial<HyphaRecord> = {}): HyphaRecord => ({
	id: QUEST,
	title: "Keep Every Cell Moving",
	status: "active",
	priority: "driving",
	parent: "QEST-20261007-WCJQSG",
	documents: [
		{ name: "JOURNEY.md", size: 37_667 },
		{ name: "README.md", size: README.length },
		{ name: `plans/${PLAN}.md`, size: PLAN_TEXT.length },
	],
	more: 0,
	...over,
});

/** The room's own refusal of an id its files hold nothing by. */
const NONE = refuse(`No hypha with id "${QUEST}".`);

/** A node that answers each ask from `answers`, and what it was asked. */
function node(answers: (quest: string, document?: string) => Hypha) {
	const asked: (readonly [string, string | undefined])[] = [];
	const ask: FarAsk = (quest, document) => {
		asked.push([quest, document]);
		return Promise.resolve(answers(quest, document));
	};
	return { ask, asked };
}

/** One session's quest state, the same through a test. */
let session = createQuestState({ questsRoot: "/nowhere" });
const here = () => session;
beforeEach(() => {
	session = createQuestState({ questsRoot: "/nowhere" });
});

/** A node keeping the one quest, its README and its plan. */
const keeping = () =>
	node((_, document) => ({
		record: record(),
		...(document === "README.md" ? { document: { said: README } } : {}),
		...(document === `plans/${PLAN}.md`
			? { document: { said: PLAN_TEXT } }
			: {}),
	}));

describe("showing a quest kept on another machine", () => {
	it("says its record, its documents and its README's outline, as read and never written", async () => {
		const { ask, asked } = keeping();

		const shown = succeeded(
			await showFar(here(), { action: "show", id: QUEST }, NONE, ask),
		);

		expect(asked).toEqual([[QUEST, "README.md"]]);
		expect(shown.message).toContain(`${QUEST}: Keep Every Cell Moving`);
		expect(shown.message).toContain(
			"status active, priority driving, under QEST-20261007-WCJQSG, kept on another machine and read through this room's node. It is read here, never written or loaded.",
		);
		expect(shown.message).toContain("3 documents, with their sizes in bytes:");
		expect(shown.message).toContain("- JOURNEY.md (37,667)");
		expect(shown.message).toContain(
			`- plans/${PLAN}.md (${PLAN_TEXT.length}): show it with id ${PLAN}`,
		);
		expect(shown.message).toContain("- Summary (");
		expect(shown.message).toContain("Its README:");
		expect(shown.message).toContain("Next: 2. Second thing");
		expect(shown.message).toContain("lists the lines holding them, whole");
		expect(shown.message, "it names no verb that writes").not.toContain(
			"change them",
		);
		expect(shown.details).toMatchObject({ far: QUEST, readOnly: true });
	});

	it("reads one section of its README", async () => {
		const { ask } = keeping();

		const shown = succeeded(
			await showFar(
				here(),
				{ action: "show", id: QUEST, title: "Summary" },
				NONE,
				ask,
			),
		);

		expect(shown.message).toContain("What the velocity cell holds.");
		expect(shown.message, "it says where the section is kept").toContain(
			", kept on another machine and read through this room's node:",
		);
		expect(shown.message).not.toContain("JOURNEY.md");
	});

	it("finds a document by its id once its quest was shown", async () => {
		const { ask, asked } = keeping();
		await showFar(here(), { action: "show", id: QUEST }, NONE, ask);

		const shown = succeeded(
			await showFar(here(), { action: "show", id: PLAN }, NONE, ask),
		);

		expect(asked.at(-1)).toEqual([QUEST, `plans/${PLAN}.md`]);
		expect(shown.message).toContain(`${PLAN}: The Order of Work`);
		expect(shown.message).toContain(
			"kept on another machine and read through this room's node",
		);
		expect(shown.message).toContain("Next: 1. Lay the image");
	});

	it("forgets the documents shown longest ago past four thousand and ninety-six", async () => {
		const quests = [
			"QEST-20261101-AAAAAA",
			"QEST-20261101-BBBBBB",
			"QEST-20261101-CCCCCC",
		];
		const plan = (quest: number, nth: number) =>
			`PLAN-2026110${quest + 1}-${nth.toString(36).toUpperCase().padStart(6, "0")}`;
		const { ask, asked } = node((quest) => ({
			record: record({
				id: quest,
				documents: Array.from({ length: 2_048 }, (_, nth) => ({
					name: `plans/${plan(quests.indexOf(quest), nth)}.md`,
					size: 1,
				})),
			}),
			document: { said: PLAN_TEXT },
		}));
		for (const id of quests)
			await showFar(here(), { action: "show", id }, NONE, ask);
		asked.length = 0;

		const oldest = refused(
			await showFar(here(), { action: "show", id: plan(0, 0) }, NONE, ask),
		);
		succeeded(
			await showFar(here(), { action: "show", id: plan(1, 0) }, NONE, ask),
		);

		expect(oldest.guidance).toContain("show that hypha by its id first");
		expect(asked).toEqual([
			[plan(0, 0), undefined],
			[quests[1], `plans/${plan(1, 0)}.md`],
		]);
	});

	it("keeps the documents of a quest shown again as its newest", async () => {
		const quests = [
			"QEST-20261101-AAAAAA",
			"QEST-20261101-BBBBBB",
			"QEST-20261101-CCCCCC",
		];
		const plan = (quest: number, nth: number) =>
			`PLAN-2026110${quest + 1}-${nth.toString(36).toUpperCase().padStart(6, "0")}`;
		const { ask } = node((quest) => ({
			record: record({
				id: quest,
				documents: Array.from({ length: 2_048 }, (_, nth) => ({
					name: `plans/${plan(quests.indexOf(quest), nth)}.md`,
					size: 1,
				})),
			}),
			document: { said: PLAN_TEXT },
		}));
		const [first = "", second = "", third = ""] = quests;
		for (const id of [first, second, first, third]) {
			await showFar(here(), { action: "show", id }, NONE, ask);
		}

		succeeded(
			await showFar(here(), { action: "show", id: plan(0, 0) }, NONE, ask),
		);
		const oldest = refused(
			await showFar(here(), { action: "show", id: plan(1, 0) }, NONE, ask),
		);

		expect(oldest.guidance).toContain("show that hypha by its id first");
	});

	it("asks the node by a document's id no shown quest named, and reads it where a record names it", async () => {
		const { ask, asked } = keeping();
		const other = "RSCH-20261201-ABCDEF";

		const answer = refused(
			await showFar(here(), { action: "show", id: other }, NONE, ask),
		);
		const shown = succeeded(
			await showFar(here(), { action: "show", id: PLAN }, NONE, ask),
		);

		expect(asked).toEqual([
			[other, undefined],
			[PLAN, undefined],
			[QUEST, `plans/${PLAN}.md`],
		]);
		expect(shown.message).toContain(`${PLAN}: The Order of Work`);
		expect(answer.guidance).toContain(
			"give its hypha before it, as `show` with id <the hypha's tag>/RSCH-20261201-ABCDEF, or show that hypha by its id first: its record names its documents",
		);
	});

	it("names no document for showing whose name isn't its id's own place", async () => {
		const { ask } = node(() => ({
			record: record({
				documents: [{ name: `research/${PLAN}.md`, size: 10 }],
			}),
			document: { said: README },
		}));

		const shown = succeeded(
			await showFar(here(), { action: "show", id: QUEST }, NONE, ask),
		);
		const after = await showFar(
			here(),
			{ action: "show", id: PLAN },
			NONE,
			ask,
		);

		expect(shown.message).toContain(`- research/${PLAN}.md (10)`);
		expect(shown.message).not.toContain("show it with id");
		expect(refused(after).guidance).toContain(
			"show that hypha by its id first",
		);
	});

	it("says a README kept at home stays there, beside the record", async () => {
		const { ask } = node(() => ({
			record: record(),
			document: { kept: "Home" },
		}));

		const shown = succeeded(
			await showFar(here(), { action: "show", id: QUEST }, NONE, ask),
		);

		expect(shown.message).toContain("3 documents");
		expect(shown.message).toContain(
			"Its README's text stays on the machine that keeps it: its hypha keeps its documents at home.",
		);
	});

	it.each([
		["Token", "it holds something shaped like a token"],
		["Long", "it is too long to send"],
		["Sealed", "the node's word for why is Sealed"],
	])("refuses a document kept as %s, saying why", async (kept, why) => {
		const { ask } = node((_, document) => ({
			record: record(),
			document: document === "README.md" ? { said: README } : { kept },
		}));
		await showFar(here(), { action: "show", id: QUEST }, NONE, ask);

		const answer = refused(
			await showFar(here(), { action: "show", id: PLAN }, NONE, ask),
		);

		expect(answer.guidance).toContain(
			`${PLAN}'s text stays on the machine that keeps it: ${why}.`,
		);
	});

	it("says the node's own words where it refuses", async () => {
		const why = `this node's index holds no ${QUEST}, so it asked osprey, the machine it hangs from: Ask for a share of it`;
		const { ask } = node(() => ({ refused: why }));

		const answer = refused(
			await showFar(here(), { action: "show", id: QUEST }, NONE, ask),
		);

		expect(answer.guidance).toBe(
			`⊘ This room's files hold no ${QUEST}, and its node says: ${why}`,
		);
	});

	it("says why its node couldn't be asked", async () => {
		const { ask } = node(() => ({
			unanswered: "no node answers at this machine's worker socket",
		}));

		const answer = refused(
			await showFar(here(), { action: "show", id: QUEST }, NONE, ask),
		);

		expect(answer.guidance).toBe(
			`⊘ This room's files hold no ${QUEST}, and its node couldn't be asked for it: no node answers at this machine's worker socket.`,
		);
	});

	it("says a section its README doesn't have, as for a document here", async () => {
		const { ask } = keeping();

		const answer = refused(
			await showFar(
				here(),
				{ action: "show", id: QUEST, title: "Nowhere" },
				NONE,
				ask,
			),
		);

		expect(answer.guidance).toContain("Nowhere");
	});

	it("lists sixty documents and counts the rest with those the node didn't name", async () => {
		const documents = Array.from({ length: 70 }, (_, at) => ({
			name: `plans/note-${at}.md`,
			size: at + 1,
		}));
		const { ask } = node(() => ({
			record: record({ documents, more: 5 }),
			document: { said: README },
		}));

		const shown = succeeded(
			await showFar(here(), { action: "show", id: QUEST }, NONE, ask),
		);

		expect(shown.message).toContain("75 documents");
		expect(shown.message).toContain("- plans/note-59.md (60)");
		expect(shown.message).not.toContain("plans/note-60.md");
		expect(shown.message).toContain("- and 15 more, not named here.");
	});

	it.each([
		["nothing", undefined],
		["an alias", "github-pr:o/r#1"],
		["a word", "readme"],
	])("asks nothing for %s", async (_, id) => {
		const { ask, asked } = keeping();

		const answer = await showFar(
			here(),
			{ action: "show", ...(id ? { id } : {}) },
			NONE,
			ask,
		);

		expect(answer, "the room's own refusal, as it was").toBe(NONE);
		expect(asked).toEqual([]);
	});

	it("leaves the room's own refusal where its node is from before the ask", async () => {
		const { ask } = node(() => ({ older: true }));

		const answer = await showFar(
			here(),
			{ action: "show", id: QUEST },
			NONE,
			ask,
		);

		expect(answer).toBe(NONE);
	});

	it("hands the call's stop to the ask", async () => {
		const stops: (AbortSignal | undefined)[] = [];
		const stop = new AbortController();

		await showFar(
			here(),
			{ action: "show", id: QUEST },
			NONE,
			(_, __, signal) => {
				stops.push(signal);
				return Promise.resolve({ older: true });
			},
			stop.signal,
		);

		expect(stops).toEqual([stop.signal]);
	});
});

describe("showing a hypha kept on another machine by its tag", () => {
	const TAG = "1OGSE7";
	const LEADING = "QEST-20261007-WCJQSG";

	/** A node keeping whichever hypha it is asked for. */
	const keepingEach = () =>
		node((quest) => ({
			record: record({ id: quest, parent: LEADING }),
			document: { said: README },
		}));

	/** A mesh whose cells extend `hyphae`. */
	const mesh =
		(...hyphae: string[]): FarPresent =>
		() =>
			Promise.resolve(
				hyphae.map((quest) => ({ quest, addresses: [], at: "" })),
			);

	/** `show` of `id`, which no folder of the room's ends in. */
	const show = (id: string, ask: FarAsk, present: FarPresent) =>
		showFar(
			here(),
			{ action: "show", id },
			refuse(`No hypha with id "${id}".`),
			ask,
			undefined,
			present,
		);

	it("reads the one a cell the mesh shows extends", async () => {
		const { ask, asked } = keepingEach();
		const present = mesh("QEST-20261101-AAAAAA", QUEST);

		const shown = succeeded(await show(TAG, ask, present));

		expect(asked).toEqual([[QUEST, "README.md"]]);
		expect(shown.message).toContain(`${QUEST}: Keep Every Cell Moving`);
		expect(shown.details).toMatchObject({ far: QUEST, readOnly: true });
	});

	it("reads one this session was shown by its long id, without reading the mesh", async () => {
		const { ask, asked } = keepingEach();
		const unread = () => Promise.reject(new Error("the mesh was read"));
		await showFar(here(), { action: "show", id: QUEST }, NONE, ask);

		succeeded(await show(TAG, ask, unread));

		expect(asked.at(-1)).toEqual([QUEST, "README.md"]);
	});

	it("reads the leading hypha a shown record named", async () => {
		const { ask, asked } = keepingEach();
		await showFar(here(), { action: "show", id: QUEST }, NONE, ask);

		succeeded(await show("WCJQSG", ask, mesh()));

		expect(asked.at(-1)).toEqual([LEADING, "README.md"]);
	});

	it("says to give the long id for a tag nothing it holds names, where the node asked by the tag names no hypha ending in it", async () => {
		const { ask, asked } = keepingEach();
		const present = mesh("QEST-20261101-AAAAAA");

		const answer = refused(await show(TAG, ask, present));

		expect(asked).toEqual([[TAG, undefined]]);
		expect(answer.guidance).toBe(
			`⊘ No hypha with id "${TAG}". This room's node, asked for a hypha whose id ends in ${TAG}, named none, and nothing this session was shown, and no cell the mesh shows, names one. If ${TAG} is the tag of a hypha another machine keeps, show it by its long id, as mesh_recall names a record: QEST-YYYYMMDD-${TAG}, with the day it germinated.`,
		);
	});

	it("reads neither where two hyphae the mesh shows end in the tag, and names both", async () => {
		const { ask, asked } = keepingEach();
		const other = `QEST-20261203-${TAG}`;

		const answer = refused(await show(TAG, ask, mesh(other, QUEST, other)));

		expect(asked).toEqual([]);
		expect(answer.guidance).toBe(
			`⊘ No hypha with id "${TAG}". 2 hyphae the mesh shows cells on end in ${TAG}, ${QUEST} and ${other}: show the one meant by its long id.`,
		);
	});

	it("takes no word of the mesh's that is no hypha's id", async () => {
		const { ask, asked } = keepingEach();
		const present = mesh(`../x/${TAG}`, `PLAN-20261204-${TAG}`, TAG);

		const answer = refused(await show(TAG, ask, present));

		expect(asked).toEqual([[TAG, undefined]]);
		expect(answer.guidance).toContain("show it by its long id");
	});

	it("leaves the room's refusal as it was for words that are no tag", async () => {
		const { ask, asked } = keepingEach();

		const answer = refused(await show("github-pr:o/r#1", ask, mesh(QUEST)));

		expect(asked).toEqual([]);
		expect(answer.guidance).toBe('⊘ No hypha with id "github-pr:o/r#1".');
	});
});

describe("loading a quest this room's files don't hold", () => {
	it("keeps the room's refusal and says where such a quest is read", () => {
		const answer = refused(loadFar(NONE, QUEST, "room-7"));

		expect(answer.guidance).toBe(
			`⊘ No hypha with id "${QUEST}". If another machine keeps it, \`hypha show\` reads it through this room's node. Working on it here takes a share of it given to this room for its seat: a session on the machine that keeps it gives one with \`hypha inoculate\`, or by hand with \`mycelium share ${QUEST} --to room-7 --for-a-session\` (\`--seat\` where its mycelium knows only that). Shared without it, the hypha is here to read only.`,
		);
	});

	// The name its node goes by is the one another machine's share takes,
	// which a hostname need not be.
	it("names this machine as its node does in the share it says to ask for", () => {
		const state = mkdtempSync(join(tmpdir(), "far-named-"));
		mkdirSync(join(state, "mycelium"));
		writeFileSync(join(state, "mycelium", "machine"), "room-9\n");
		vi.stubEnv("XDG_STATE_HOME", state);
		try {
			const answer = refused(loadFar(NONE, ` ${QUEST} `));

			expect(answer.guidance).toContain(
				`\`mycelium share ${QUEST} --to room-9 --for-a-session\``,
			);
		} finally {
			vi.unstubAllEnvs();
			rmSync(state, { recursive: true, force: true });
		}
	});

	it("says nothing more for an id that is no quest's", () => {
		expect(loadFar(NONE, PLAN)).toBe(NONE);
	});
});

describe("the quest tool on a machine with a node to ask", () => {
	const folder = caseFolder("far-");

	/**
	 * A room: a node at a worker socket the machine names, and its asks
	 * about quests. It answers for the one quest, says nothing at all, or
	 * is a node from before the ask. What a quest's making asks of its
	 * session's start is no ask about a quest: it is told the start is
	 * not known, and is not kept.
	 */
	async function room(node: "answers" | "silent" | "older" = "answers") {
		const asked: unknown[] = [];
		const socket = join(folder.root, "worker.sock");
		const server = createServer((client) => {
			client.setEncoding("utf8");
			client.on("data", (line: string) => {
				const ask = JSON.parse(line.trim()) as {
					Hyphae: { quest: string; document?: string };
				};
				if (!("Hyphae" in ask)) {
					client.write(`${JSON.stringify({ Err: "no start is known" })}\n`);
					return;
				}
				asked.push(ask);
				if (node === "silent") return;
				const said =
					node === "older"
						? { Err: "not an ask of the worker socket: Hyphae" }
						: answerFor(ask.Hyphae);
				client.write(`${JSON.stringify(said)}\n`);
			});
		});
		folder.servers.push(server);
		await new Promise<void>((listening) =>
			server.listen(socketName(socket), listening),
		);
		vi.stubEnv(WORKER_SOCKET_VARIABLE, socket);
		const state = createQuestState({
			questsRoot: join(folder.root, "quests"),
		});
		const run = (params: Parameters<typeof handle>[3]) =>
			handle(state, fakePi(), folder.ctx(), params);
		return { asked, run, state };
	}

	/** What the room's node says of a quest, and of a document of it. */
	function answerFor(ask: { quest: string; document?: string }) {
		const texts: Record<string, string> = {
			"README.md": README,
			[`plans/${PLAN}.md`]: PLAN_TEXT,
		};
		const text = ask.document ? texts[ask.document] : undefined;
		return ask.quest === QUEST
			? {
					Ok: {
						Hypha: {
							record: { ...record(), kind: "hypha" },
							...(text === undefined ? {} : { document: { Said: text } }),
						},
					},
				}
			: { Err: "this node's index holds no such quest" };
	}

	it("shows a quest its files don't hold by asking the node", async () => {
		const { asked, run } = await room();

		const shown = succeeded(await run({ action: "show", id: QUEST }));

		expect(asked).toEqual([
			{ Hyphae: { quest: QUEST, document: "README.md" } },
		]);
		expect(shown.message).toContain(`${QUEST}: Keep Every Cell Moving`);
	});

	it("reads one section of such a quest's README", async () => {
		const { run } = await room();

		const shown = succeeded(
			await run({ action: "show", id: QUEST, title: "Summary" }),
		);

		expect(shown.message).toContain("What the velocity cell holds.");
	});

	it("refuses to load such a quest in its own words, saying where it is read and asking nothing", async () => {
		const { asked, run, state } = await room();

		const answer = refused(await run({ action: "load", id: QUEST }));

		expect(answer.guidance).toMatch(/^⊘ No hypha with id /u);
		expect(answer.guidance).toContain(
			"If another machine keeps it, `hypha show` reads it through this room's node",
		);
		expect(asked).toEqual([]);
		expect(state.questId).toBeNull();
	});

	it("shows a document by its id once its quest was shown", async () => {
		const { asked, run } = await room();
		succeeded(await run({ action: "show", id: QUEST }));

		const shown = succeeded(await run({ action: "show", id: PLAN }));

		expect(asked.at(-1)).toEqual({
			Hyphae: { quest: QUEST, document: `plans/${PLAN}.md` },
		});
		expect(shown.message).toContain(`${PLAN}: The Order of Work`);
	});

	it("shows a document named beneath its quest in one call", async () => {
		const { asked, run } = await room();

		const shown = succeeded(
			await run({ action: "show", id: `${QUEST}/${PLAN}` }),
		);

		expect(asked).toEqual([
			{ Hyphae: { quest: QUEST, document: `plans/${PLAN}.md` } },
		]);
		expect(shown.message).toContain(`${PLAN}: The Order of Work`);
	});

	it("writes nothing to the room's files", async () => {
		const { run } = await room();

		succeeded(await run({ action: "show", id: QUEST }));
		succeeded(await run({ action: "show", id: QUEST, title: "Summary" }));
		refused(await run({ action: "load", id: QUEST }));

		expect(readdirSync(folder.root, { recursive: true })).toEqual([
			"worker.sock",
		]);
	});

	it("keeps its own words where its node is from before the ask", async () => {
		const { asked, run } = await room("older");

		const answer = refused(await run({ action: "show", id: QUEST }));

		expect(asked).toHaveLength(1);
		expect(answer.guidance).toContain(`No hypha with id "${QUEST}"`);
		expect(answer.guidance).not.toContain("node");
	});

	it("holds no other conversation's quest call while its node is silent, and ends when stopped", async () => {
		const { asked, state } = await room("silent");
		const stop = new AbortController();
		const waiting = handle(
			state,
			fakePi(),
			folder.ctx(),
			{ action: "show", id: QUEST },
			stop.signal,
		);
		const ended = waiting.then(
			() => "answered",
			(error: Error) => error.name,
		);
		await until("the node is asked", () => asked.length === 1);

		const other = createQuestState({
			questsRoot: join(folder.root, "quests"),
		});
		const listed = await handle(other, fakePi(), folder.ctx(), {
			action: "list",
		});
		stop.abort();

		expect(typeof listed.ok).toBe("boolean");
		expect(await ended).toBe("AbortError");
	});

	it("asks nothing for a quest its own files hold", async () => {
		const { asked, run, state } = await room();
		succeeded(await run({ action: "create", title: "Here Quest" }));
		const here = state.questId ?? "";

		const shown = succeeded(await run({ action: "show", id: here }));
		const section = refused(
			await run({ action: "show", id: here, title: "Nowhere" }),
		);

		expect(shown.message).toContain("Here Quest");
		expect(section.guidance).not.toContain("its node");
		expect(asked).toEqual([]);
	});

	it("says its node's words where the node knows no such quest by either of its ids", async () => {
		const { asked, run } = await room();
		const other = "QEST-20261101-ZZZZZZ";

		const answer = refused(await run({ action: "show", id: other }));

		expect(asked).toEqual([
			{ Hyphae: { quest: other, document: "README.md" } },
			{ Hyphae: { quest: "HYPH-20261101-ZZZZZZ", document: "README.md" } },
		]);
		expect(answer.guidance).toBe(
			`⊘ This room's files hold no ${other}, and its node says: this node's index holds no such quest`,
		);
	});

	it("says to give the long id for a tag no folder of its files ends in, once its node knows none by it", async () => {
		const { asked, run } = await room();
		vi.stubEnv("XDG_STATE_HOME", join(folder.root, "state"));

		const answer = refused(await run({ action: "show", id: "1OGSE7" }));

		expect(asked).toEqual([{ Hyphae: { quest: "1OGSE7" } }]);
		expect(answer.guidance).toContain(
			"show it by its long id, as mesh_recall names a record: QEST-YYYYMMDD-1OGSE7, with the day it germinated.",
		);
	});

	it("asks no node on a machine that names none", async () => {
		const { asked, run } = await room();
		vi.stubEnv(WORKER_SOCKET_VARIABLE, "");

		const answer = refused(await run({ action: "show", id: QUEST }));

		expect(asked).toEqual([]);
		expect(answer.guidance).toContain(`No hypha with id "${QUEST}"`);
	});
});
