/**
 * A close of one hypha this machine's files hold no record of, asked
 * of the machine its node says keeps it: what that machine did is the
 * call's answer, in its words; what it refused is the call's refusal,
 * with nothing changed; and where nothing could be asked there, the
 * refusal that names whom to ask stands, with why after it. An undo
 * of such a close goes the same way, and a batch asks no machine.
 */

import { chmodSync, copyFileSync, readFileSync, writeFileSync } from "node:fs";
import { createServer } from "node:net";
import { join } from "node:path";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { createQuestState } from "../../../../../extensions/quest-workflow/state.ts";
import { handle } from "../../../../../extensions/quest-workflow/transitions.ts";
import {
	type Asked,
	closeFar,
	undoFar,
} from "../../../../../extensions/quest-workflow/verbs/far/close.ts";
import type { ActRoad } from "../../../../../extensions/quest-workflow/verbs/far/close-asked.ts";
import type { FarAsk } from "../../../../../extensions/quest-workflow/verbs/far/far.ts";
import {
	type QuestResult,
	refuse,
} from "../../../../../lib/core/quest/verbs/shared.ts";
import type { NodeRan } from "../../../../../lib/internal/machine/node.ts";
import { socketName } from "../../../../../lib/internal/socket-name.ts";
import type { Hypha, HyphaRecord } from "../../../../../lib/mesh/hyphae.ts";
import { WORKER_SOCKET_VARIABLE } from "../../../../../lib/mesh/worker-socket.ts";
import { fakePi } from "../../../../support/fake-pi.ts";
import { caseFolder, refused, succeeded } from "../../_helpers.ts";
import "./acts-stand-in.sh";

const TAG = "AVB9W0";
const QUEST = `QEST-20261218-${TAG}`;
const OTHER = "QEST-20261217-MAJWMS";
const WHY = "a throwaway of a proof, ended";
const NAMED = `${QUEST} («A Throwaway of a Proof»)`;

const record = (over: Partial<HyphaRecord> = {}): HyphaRecord => ({
	id: QUEST,
	title: "A Throwaway of a Proof",
	status: "active",
	priority: "driving",
	documents: [{ name: "README.md", size: 120 }],
	more: 0,
	...over,
});

/** This machine's own refusal of a close that named `ids` it has no record of. */
const noneHere = (...ids: string[]) =>
	refuse(
		`Refusing the batch; nothing was changed:\n${ids.map((id) => `- Hypha ${id} not found.`).join("\n")}`,
	);

/** A road whose act ends as `ran` says, and what it was asked with. */
function road(ran: Partial<NodeRan>) {
	const asked: { words: readonly string[]; input: string }[] = [];
	const acts: ActRoad = (words, _signal, input) => {
		asked.push({ words, input });
		return Promise.resolve({ code: 0, stdout: "", stderr: "", ...ran });
	};
	return { acts, asked };
}

/** What a close asks by: a node that says osprey keeps the hypha, and `over`. */
function by(over: Partial<Asked> = {}, heard?: Hypha): Asked {
	const ask: FarAsk = () =>
		Promise.resolve(heard ?? { record: record(), from: "osprey" });
	return {
		ask,
		present: () => Promise.resolve([]),
		pause: () => Promise.resolve(),
		...over,
	};
}

const answers = (did: string, said: string) => ({
	stdout: `${JSON.stringify({ did, said })}\n`,
});

let session = createQuestState({ questsRoot: "/nowhere" });
beforeEach(() => {
	session = createQuestState({ questsRoot: "/nowhere" });
});

const autolyse = (asked: Asked, id = QUEST, here = noneHere(id)) =>
	closeFar(session, { action: "conclude", id }, here, undefined, asked);

