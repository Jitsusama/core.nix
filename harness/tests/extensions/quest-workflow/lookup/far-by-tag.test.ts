/**
 * A hypha another machine keeps, asked for by a tag this session holds
 * no long id for: the node is asked by the tag itself, and its record
 * says the whole id, or its no is said with what to give instead.
 */

import { createServer } from "node:net";
import { join } from "node:path";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { createQuestState } from "../../../../extensions/quest-workflow/state.ts";
import { handle } from "../../../../extensions/quest-workflow/transitions.ts";
import {
	type FarAsk,
	locateFar,
	readFar,
	showFar,
} from "../../../../extensions/quest-workflow/verbs/far/far.ts";
import { ok, refuse } from "../../../../lib/core/quest/verbs/shared.ts";
import { socketName } from "../../../../lib/internal/socket-name.ts";
import type { Hypha, HyphaRecord } from "../../../../lib/mesh/hyphae.ts";
import { WORKER_SOCKET_VARIABLE } from "../../../../lib/mesh/worker-socket.ts";
import { fakePi } from "../../../support/fake-pi.ts";
import { caseFolder, refused, succeeded } from "../_helpers.ts";

const TAG = "1OGSE7";
const QUEST = `QEST-20261122-${TAG}`;
const README = ["# Keep Every Cell Moving", "", "## Summary", "", "Held."].join(
	"\n",
);

const record = (over: Partial<HyphaRecord> = {}): HyphaRecord => ({
	id: QUEST,
	title: "Keep Every Cell Moving",
	status: "active",
	priority: "driving",
	documents: [{ name: "README.md", size: README.length }],
	more: 0,
	...over,
});

/** What to give where a tag reads nothing. */
const GIVE = `If ${TAG} is the tag of a hypha another machine keeps, show it by its long id, as mesh_recall names a record: QEST-YYYYMMDD-${TAG}, with the day it germinated.`;

/** This room's own refusal of the tag. */
const NONE = refuse(`No hypha with id "${TAG}".`);

/** A mesh no cell of which extends a hypha ending in the tag. */
const noCell = () => Promise.resolve([]);

let session = createQuestState({ questsRoot: "/nowhere" });
beforeEach(() => {
	session = createQuestState({ questsRoot: "/nowhere" });
});

/** A node that says `byTag` of the tag, and keeps the hypha by its id. */
function node(byTag: Hypha) {
	const asked: (readonly [string, string | undefined])[] = [];
	const ask: FarAsk = (quest, document) => {
		asked.push([quest, document]);
		if (quest === TAG) return Promise.resolve(byTag);
		return Promise.resolve({
			record: record(),
			from: "osprey",
			...(document === "README.md" ? { document: { said: README } } : {}),
		});
	};
	return { ask, asked };
}

const show = (ask: FarAsk) =>
	showFar(session, { action: "show", id: TAG }, NONE, ask, undefined, noCell);

