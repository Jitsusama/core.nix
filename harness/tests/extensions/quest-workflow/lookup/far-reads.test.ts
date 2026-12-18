/**
 * A hypha another machine of the realm keeps, read on a machine that
 * names no worker socket: what `show` asks its node's own socket, what
 * the verbs that only read say of one, `sessions` from the mesh's
 * cells (verbs/far/cells.test.ts has each case), and that of the verbs that
 * write only a close asks a node, to say where the hypha is kept.
 */

import { mkdirSync, writeFileSync } from "node:fs";
import { createServer } from "node:net";
import { join } from "node:path";
import { describe, expect, it, vi } from "vitest";
import { createQuestState } from "../../../../extensions/quest-workflow/state.ts";
import { handle } from "../../../../extensions/quest-workflow/transitions.ts";
import { stateDir } from "../../../../lib/internal/paths.ts";
import { socketName } from "../../../../lib/internal/socket-name.ts";
import { WORKER_SOCKET_VARIABLE } from "../../../../lib/mesh/worker-socket.ts";
import { fakePi } from "../../../support/fake-pi.ts";
import { caseFolder, refused, succeeded } from "../_helpers.ts";

const QUEST = "QEST-20261122-1OGSE7";
const ABOVE = "QEST-20261007-WCJQSG";
const OTHER = "QEST-20261101-ZZZZZZ";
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
].join("\n");

/** One day of the hypha's Journey, as its node lists and answers it. */
const DAY = "attachments/journey/2026-12-17-from-kestrel.md";
const DAY_TEXT = [
	"# Journey",
	"",
	"- **2026-12-17 09:40 +00:00**: Chose the node's own socket.",
	"",
].join("\n");

/** The list a node answers for a hypha's attachments, a line a file. */
const listing = (names: readonly string[], unsaid = 0) =>
	[
		...names.map((name) => JSON.stringify({ name, bytes: 120 })),
		JSON.stringify({ unsaid, past: 0 }),
		"",
	].join("\n");

/** How an answer that read less than the whole Journey ends. */
const RECALL =
	"`mesh_recall` with the words sought names each record that says them, with the passage.";

/** What a node asked at either socket was asked for. */
interface Asked {
	readonly quest: string;
	readonly document?: string;
}

/** The record a node holds of the one hypha, with what `over` changes. */
const record = (over: Record<string, unknown> = {}) => ({
	documents: [{ name: "README.md", size: README.length }],
	id: QUEST,
	key: `hypha:${QUEST}`,
	kind: "hypha",
	parent: ABOVE,
	priority: "driving",
	status: "active",
	title: "Keep Every Cell Moving",
	...over,
});

