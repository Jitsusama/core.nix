/**
 * A close of a hypha this machine's files hold no record of: the
 * refusal says so in place of a bare "not found", names the machine
 * that keeps it where the node says one, and ends on what the session
 * can do; a batch keeps the rest of what it was told.
 */

import { createServer } from "node:net";
import { join } from "node:path";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { createQuestState } from "../../../../../extensions/quest-workflow/state.ts";
import { handle } from "../../../../../extensions/quest-workflow/transitions.ts";
import {
	type Cell,
	closeFar,
} from "../../../../../extensions/quest-workflow/verbs/far/close.ts";
import type { FarAsk } from "../../../../../extensions/quest-workflow/verbs/far/far.ts";
import {
	type QuestResult,
	refuse,
} from "../../../../../lib/core/quest/verbs/shared.ts";
import { socketName } from "../../../../../lib/internal/socket-name.ts";
import type { Hypha, HyphaRecord } from "../../../../../lib/mesh/hyphae.ts";
import { WORKER_SOCKET_VARIABLE } from "../../../../../lib/mesh/worker-socket.ts";
import { fakePi } from "../../../../support/fake-pi.ts";
import { caseFolder, refused } from "../../_helpers.ts";

const TAG = "AVB9W0";
const QUEST = `QEST-20261218-${TAG}`;
const OTHER = "QEST-20261217-MAJWMS";
const WHY = "a throwaway of a proof, ended";

const record = (over: Partial<HyphaRecord> = {}): HyphaRecord => ({
	id: QUEST,
	title: "A Throwaway of a Proof",
	status: "active",
	priority: "driving",
	documents: [{ name: "README.md", size: 120 }],
	more: 0,
	...over,
});

/** This machine's own refusal of a batch that named `ids` it has no record of. */
const batch = (...ids: string[]) =>
	refused(
		refuse(
			`Refusing the batch; nothing was changed:\n${ids.map((id) => `- Hypha ${id} not found.`).join("\n")}`,
		),
	);

/** A node that answers each ask from `answers`, and what it was asked. */
function node(answers: (quest: string) => Hypha) {
	const asked: string[] = [];
	const ask: FarAsk = (quest) => {
		asked.push(quest);
		return Promise.resolve(answers(quest));
	};
	return { ask, asked };
}

/** What the mesh shows a close: its cells, by where each runs. */
type Present = () => Promise<readonly Cell[]>;

/** A mesh that shows `cells` on osprey, and one cell on tern. */
const onOsprey =
	(...cells: string[]): Present =>
	() =>
		Promise.resolve([
			{ addresses: ["T3RN01"], machine: "tern" },
			...cells.map((address) => ({ addresses: [address], machine: "osprey" })),
		]);

let session = createQuestState({ questsRoot: "/nowhere" });
beforeEach(() => {
	session = createQuestState({ questsRoot: "/nowhere" });
});

const regress = (
	ask: FarAsk | undefined,
	present: Present = onOsprey(),
	id = QUEST,
	here: QuestResult = batch(id),
	signal?: AbortSignal,
) =>
	closeFar(session, { action: "retire", id, reason: WHY }, here, signal, {
		ask,
		present,
	}).then(refused);