describe("a far hypha asked for by a tag the session holds no long id for", () => {
	it("asks the node by the tag and reads the hypha its record names whole", async () => {
		const { ask, asked } = node({ record: record(), from: "osprey" });

		const shown = succeeded(await show(ask));

		expect(asked).toEqual([
			[TAG, undefined],
			[QUEST, "README.md"],
		]);
		expect(shown.message).toContain(`${QUEST}: Keep Every Cell Moving`);
		expect(shown.details).toMatchObject({ far: QUEST, readOnly: true });
	});

	it("asks by the tag once, and by the long id it learned after", async () => {
		const { ask, asked } = node({ record: record(), from: "osprey" });
		await show(ask);

		succeeded(await show(ask));

		expect(asked.slice(2)).toEqual([[QUEST, "README.md"]]);
	});

	it.each([
		["another tag", "QEST-20261122-ZZZZZZ"],
		["no hypha's id", `PLAN-20261204-${TAG}`],
		["the tag alone", TAG],
	])("takes no record whose id is %s", async (_, id) => {
		const { ask, asked } = node({ record: record({ id }) });

		const answer = refused(await show(ask));

		expect(asked).toEqual([[TAG, undefined]]);
		expect(answer.guidance).toBe(
			`⊘ No hypha with id "${TAG}". This room's node, asked for a hypha whose id ends in ${TAG}, named none, and nothing this session was shown, and no cell the mesh shows, names one. ${GIVE}`,
		);
	});

	it("says the node's own no, and what to give instead", async () => {
		const several = `osprey holds 2 hyphae whose ids end in -${TAG}: ${QUEST}, QEST-20261201-${TAG}. Ask for the one meant by its whole id`;
		const { ask } = node({ refused: several });

		const answer = refused(await show(ask));

		expect(answer.guidance).toBe(
			`⊘ No hypha with id "${TAG}". This room's node was asked for a hypha whose id ends in ${TAG} and says: ${several}. ${GIVE}`,
		);
	});

	it("says its node couldn't be asked where none answers", async () => {
		const { ask } = node({
			unanswered: "no node answers at this machine's worker socket",
		});

		const answer = refused(await show(ask));

		expect(answer.guidance).toBe(
			`⊘ No hypha with id "${TAG}". This room's node couldn't be asked for a hypha whose id ends in ${TAG}: no node answers at this machine's worker socket. ${GIVE}`,
		);
	});

	it("says a node from before any such ask named none", async () => {
		const { ask } = node({ older: true });

		const answer = refused(await show(ask));

		expect(answer.guidance).toContain(
			`This room's node, asked for a hypha whose id ends in ${TAG}, named none`,
		);
	});

	it("says where the hypha a tag names is kept, for a verb that lists nothing of it", async () => {
		const { ask, asked } = node({ record: record(), from: "osprey" });

		const answer = refused(
			await readFar(
				session,
				{ action: "sessions", id: TAG },
				NONE,
				ask,
				undefined,
				noCell,
			),
		);

		expect(asked).toEqual([
			[TAG, undefined],
			[QUEST, undefined],
		]);
		expect(answer.guidance).toContain(
			`${QUEST} («Keep Every Cell Moving») is kept on osprey`,
		);
	});

	it("locates the hypha a tag names", async () => {
		const { ask } = node({ record: record(), from: "osprey" });
		const none = ok(`No hypha owns "${TAG}".`, { hits: [] });

		const found = succeeded(
			await locateFar(
				session,
				{ action: "locate", id: TAG },
				none,
				ask,
				undefined,
				noCell,
			),
		);

		expect(found.message).toContain(
			`hypha: ${QUEST} Keep Every Cell Moving (kept on osprey;`,
		);
	});
});

describe("the hypha tool asked for a tag in a room whose node answers one", () => {
	const folder = caseFolder("far-by-tag-");

	it("reads the hypha through the worker socket, the record saying its whole id", async () => {
		const asked: unknown[] = [];
		const socket = join(folder.root, "worker.sock");
		const server = createServer((client) => {
			client.setEncoding("utf8");
			client.on("data", (line: string) => {
				const ask = JSON.parse(line.trim()) as {
					Hyphae?: { quest: string; document?: string };
				};
				if (ask.Hyphae === undefined) {
					client.write(`${JSON.stringify({ Err: "no start is known" })}\n`);
					return;
				}
				asked.push(ask);
				const { quest, document } = ask.Hyphae;
				const hypha = {
					record: { ...record(), kind: "hypha" },
					from: "osprey",
					...(document === "README.md" ? { document: { Said: README } } : {}),
				};
				const said =
					quest === TAG || quest === QUEST
						? { Ok: { Hypha: hypha } }
						: { Err: "this node holds no such hypha" };
				client.write(`${JSON.stringify(said)}\n`);
			});
		});
		folder.servers.push(server);
		await new Promise<void>((listening) =>
			server.listen(socketName(socket), listening),
		);
		vi.stubEnv(WORKER_SOCKET_VARIABLE, socket);
		vi.stubEnv("XDG_STATE_HOME", join(folder.root, "state"));
		const state = createQuestState({
			questsRoot: join(folder.root, "quests"),
		});

		const shown = succeeded(
			await handle(state, fakePi(), folder.ctx(), { action: "show", id: TAG }),
		);

		expect(asked).toEqual([
			{ Hyphae: { quest: TAG } },
			{ Hyphae: { quest: QUEST, document: "README.md" } },
		]);
		expect(shown.message).toContain(`${QUEST}: Keep Every Cell Moving`);
		expect(shown.message).toContain("kept on osprey");
	});
});