describe("the hypha tool on a machine whose node serves no worker socket", () => {
	const folder = caseFolder("far-reads-");

	/** A node at `socket`, asked under `word`, and each ask it took. */
	async function serving(
		socket: string,
		word: "Hypha" | "Hyphae",
		answer: (ask: Asked) => unknown,
	) {
		const asked: unknown[] = [];
		const server = createServer((client) => {
			client.setEncoding("utf8");
			client.on("data", (line: string) => {
				const ask = JSON.parse(line.trim()) as Record<string, Asked>;
				const of = ask[word];
				if (of === undefined) {
					client.write(`${JSON.stringify({ Err: "no start is known" })}\n`);
					return;
				}
				asked.push(ask);
				client.write(`${JSON.stringify(answer(of))}\n`);
			});
		});
		folder.servers.push(server);
		await new Promise<void>((listening) =>
			server.listen(socketName(socket), listening),
		);
		return asked;
	}

	/** What a node says of the hypha, as `from` answered it or as its own. */
	const answers =
		(from: string | null = "osprey", over: Record<string, unknown> = {}) =>
		(ask: Asked) =>
			ask.quest === QUEST
				? {
						Ok: {
							Hypha: {
								record: record(over),
								...(ask.document === "README.md"
									? { document: { Said: README } }
									: {}),
								...(from === null ? {} : { from }),
							},
						},
					}
				: { Err: "this node holds no such hypha" };

	/** One session's calls on a machine whose files are under the root. */
	function session() {
		const state = createQuestState({
			questsRoot: join(folder.root, "quests"),
		});
		const run = (params: Parameters<typeof handle>[3]) =>
			handle(state, fakePi(), folder.ctx(), params);
		return { run, state };
	}

	/**
	 * A machine in the realm reef that names no worker socket, its node
	 * at its own socket answering as `answer` says.
	 */
	async function machine(answer: (ask: Asked) => unknown = answers()) {
		const runtime = join(folder.root, "runtime");
		mkdirSync(join(runtime, "mycelium"), { recursive: true });
		vi.stubEnv("XDG_RUNTIME_DIR", runtime);
		vi.stubEnv("MYCELIUM_REALM", "reef");
		const asked = await serving(
			join(runtime, "mycelium", "reef.sock"),
			"Hypha",
			answer,
		);
		return { asked, ...session() };
	}

	it("shows a hypha its files don't hold by asking its node's own socket, saying whose copy it read", async () => {
		const { asked, run } = await machine();

		const shown = succeeded(await run({ action: "show", id: QUEST }));

		expect(asked).toEqual([{ Hypha: { quest: QUEST, document: "README.md" } }]);
		expect(shown.message).toContain(`${QUEST}: Keep Every Cell Moving`);
		expect(shown.message).toContain(
			"kept on osprey and read through this machine's node. It is read here, never written or loaded.",
		);
		expect(shown.message).toContain("- Summary (");
	});

	it("says another machine keeps it where its node names none", async () => {
		const { run } = await machine(answers(null));

		const shown = succeeded(await run({ action: "show", id: QUEST }));

		expect(shown.message).toContain(
			"kept on another machine and read through this machine's node.",
		);
	});

	it("shows a hypha asked for by its other id, which the machine that keeps it doesn't know it by", async () => {
		const { asked, run } = await machine();
		const renamed = "HYPH-20261122-1OGSE7";

		const shown = succeeded(await run({ action: "show", id: renamed }));

		expect(asked).toEqual([
			{ Hypha: { quest: renamed, document: "README.md" } },
			{ Hypha: { quest: QUEST, document: "README.md" } },
		]);
		expect(shown.message).toContain(`${QUEST}: Keep Every Cell Moving`);
	});

	it("says its node's words where no machine it asked holds the hypha by either of its ids", async () => {
		const { asked, run } = await machine();

		const answer = refused(await run({ action: "show", id: OTHER }));

		expect(asked).toEqual([
			{ Hypha: { quest: OTHER, document: "README.md" } },
			{ Hypha: { quest: "HYPH-20261101-ZZZZZZ", document: "README.md" } },
		]);
		expect(answer.guidance).toBe(
			`⊘ This machine's files hold no ${OTHER}, and its node says: this node holds no such hypha`,
		);
	});

	it("keeps its own words where its node is from before the ask", async () => {
		const { run } = await machine(() => ({
			Err: "not a request: unknown variant `Hypha`, expected one of `Sessions`",
		}));

		const answer = refused(await run({ action: "show", id: QUEST }));

		expect(answer.guidance).toBe(`⊘ No hypha with id "${QUEST}".`);
	});

	it("says no node answers where the realm's node serves no socket", async () => {
		vi.stubEnv("XDG_RUNTIME_DIR", join(folder.root, "runtime"));
		vi.stubEnv("MYCELIUM_REALM", "reef");
		const { run } = session();

		const answer = refused(await run({ action: "show", id: QUEST }));

		expect(answer.guidance).toBe(
			`⊘ This machine's files hold no ${QUEST}, and its node couldn't be asked for it: no node answers at this machine's node socket.`,
		);
	});

	it("answers the sessions of such a hypha from the mesh, which shows no cell on it, saying which machine keeps it and the call that reads it", async () => {
		const { asked, run } = await machine();

		const answer = succeeded(await run({ action: "sessions", id: QUEST }));

		expect(asked).toEqual([{ Hypha: { quest: QUEST } }]);
		expect(answer.message).toBe(
			`No cell the mesh shows says it extends ${QUEST} («Keep Every Cell Moving») now. It is kept on osprey, and this machine's files hold no record of it, so the sessions its README lists aren't read here. \`hypha show ${QUEST}\` reads its record and its README through this machine's node, and \`mesh_send\` to \`need\`, with what it is about, puts a need about its work to the network.`,
		);
	});

	it("says the cell this machine's mesh shows extending such a hypha, by its address", async () => {
		const { run } = await machine();
		const presences = join(stateDir("mesh-workflow"), "presence");
		mkdirSync(presences, { recursive: true });
		writeFileSync(
			join(presences, "session-on-osprey.json"),
			JSON.stringify({
				session: "session-on-osprey",
				addresses: ["1OGSE7"],
				groups: [],
				quest: QUEST,
				state: "parked",
				busy: false,
				machine: "osprey",
				at: "2026-12-17T22:43:37.166Z",
			}),
		);

		const answer = succeeded(await run({ action: "sessions", id: QUEST }));

		expect(answer.message).toContain(
			`${QUEST} («Keep Every Cell Moving») is kept on osprey, and this machine's files hold no record of it, so its sessions are said as the mesh shows them`,
		);
		expect(answer.message).toContain(
			"- 1OGSE7, parked, on osprey, last heard 2026-12-17 22:43Z",
		);
	});

	it("refuses to list what is under such a hypha the same way, naming no machine its node didn't", async () => {
		const { run } = await machine(answers(null, { title: 7 }));

		const answer = refused(await run({ action: "expand", id: QUEST }));

		expect(answer.guidance).toBe(
			`⊘ ${QUEST} is kept on another machine, and this machine's files hold no record of it, so the hyphae under it aren't listed here. \`hypha show ${QUEST}\` reads its record and its README through this machine's node.`,
		);
	});

	it("says its node's words for the sessions of a hypha no machine it asked holds", async () => {
		const { run } = await machine();

		const answer = refused(await run({ action: "sessions", id: OTHER }));

		expect(answer.guidance).toBe(
			`⊘ This machine's files hold no ${OTHER}, and its node says: this node holds no such hypha`,
		);
	});

	it("locates such a hypha by its long id, saying where it is kept and how it is read", async () => {
		const { asked, run } = await machine();

		const found = succeeded(await run({ action: "locate", id: QUEST }));

		expect(asked).toEqual([{ Hypha: { quest: QUEST } }]);
		expect(found.message).toBe(
			`hypha: ${QUEST} Keep Every Cell Moving (kept on osprey; \`hypha show ${QUEST}\` reads it through this machine's node)`,
		);
	});

	it("says after its own answer what its node said of a hypha it locates nowhere", async () => {
		const { run } = await machine();

		const found = succeeded(await run({ action: "locate", id: OTHER }));

		expect(found.message).toBe(
			`No hypha owns "${OTHER}". This machine's node was asked for it and says: this node holds no such hypha`,
		);
	});

	it("asks its node nothing to locate words that are no hypha's id", async () => {
		const { asked, run } = await machine();

		const found = succeeded(
			await run({ action: "locate", id: "github-pr:o/r#1" }),
		);

		expect(found.message).toBe('No hypha owns "github-pr:o/r#1".');
		expect(asked).toEqual([]);
	});

	it("traces such a hypha up to the hypha its record names above it, which this machine holds no record of either", async () => {
		const { asked, run } = await machine();

		const traced = succeeded(await run({ action: "ancestors", id: QUEST }));

		expect(asked).toEqual([{ Hypha: { quest: QUEST } }]);
		expect(traced.message).toBe(
			[
				`-> ${ABOVE} (this machine's files hold no record of it: \`hypha ancestors ${ABOVE}\` traces on from it)`,
				"",
				`${QUEST} is kept on osprey, whose record of it names the hypha above it.`,
			].join("\n"),
		);
	});

	it("traces on through its own files from a hypha above that it holds", async () => {
		let above = ABOVE;
		const { run, state } = await machine((ask) =>
			answers("osprey", { parent: above })(ask),
		);
		succeeded(await run({ action: "create", title: "Here Hypha" }));
		above = state.questId ?? "";

		const traced = succeeded(await run({ action: "ancestors", id: QUEST }));

		expect(traced.message).toBe(
			[
				`-> ${above} Here Hypha [active]`,
				"",
				`${QUEST} is kept on osprey, whose record of it names the hypha above it.`,
			].join("\n"),
		);
	});

	it("says a hypha whose record names none above it is top-level, by that machine's word", async () => {
		const { run } = await machine(answers("osprey", { parent: null }));

		const traced = succeeded(await run({ action: "ancestors", id: QUEST }));

		expect(traced.message).toBe(
			`${QUEST} is top-level; it has no ancestors, as osprey's record of it says.`,
		);
	});

	it("reads the sessions of a hypha by the tag it was shown under", async () => {
		const { asked, run } = await machine();
		succeeded(await run({ action: "show", id: QUEST }));

		const answer = succeeded(await run({ action: "sessions", id: "1OGSE7" }));

		expect(asked.at(-1)).toEqual({ Hypha: { quest: QUEST } });
		expect(answer.message).toContain(`${QUEST} («Keep Every Cell Moving»)`);
	});

	it.each([
		["journal", { action: "journal", id: QUEST, note: "A line." }],
		["tick", { action: "tick", id: QUEST, query: "1" }],
		["section", { action: "section", id: QUEST, title: "Summary", body: "x" }],
		["retitle", { action: "retitle", id: QUEST, title: "Another" }],
		["mission", { action: "mission", id: QUEST, note: "Mine.", until: "done" }],
		["reparent", { action: "reparent", id: QUEST, leading: "null" }],
	] as const)(
		"asks its node nothing for %s, which writes",
		async (_, params) => {
			const { asked, run } = await machine();

			refused(await run(params as Parameters<typeof handle>[3]));

			expect(asked).toEqual([]);
		},
	);

	it("asks its node of a close only where the hypha is kept, and says so", async () => {
		const { asked, run } = await machine();

		const answer = refused(await run({ action: "conclude", id: QUEST }));

		expect(asked).toEqual([{ Hypha: { quest: QUEST } }]);
		expect(answer.guidance).toContain(
			`This machine's files hold no record of ${QUEST} («Keep Every Cell Moving»), which is kept on osprey, so nothing here closes it`,
		);
	});

	/** What osprey's node answers of the hypha's `documents`, by name. */
	const holding = (documents: Record<string, unknown>) => (ask: Asked) => ({
		Ok: {
			Hypha: {
				record: record(),
				...(ask.document !== undefined && ask.document in documents
					? { document: documents[ask.document] }
					: {}),
				from: "osprey",
			},
		},
	});

	it("searches such a hypha's Journey for words, saying it read it through this machine's node", async () => {
		const { asked, run } = await machine(
			holding({
				"README.md": { Said: README },
				attachments: { Said: listing([DAY]) },
				[DAY]: { Said: DAY_TEXT },
			}),
		);

		const shown = succeeded(
			await run({ action: "show", id: QUEST, query: "socket" }),
		);

		expect(asked).toEqual(
			["README.md", "attachments", DAY].map((document) => ({
				Hypha: { quest: QUEST, document },
			})),
		);
		expect(shown.message).toContain(
			"Its Journey, the line holding it, the newest day first, kept on osprey and read through this machine's node, each numbered as its file counts them:",
		);
		expect(shown.message).toContain(
			`${DAY}:\n- 3, 2026-12-17 09:40 +00:00: Chose the node's own socket.`,
		);
	});

	it("says this machine's node gave no list where it gave none of the hypha's attachments", async () => {
		const { run } = await machine(holding({ "README.md": { Said: README } }));

		const shown = succeeded(
			await run({ action: "show", id: QUEST, query: "velocity" }),
		);

		expect(shown.message).toContain(
			`This machine's node gave no list of its attachments, where its Journey is kept (its node answered with no text of it), so its Journey was not read: ${RECALL}`,
		);
	});

	it("says this machine's node gave none of the Journey's files where they stay at home", async () => {
		const { run } = await machine(
			holding({
				"README.md": { Said: README },
				attachments: { Said: listing([DAY]) },
				[DAY]: { Kept: "Home" },
			}),
		);

		const answer = refused(
			await run({ action: "show", id: QUEST, query: "socket" }),
		);

		expect(answer.guidance).toContain(
			`This machine's node gave 0 of the 1 Journey file it names: 1 stayed on the machine that keeps it. Its Journey was not read: ${RECALL}`,
		);
	});

	it("says this machine's node named no file of a Journey whose list leaves files unnamed", async () => {
		const { run } = await machine(
			holding({
				"README.md": { Said: README },
				attachments: { Said: listing([], 2) },
			}),
		);

		const answer = refused(
			await run({ action: "show", id: QUEST, query: "socket" }),
		);

		expect(answer.guidance).toContain(
			`This machine's node named no file of its Journey: it left 2 files of the hypha's unnamed, any of which may be its Journey's. Its Journey was not read: ${RECALL}`,
		);
	});

	it("asks the worker socket, and not its own node's, where the machine names one", async () => {
		const { asked: own } = await machine();
		const socket = join(folder.root, "worker.sock");
		const asked = await serving(socket, "Hyphae", answers("osprey"));
		vi.stubEnv(WORKER_SOCKET_VARIABLE, socket);
		const { run } = session();

		const answer = refused(await run({ action: "expand", id: QUEST }));

		expect(asked).toEqual([{ Hyphae: { quest: QUEST } }]);
		expect(own).toEqual([]);
		expect(answer.guidance).toBe(
			`⊘ ${QUEST} («Keep Every Cell Moving») is kept on osprey, and this room's files hold no record of it, so the hyphae under it aren't listed here. \`hypha show ${QUEST}\` reads its record and its README through this room's node.`,
		);
	});

	it("asks nothing for the sessions of a hypha on a machine that names no realm", async () => {
		const { run } = session();

		const answer = refused(await run({ action: "sessions", id: QUEST }));

		expect(answer.guidance).toBe(
			`⊘ No hypha with id "${QUEST}". Pass a hypha's id, or leave id out to list every hypha's sessions.`,
		);
	});
});