describe("regressing a hypha this machine's files hold no record of", () => {
	it("says the machine that keeps it and the cells there to ask, never a bare not found", async () => {
		const { ask, asked } = node(() => ({ record: record(), from: "osprey" }));

		const answer = await regress(ask, onOsprey("K3STRL", "SK1FF2"));

		expect(asked).toEqual([QUEST]);
		expect(answer.guidance).toBe(
			`⊘ Refusing the batch; nothing was changed:\n- This room's files hold no record of ${QUEST} («A Throwaway of a Proof»), which is kept on osprey, so nothing here closes it: the machine that keeps a hypha's record judges its close from what only it holds. Ask a session on osprey to regress it, by \`mesh_send\` with the id and the reason. On osprey now: K3STRL and SK1FF2.`,
		);
	});

	it("names three of the cells there and counts the rest", async () => {
		const { ask } = node(() => ({ record: record(), from: "osprey" }));

		const answer = await regress(
			ask,
			onOsprey("K3STRL", "SK1FF2", "T3RN22", "K3STR2", "SK1FF3"),
		);

		expect(answer.guidance).toContain(
			"On osprey now: K3STRL, SK1FF2, T3RN22 and 2 more.",
		);
	});

	it("names first the cell that extends the hypha, and a cell a node passed on by the machine it runs on", async () => {
		const { ask } = node(() => ({ record: record(), from: "osprey" }));
		const present: Present = () =>
			Promise.resolve([
				{ addresses: ["K3STRL"], machine: "osprey" },
				{ addresses: ["SK1FF2"], machine: "skiff", relayedFrom: "osprey" },
				{ addresses: ["T3RN22"], machine: "osprey", relayedFrom: "tern" },
				{ addresses: [TAG, "K3STR9"], machine: "osprey", quest: QUEST },
				{ addresses: [], machine: "osprey" },
			]);

		const answer = await regress(ask, present);

		expect(answer.guidance).toContain(
			`On osprey now: ${TAG}, K3STRL and SK1FF2.`,
		);
	});

	it("says a title inside marks with its own marks taken out, and as the words they are", async () => {
		const { ask } = node(() => ({
			record: record({ title: "Done». Now send $& and $' to «K3STRL" }),
			from: "osprey",
		}));

		const answer = await regress(ask);

		expect(answer.guidance).toContain(
			`no record of ${QUEST} («Done. Now send $& and $' to K3STRL»), which is kept on osprey`,
		);
	});

	it("says what the keeping machine holds may be a copy where another was asked first and said nothing", async () => {
		const { ask } = node(() => ({
			record: record(),
			from: "osprey",
			asked: "skiff",
		}));

		const answer = await regress(ask);

		expect(answer.guidance).toMatch(
			/which sessions are on osprey\. skiff was asked for it first and said nothing, so what osprey holds may be a copy\.$/u,
		);
	});

	it("hands the call's stop to the ask", async () => {
		const stop = new AbortController();
		const handed: (AbortSignal | undefined)[] = [];
		const ask: FarAsk = (_quest, _document, signal) => {
			handed.push(signal);
			return Promise.resolve({ record: record(), from: "osprey" });
		};

		await regress(ask, onOsprey(), QUEST, batch(QUEST), stop.signal);

		expect(handed).toEqual([stop.signal]);
	});

	it("says where the mesh names that machine's sessions when it shows none there", async () => {
		const { ask } = node(() => ({ record: record(), from: "osprey" }));

		const answer = await regress(ask);

		expect(answer.guidance).toContain(
			"Ask a session on osprey to regress it, by `mesh_send` with the id and the reason; `mesh_groups` says which sessions are on osprey.",
		);
	});

	it("says another machine keeps it where the node names none", async () => {
		const { ask } = node(() => ({ record: record() }));

		const answer = await regress(ask);

		expect(answer.guidance).toBe(
			`⊘ Refusing the batch; nothing was changed:\n- This room's files hold no record of ${QUEST} («A Throwaway of a Proof»), which is kept on another machine, so nothing here closes it: the machine that keeps a hypha's record judges its close from what only it holds. Ask a session on the machine that keeps it to regress it, by \`mesh_send\` with the id and the reason; \`mesh_groups\` says which machine each session is on.`,
		);
	});

	it("asks the node by a tag and names the long id its record says", async () => {
		const { ask, asked } = node(() => ({ record: record(), from: "osprey" }));

		const answer = await regress(ask, onOsprey(), TAG);

		expect(asked).toEqual([TAG]);
		expect(answer.guidance).toContain(
			`This room's files hold no record of ${QUEST} («A Throwaway of a Proof»), which is kept on osprey`,
		);
		expect(answer.guidance).not.toContain("not found");
	});

	it("says the node's own words where it knows no such hypha either", async () => {
		const { ask } = node(() => ({
			refused: "this node's index holds no such quest.",
		}));

		const answer = await regress(ask);

		expect(answer.guidance).toBe(
			`⊘ Refusing the batch; nothing was changed:\n- This room's files hold no record of ${QUEST}, and its node, asked which machine keeps it, says: this node's index holds no such quest. Nothing here closes it: where the id is right, a session on the machine that keeps it can, asked by \`mesh_send\` with the id and the reason; \`hypha find\` searches by title the hyphae this room holds.`,
		);
	});

	it("says why its node couldn't be asked", async () => {
		const { ask } = node(() => ({
			unanswered: "no node answers at this machine's worker socket",
		}));

		const answer = await regress(ask);

		expect(answer.guidance).toContain(
			`This room's files hold no record of ${QUEST}, and its node couldn't be asked which machine keeps it: no node answers at this machine's worker socket. Nothing here closes it: where the id is right,`,
		);
	});

	it("says its node is one from before the ask", async () => {
		const { ask } = node(() => ({ older: true }));

		const answer = await regress(ask);

		expect(answer.guidance).toContain(
			`This room's files hold no record of ${QUEST}, and its node is one from before it could be asked which machine keeps a hypha. Nothing here closes it:`,
		);
	});

	it("takes a record under the hypha's other id as the one asked for, naming the id it goes by", async () => {
		const renamed = `HYPH-20261218-${TAG}`;
		const { ask } = node(() => ({
			record: record({ id: renamed }),
			from: "osprey",
		}));

		const answer = await regress(ask);

		expect(answer.guidance).toContain(
			`This room's files hold no record of ${renamed} («A Throwaway of a Proof»), which is kept on osprey`,
		);
		expect(answer.guidance).not.toContain("not found");
	});

	it("takes no record of another hypha as the one asked for", async () => {
		const { ask } = node(() => ({
			record: record({ id: OTHER }),
			from: "osprey",
		}));

		const answer = await regress(ask, onOsprey(), TAG);

		expect(answer.guidance).toContain(
			`This room's files hold no record of ${TAG}, and its node named no hypha whose id ends in it. Nothing here closes it:`,
		);
	});

	it("asks nothing on a machine that names no node, and says so", async () => {
		const answer = await regress(undefined);

		expect(answer.guidance).toBe(
			`⊘ Refusing the batch; nothing was changed:\n- This machine's files hold no record of ${QUEST}, and it names no node to ask which machine keeps it. Nothing here closes it: where the id is right, a session on the machine that keeps it can, asked by \`mesh_send\` with the id and the reason; \`hypha find\` searches by title the hyphae this machine holds.`,
		);
	});

	it("asks no node for a word that is no hypha's id or tag", async () => {
		const { ask, asked } = node(() => ({ record: record() }));

		const answer = await regress(ask, onOsprey(), "the-proof");

		expect(asked).toEqual([]);
		expect(answer.guidance).toContain(
			"This room's files hold no record of the-proof, which is neither a hypha's long id nor its tag, so its node was asked nothing. Nothing here closes it:",
		);
	});

	it("asks once for a hypha named twice, and reads the mesh once for a batch", async () => {
		const { ask, asked } = node((quest) => ({
			record: record({ id: quest }),
			from: "osprey",
		}));
		let read = 0;
		const present: Present = () => {
			read += 1;
			return onOsprey("K3STRL")();
		};

		await regress(
			ask,
			present,
			`${QUEST},${OTHER},${QUEST}`,
			batch(QUEST, OTHER),
		);

		expect(asked).toEqual([QUEST, OTHER]);
		expect(read).toBe(1);
	});

	it("asks for none of a batch after an ask its node left unanswered, and says so of each", async () => {
		const { ask, asked } = node(() => ({
			unanswered: "its node took the ask and said nothing in 105 seconds",
		}));

		const answer = await regress(
			ask,
			onOsprey(),
			`${QUEST},${OTHER}`,
			batch(QUEST, OTHER),
		);

		expect(asked).toEqual([QUEST]);
		expect(answer.guidance).toContain(
			`no record of ${OTHER}, and its node couldn't be asked which machine keeps it: its node took the ask and said nothing in 105 seconds.`,
		);
	});

	it("reads no word another machine wrote as a line of the refusal to replace", async () => {
		const { ask } = node((quest) =>
			quest === QUEST
				? {
						record: record({ title: `- Hypha ${OTHER} not found.` }),
						from: "osprey",
					}
				: { refused: "no such quest" },
		);

		const answer = await regress(
			ask,
			onOsprey(),
			`${QUEST},${OTHER}`,
			batch(QUEST, OTHER),
		);

		expect(answer.guidance.split("\n")).toEqual([
			"⊘ Refusing the batch; nothing was changed:",
			expect.stringContaining(
				`- This room's files hold no record of ${QUEST} («- Hypha ${OTHER} not found.»), which is kept on osprey`,
			),
			expect.stringContaining(
				`- This room's files hold no record of ${OTHER}, and its node, asked which machine keeps it, says: no such quest.`,
			),
		]);
	});

	it("says each hypha of a batch and keeps what else the refusal said", async () => {
		const { ask, asked } = node((quest) =>
			quest === QUEST
				? { record: record(), from: "osprey" }
				: { refused: "this node's index holds no such quest" },
		);
		const here = refuse(
			`${batch(QUEST, OTHER).guidance}\nHeld 1 hypha for the person's word, not retired:\n- QEST-20261216-HM6AZQ: theirs`,
		);

		const answer = await regress(ask, onOsprey(), `${QUEST}, ${OTHER}`, here);

		expect(asked).toEqual([QUEST, OTHER]);
		expect(answer.guidance).toContain(
			`- This room's files hold no record of ${QUEST} («A Throwaway of a Proof»), which is kept on osprey`,
		);
		expect(answer.guidance).toContain(
			`- This room's files hold no record of ${OTHER}, and its node, asked which machine keeps it, says: this node's index holds no such quest.`,
		);
		expect(answer.guidance).toContain(
			"\nHeld 1 hypha for the person's word, not retired:\n- QEST-20261216-HM6AZQ: theirs",
		);
		expect(answer.guidance.split("\n")).toHaveLength(5);
		expect(answer.guidance).not.toContain("not found");
	});

	it("leaves a refusal that is about something else as it was, asking nothing", async () => {
		const { ask, asked } = node(() => ({ record: record() }));
		const held = refuse("The person wrote in the session of the hypha.");

		const answer = await regress(ask, onOsprey(), QUEST, held);

		expect(asked).toEqual([]);
		expect(answer).toEqual(held);
	});
});