describe("a close of one hypha another machine keeps", () => {
	it("is asked of that machine, and what it did is the call's answer", async () => {
		const { acts, asked } = road(
			answers("autolysed", "osprey autolysed it for its asker K3STRL."),
		);

		const answer = succeeded(await autolyse(by({ acts })));

		expect(asked).toEqual([
			{
				words: ["act", "hypha-close", "--on", "osprey", "--input"],
				input: `{"id":"${QUEST}","act":"autolyse"}\n`,
			},
		]);
		expect(answer.message).toBe(
			"osprey autolysed it for its asker K3STRL. osprey keeps its record and did this itself, with no session there asked.",
		);
		expect(answer.details).toEqual({
			far: { machine: "osprey", id: QUEST, did: "autolysed" },
		});
	});

	it("feeds a regress its reason, and a dry run that it is one", async () => {
		const { acts, asked } = road(answers("would", "osprey would regress it."));

		await closeFar(
			session,
			{ action: "retire", id: QUEST, reason: WHY, dryRun: true },
			noneHere(QUEST),
			undefined,
			by({ acts }),
		);

		expect(asked[0]?.input).toBe(
			`{"id":"${QUEST}","act":"regress","reason":"${WHY}","dryRun":true}\n`,
		);
	});

	it("asks by the long id the node's record says, for a hypha named by its tag", async () => {
		const { acts, asked } = road(answers("autolysed", "osprey autolysed it."));

		await autolyse(by({ acts }), TAG);

		expect(asked[0]?.input).toBe(`{"id":"${QUEST}","act":"autolyse"}\n`);
	});

	it("says that machine's refusal in its words, and that nothing was changed", async () => {
		const { acts } = road({
			code: 5,
			stderr: `pi-hypha-close-at-home: osprey's record of ${QUEST} names K3STRL as its asker, not SK1FF2, so it closes for K3STRL alone: tell K3STRL by mesh_send why it should close, and leave it open.\n`,
		});

		const answer = refused(await autolyse(by({ acts })));

		expect(answer.guidance).toBe(
			`osprey keeps ${NAMED} and was asked to autolyse it, with no session there asked. Nothing was changed: osprey's record of ${QUEST} names K3STRL as its asker, not SK1FF2, so it closes for K3STRL alone: tell K3STRL by mesh_send why it should close, and leave it open.`,
		);
	});

	it("says it is not known whether it closed where the answer was cut, and how to find out", async () => {
		const { acts } = road({ stdout: '{"did":"autol' });

		const answer = refused(await autolyse(by({ acts })));

		expect(answer.guidance).toBe(
			`osprey keeps ${NAMED} and was asked to autolyse it, with no session there asked, and its answer did not arrive whole, so whether it did is not known. \`hypha show\` with id ${QUEST} reads its status there; where it stands as it was, ask again: osprey does nothing twice.`,
		);
	});

	it("keeps the refusal that names whom to ask where that machine declares no such act, with the node's words after it", async () => {
		const { acts } = road({
			code: 255,
			stderr: "mycelium act: osprey declares no act named hypha-close.\n",
		});

		const answer = refused(await autolyse(by({ acts })));

		expect(answer.guidance).toBe(
			`⊘ Refusing the batch; nothing was changed:\n- This room's files hold no record of ${NAMED}, which is kept on osprey, so nothing here closes it: the machine that keeps a hypha's record judges its close from what only it holds. Ask a session on osprey to autolyse it, by \`mesh_send\` with the id; \`mesh_groups\` says which sessions are on osprey. osprey was not asked to autolyse it itself: its node says: osprey declares no act named hypha-close.`,
		);
	});

	it("asks no machine where the session has no road to its node's acts", async () => {
		const answer = refused(await autolyse(by({ acts: undefined })));

		expect(answer.guidance).toMatch(
			/`mesh_groups` says which sessions are on osprey\.$/u,
		);
	});

	it("asks no machine where the node names none that keeps it", async () => {
		const { acts, asked } = road({});

		const answer = refused(await autolyse(by({ acts }, { record: record() })));

		expect(asked).toEqual([]);
		expect(answer.guidance).toContain("which is kept on another machine");
	});

	it("asks no machine for a record of another hypha than the one named", async () => {
		const { acts, asked } = road({});

		await autolyse(
			by({ acts }, { record: record({ id: OTHER }), from: "osprey" }),
		);

		expect(asked).toEqual([]);
	});

	it("asks no machine to close any hypha of a batch, whose refusal says nothing was changed", async () => {
		const { acts, asked } = road({});

		const answer = refused(
			await autolyse(by({ acts }), `${QUEST},${OTHER}`, noneHere(QUEST, OTHER)),
		);

		expect(asked).toEqual([]);
		expect(answer.guidance).toContain("nothing was changed");
	});

	it("asks no machine where the refusal is of something else", async () => {
		const { acts, asked } = road({});
		const held = refuse("The person wrote in the session of the hypha.");

		expect(await autolyse(by({ acts }), QUEST, held)).toEqual(held);
		expect(asked).toEqual([]);
	});

	it("asks the mesh to wake the sessions parked on a hypha that machine closed, and says whom", async () => {
		const { acts } = road(answers("regressed", "osprey regressed it."));
		const woken: string[] = [];
		const wakes: Asked["wakes"] = (id, how) => {
			woken.push(`${id} ${how}`);
			return "Sent T3RN22 its ending's ask.";
		};

		const answer = succeeded(
			await closeFar(
				session,
				{ action: "retire", id: QUEST, reason: WHY },
				noneHere(QUEST),
				undefined,
				by({ acts, wakes }),
			),
		);

		expect(woken).toEqual([`${QUEST} retired`]);
		expect(answer.message).toMatch(/ Sent T3RN22 its ending's ask\.$/u);
	});

	it.each([
		["would", "a dry run"],
		["already", "a hypha closed already"],
	])("wakes nobody for %s, %s", async (did) => {
		const { acts } = road(answers(did, "osprey changed nothing."));
		const woken: string[] = [];

		await autolyse(
			by({
				acts,
				wakes: (id) => {
					woken.push(id);
					return undefined;
				},
			}),
		);

		expect(woken).toEqual([]);
	});
});

describe("an undo that names a hypha another machine keeps", () => {
	const none = refused(refuse("Nothing to undo: this session has made none."));
	const undo = (asked: Asked, id = QUEST, here: QuestResult = none) =>
		undoFar({ action: "undo", id }, here, undefined, asked);

	it("is asked of that machine, and what it undid is the call's answer", async () => {
		const { acts, asked } = road(
			answers("undone", "osprey undid the close K3STRL asked for."),
		);

		const answer = succeeded(await undo(by({ acts })));

		expect(asked[0]?.input).toBe(`{"id":"${QUEST}","act":"undo"}\n`);
		expect(answer.message).toBe(
			"osprey undid the close K3STRL asked for. osprey keeps its record and did this itself, with no session there asked.",
		);
	});

	it("says that machine's refusal, and that nothing was changed", async () => {
		const { acts } = road({
			code: 4,
			stderr: "pi-hypha-close-at-home: osprey holds no close of it.\n",
		});

		const answer = refused(await undo(by({ acts })));

		expect(answer.guidance).toBe(
			`osprey keeps ${NAMED} and was asked to undo its close, with no session there asked. Nothing was changed: osprey holds no close of it.`,
		);
	});

	it("keeps this machine's refusal where nothing could be asked there, with why after it", async () => {
		const { acts } = road({ code: 64, stderr: "error: unexpected argument" });

		const answer = refused(await undo(by({ acts })));

		expect(answer.guidance).toBe(
			`${none.guidance} osprey was not asked to undo its close itself: this machine's mycelium is from before an act could be fed anything.`,
		);
	});

	it.each([
		["a tag", TAG],
		["no id", ""],
	])("asks nothing for an undo that names %s", async (_, id) => {
		const { acts, asked } = road({});

		expect(await undo(by({ acts }), id)).toEqual(none);
		expect(asked).toEqual([]);
	});

	it("asks nothing for an undo this machine made", async () => {
		const { acts, asked } = road({});
		const made = { ok: true, message: "Undid conclude of 1 hypha." } as const;

		expect(await undo(by({ acts }), QUEST, made)).toEqual(made);
		expect(asked).toEqual([]);
	});
});

describe("the hypha tool closing a hypha another machine keeps", () => {
	const folder = caseFolder("far-close-there-");
	const STAND_IN = join(import.meta.dirname, "acts-stand-in.sh");

	/**
	 * A room whose node says osprey keeps the one hypha, with a
	 * `mycelium` on its path that ends the act as `ran` says.
	 */
	async function room(ran: { out?: string; err?: string; code: number }) {
		const socket = join(folder.root, "worker.sock");
		vi.stubEnv(WORKER_SOCKET_VARIABLE, socket);
		vi.stubEnv("XDG_STATE_HOME", join(folder.root, "state"));
		vi.stubEnv("PATH", folder.root);
		copyFileSync(STAND_IN, join(folder.root, "mycelium"));
		chmodSync(join(folder.root, "mycelium"), 0o755);
		writeFileSync(join(folder.root, "out"), ran.out ?? "");
		writeFileSync(join(folder.root, "err"), ran.err ?? "");
		writeFileSync(join(folder.root, "code"), `${ran.code}\n`);
		const server = createServer((client) => {
			client.setEncoding("utf8");
			client.on("data", (line: string) => {
				const ask = JSON.parse(line.trim()) as { Hyphae?: unknown };
				const said =
					ask.Hyphae === undefined
						? { Err: "no start is known" }
						: {
								Ok: {
									Hypha: {
										record: { ...record(), kind: "hypha" },
										from: "osprey",
									},
								},
							};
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
		const kept = (name: string) =>
			readFileSync(join(folder.root, name), "utf8");
		return { run, kept };
	}

	it("has the machine that keeps it autolyse it, by its node's act, and answers what it did", async () => {
		const { run, kept } = await room({
			out: JSON.stringify({ did: "autolysed", said: "osprey autolysed it." }),
			code: 0,
		});

		const answer = succeeded(await run({ action: "conclude", id: QUEST }));

		expect(kept("words")).toBe("act hypha-close --on osprey --input\n");
		expect(kept("fed")).toBe(`{"id":"${QUEST}","act":"autolyse"}\n`);
		expect(answer.message).toContain(
			"osprey autolysed it. osprey keeps its record and did this itself, with no session there asked.",
		);
	});

	it("says a regress that machine refuses, with nothing changed", async () => {
		const { run, kept } = await room({
			err: "pi-hypha-close-at-home: osprey has a session that still extends it.",
			code: 5,
		});

		const answer = refused(
			await run({ action: "retire", id: QUEST, reason: WHY }),
		);

		expect(kept("fed")).toBe(
			`{"id":"${QUEST}","act":"regress","reason":"${WHY}"}\n`,
		);
		expect(answer.guidance).toContain(
			"Nothing was changed: osprey has a session that still extends it.",
		);
	});

	it("has that machine undo the close, for an undo that names the hypha", async () => {
		const { run, kept } = await room({
			out: JSON.stringify({ did: "undone", said: "osprey undid its close." }),
			code: 0,
		});

		const answer = succeeded(await run({ action: "undo", id: QUEST }));

		expect(kept("fed")).toBe(`{"id":"${QUEST}","act":"undo"}\n`);
		expect(answer.message).toContain("osprey undid its close.");
	});

	it("says whom to ask where this machine's mycelium feeds no act", async () => {
		const { run } = await room({
			err: "error: unexpected argument '--input' found",
			code: 64,
		});

		const answer = refused(await run({ action: "conclude", id: QUEST }));

		expect(answer.guidance).toContain(
			"Ask a session on osprey to autolyse it, by `mesh_send` with the id; `mesh_groups` says which sessions are on osprey. osprey was not asked to autolyse it itself: this machine's mycelium is from before an act could be fed anything.",
		);
	});
});