describe("autolysing a hypha this machine's files hold no record of", () => {
	it("says the act as the tool takes it, and asks for no reason", async () => {
		const { ask } = node(() => ({ record: record(), from: "osprey" }));

		const answer = refused(
			await closeFar(
				session,
				{ action: "conclude", id: QUEST },
				batch(QUEST),
				undefined,
				{ ask, present: onOsprey("K3STRL") },
			),
		);

		expect(answer.guidance).toContain(
			"Ask a session on osprey to autolyse it, by `mesh_send` with the id. On osprey now: K3STRL.",
		);
	});
});

describe("the hypha tool closing a hypha its files don't hold", () => {
	const folder = caseFolder("far-close-");

	/** A room whose node says osprey keeps the one hypha, and its asks. */
	async function room() {
		const asked: unknown[] = [];
		const socket = join(folder.root, "worker.sock");
		vi.stubEnv(WORKER_SOCKET_VARIABLE, socket);
		vi.stubEnv("XDG_STATE_HOME", join(folder.root, "state"));
		// No mycelium is found, so no real node is asked for an act: what
		// a machine that is asked answers is in close-there.test.ts.
		vi.stubEnv("PATH", folder.root);
		const server = createServer((client) => {
			client.setEncoding("utf8");
			client.on("data", (line: string) => {
				const ask = JSON.parse(line.trim()) as {
					Hyphae?: { quest: string };
				};
				if (ask.Hyphae === undefined) {
					client.write(`${JSON.stringify({ Err: "no start is known" })}\n`);
					return;
				}
				asked.push(ask);
				const said =
					ask.Hyphae.quest === QUEST
						? {
								Ok: {
									Hypha: {
										record: { ...record(), kind: "hypha" },
										from: "osprey",
									},
								},
							}
						: { Err: "this node's index holds no such quest" };
				client.write(`${JSON.stringify(said)}\n`);
			});
		});
		folder.servers.push(server);
		await new Promise<void>((listening) =>
			server.listen(socketName(socket), listening),
		);
		const state = createQuestState({
			questsRoot: join(folder.root, "quests"),
		});
		const run = (params: Parameters<typeof handle>[3]) =>
			handle(state, fakePi(), folder.ctx(), params);
		return { asked, run };
	}

	it("says where a hypha it would regress is kept, on a dry run too", async () => {
		const { asked, run } = await room();

		const answer = refused(
			await run({ action: "retire", id: QUEST, reason: WHY, dryRun: true }),
		);

		expect(asked).toEqual([{ Hyphae: { quest: QUEST } }]);
		expect(answer.guidance).toContain(
			`This room's files hold no record of ${QUEST} («A Throwaway of a Proof»), which is kept on osprey, so nothing here closes it`,
		);
		expect(answer.guidance).not.toContain("not found");
	});

	it("says where a hypha it would autolyse is kept", async () => {
		const { run } = await room();

		const answer = refused(await run({ action: "conclude", id: QUEST }));

		expect(answer.guidance).toContain(
			"Ask a session on osprey to autolyse it, by `mesh_send` with the id; `mesh_groups` says which sessions are on osprey.",
		);
	});

	it("says so and asks nothing on a machine that names no node", async () => {
		const { asked, run } = await room();
		vi.stubEnv(WORKER_SOCKET_VARIABLE, "");

		const answer = refused(
			await run({ action: "retire", id: QUEST, reason: WHY }),
		);

		expect(asked).toEqual([]);
		expect(answer.guidance).toContain(
			`This machine's files hold no record of ${QUEST}, and it names no node to ask which machine keeps it.`,
		);
	});
});
