/**
 * A question the machine's node asked starts its cell's turn and owes
 * no answer: nobody reads one sent back to the node, so the cell is
 * never asked it again. J181AW, 6 December: a desk cell's turn is
 * started this way, in words that say no answer is owed.
 *
 * A question is the node's where the node vouches for it: it serves
 * the question as written, or told it on the watch a worker's session
 * keeps. One only signed with a node's name, which any sender can
 * write, is a peer's, asked again unanswered, and the session's log
 * says it was read so.
 */

import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import { UNVOUCHED } from "../../../extensions/mesh-workflow/delivery.ts";
import { askOwnOnMesh } from "../../../lib/internal/session/own-on-mesh.ts";
import { ENVELOPE, type Message } from "../../../lib/mesh/message.ts";
import type { Said } from "../../../lib/mesh/receptor.ts";
import { dir, node, useStandInNode } from "../../support/worker-node.ts";
import { daemon, onMachine, servedAs } from "./support/daemon.ts";
import {
	fixture,
	fromElsewhere,
	noNode,
	peer,
	session,
	startSession,
} from "./support/mesh.ts";

useStandInNode();

type Session = Awaited<ReturnType<typeof startSession>>;

/** Past the time a question is asked again. */
const later = () => vi.setSystemTime(Date.now() + 5 * 60 * 1000 + 1000);
afterEach(() => vi.useRealTimers());

const WORDS = "an item waits at your desk: take it or pass it on";

/** A session looking at what it owes every 20 ms. */
const start = (env: NodeJS.ProcessEnv = {}) =>
	startSession(
		env,
		{ isIdle: () => true },
		[],
		undefined,
		undefined,
		undefined,
		20,
	);

/** `env`, on a machine its node named osprey. */
const onOsprey = (env: NodeJS.ProcessEnv) => onMachine(env, "osprey");

/** `env`, on a worker, whose node a session reaches by its worker socket. */
const onAWorker = (env: NodeJS.ProcessEnv): NodeJS.ProcessEnv =>
	onOsprey({ ...env, MYCELIUM_WORKER_SOCKET: join(dir, "worker.sock") });

/** The node's own question, as a worker's node keeps it in the folder. */
function nodes(): Message {
	return {
		v: ENVELOPE,
		id: `${Date.now()}-mycelium@osprey-7-93f450e9`,
		at: new Date().toISOString(),
		from: "mycelium@osprey",
		to: ["@7M6JKG"],
		intent: "question",
		text: WORDS,
		pid: 7,
	};
}

/** Lays `message` in the folder, as its file alone. */
function laid(message: Message): void {
	const folder = join(fixture.paths.mesh, "messages");
	// A session makes the folder as it starts, and one case lays before.
	mkdirSync(folder, { recursive: true });
	writeFileSync(
		join(folder, `${message.id}.json`),
		JSON.stringify(message),
		"utf8",
	);
}

/**
 * A worker's node that tells `told` on its watch, `after` that long:
 * a session's watch opens only once its link holds its presence, so
 * the node's say can come well after the file is read.
 */
const telling = (told: readonly Message[], after = 0) =>
	node((heard, on) => {
		if ("Presence" in heard) return ['{"Ok":"Present"}'];
		if (!("Watch" in heard)) return ['{"Err":"not asked of a worker"}'];
		const tells = JSON.stringify({ MessagesChanged: { messages: told } });
		if (after === 0) return ['{"Ok":"Watching"}', tells];
		setTimeout(() => on.socket.write(`${tells}\n`), after);
		return ['{"Ok":"Watching"}'];
	});

/** Past every wait for a node's say, which a worker's watch may still give. */
const PAST_EVERY_WAIT = { timeout: 8_000 };

/** What was handed over with a turn of its own. */
const turns = (sent: Session["sent"]) =>
	sent.filter((one) => JSON.stringify(one.options) === '{"triggerTurn":true}');

const said = (sent: Session["sent"]) =>
	sent.map((one) => String(one.message.content)).join("\n");

const unvouched = (entries: Session["entries"]) =>
	entries.filter((one) => one.type === UNVOUCHED);

/** The same words put to this session, signed by `from`. */
const asked = (from: string) =>
	fromElsewhere({
		from,
		intent: "question",
		to: ["@7M6JKG"],
		text: WORDS,
	});

/** Several looks at what is owed, none of which may ask it again. */
async function neverAskedAgain(sent: Session["sent"]): Promise<void> {
	vi.useFakeTimers({ toFake: ["Date"] });
	later();
	// any time: several looks, none of which may ask it again.
	await new Promise((done) => setTimeout(done, 100));
	expect(said(sent)).not.toContain("Asked again");
}

async function askedAgain(sent: Session["sent"]): Promise<void> {
	vi.useFakeTimers({ toFake: ["Date"] });
	later();
	await vi.waitFor(() =>
		expect(said(sent)).toContain("Asked again: this question was"),
	);
}

describe("a question put to a cell, by who asked it", () => {
	it("starts its turn and is never asked again, served by the machine's node as written", async () => {
		const served = new Map<string, Said>();
		const { sent, entries } = await start(onOsprey(await daemon({ served })));

		const question = asked("mycelium@osprey");
		served.set(question.id, servedAs(question));
		await vi.waitFor(() => expect(turns(sent)).toHaveLength(1));

		await neverAskedAgain(sent);
		expect(unvouched(entries), "the node's own was read as a peer's").toEqual(
			[],
		);
	});

	it("starts its turn and is never asked again, told on a worker's watch by its node", async () => {
		// On a worker the node keeps its own line in the folder itself,
		// and tells it under an id that holds its name.
		const told = nodes();
		await telling([told]);
		const { sent, entries } = await start(onAWorker(noNode()));
		laid(told);
		await vi.waitFor(() => expect(turns(sent)).toHaveLength(1));

		await neverAskedAgain(sent);
		expect(unvouched(entries), "the node's own was read as a peer's").toEqual(
			[],
		);
	});

	// A lane is started by the question its node woke it with, written
	// before the session that reads it, whose watch opens after its file
	// is read.
	it("starts its turn and is never asked again, laid before a worker's session started and told on its watch after", async () => {
		const told = nodes();
		laid(told);
		await telling([told], 500);
		const { sent, entries } = await start(onAWorker(noNode()));
		await vi.waitFor(
			() => expect(turns(sent)).toHaveLength(1),
			PAST_EVERY_WAIT,
		);

		await neverAskedAgain(sent);
		expect(unvouched(entries), "the node's own was read as a peer's").toEqual(
			[],
		);
	}, 15_000);

	// A question read from its file before its node would say it is
	// handed over as a peer's. Once the node does say it, it is owed
	// nothing: not asked again, and not counted as waiting on the cell.
	it("is asked no more, and counted as waiting on nobody, once its node serves it after it was read as a peer's", async () => {
		const holding: { served?: Map<string, Said> } = {};
		const { sent, entries, emit } = await start(
			onOsprey(await daemon(holding)),
		);
		const question = asked("mycelium@osprey");
		await vi.waitFor(() => expect(turns(sent)).toHaveLength(1));
		expect(unvouched(entries), "read as its node's before it was").toHaveLength(
			1,
		);
		expect(askOwnOnMesh({ emit }, session)?.unanswered).toEqual([
			"mycelium@osprey",
		]);

		holding.served = new Map([[question.id, servedAs(question)]]);

		await vi.waitFor(() =>
			expect(askOwnOnMesh({ emit }, session)?.unanswered).toEqual([]),
		);
		await neverAskedAgain(sent);
	});

	it("is asked again unanswered, signed by a peer", async () => {
		const { sent } = await start();

		asked("WCJQSG");
		await vi.waitFor(() => expect(turns(sent)).toHaveLength(1));

		await askedAgain(sent);
	});
});

describe("a question put to another cell, in the list of those unanswered", () => {
	/** The question, put to a peer on the mesh, and what the list then says. */
	async function listed(env: NodeJS.ProcessEnv, served?: Map<string, Said>) {
		peer("session-w", ["WCJQSG"], []);
		const { tools } = await start(env);
		const question = fromElsewhere({
			from: "mycelium@osprey",
			intent: "question",
			to: ["@WCJQSG"],
			text: WORDS,
		});
		served?.set(question.id, servedAs(question));
		const read = await tools
			.get("mesh_read")
			?.execute("call-1", { unanswered: true });
		return read?.content[0]?.text ?? "";
	}

	it("waits on nobody, served by the machine's node as written", async () => {
		const served = new Map<string, Said>();

		expect(await listed(onOsprey(await daemon({ served })), served)).toBe(
			"No question on the mesh is waiting on an answer.",
		);
	});

	it("waits on the cell it names, only signed with the node's name", async () => {
		expect(await listed(onOsprey(noNode()))).toContain(
			`from mycelium@osprey, 0 min, waiting on WCJQSG: ${WORDS}`,
		);
	});
});

// Any process of the account can lay a file under the node's name, and
// a session elsewhere can sign so over a link.
describe("a question only signed with a node's name", () => {
	it("is asked again as a peer's, and said so in the log, where no node vouches for it", async () => {
		const { sent, entries } = await start(onOsprey(noNode()));

		const question = asked("mycelium@osprey");
		await vi.waitFor(() => expect(turns(sent)).toHaveLength(1));

		await askedAgain(sent);
		expect(unvouched(entries)).toEqual([
			{
				type: UNVOUCHED,
				data: {
					id: question.id,
					from: "mycelium@osprey",
					why: expect.stringContaining(
						"this machine's node didn't say it to this session at a socket",
					),
				},
			},
		]);
	});

	it("is asked again as a peer's under another machine's node's name, which no node here vouches for", async () => {
		const served = new Map<string, Said>();
		const { sent, entries } = await start(onOsprey(await daemon({ served })));

		const question = asked("mycelium@kestrel");
		served.set(question.id, servedAs(question));
		await vi.waitFor(() => expect(turns(sent)).toHaveLength(1));

		await askedAgain(sent);
		expect(unvouched(entries)).toEqual([
			{
				type: UNVOUCHED,
				data: expect.objectContaining({
					id: question.id,
					why: expect.stringContaining(
						"it names another machine's node, which no node here vouches for",
					),
				}),
			},
		]);
	});

	// On a worker the path a node's own socket has at home is the lanes'
	// account's to bind, so what answers there is no node.
	it("is asked again as a peer's on a worker, though something at a node's daemon path serves it as written", async () => {
		const served = new Map<string, Said>();
		await telling([]);
		const { sent, entries } = await start(onAWorker(await daemon({ served })));

		const question = asked("mycelium@osprey");
		served.set(question.id, servedAs(question));
		await vi.waitFor(
			() => expect(turns(sent)).toHaveLength(1),
			PAST_EVERY_WAIT,
		);

		await askedAgain(sent);
		expect(unvouched(entries)).toEqual([
			{
				type: UNVOUCHED,
				data: expect.objectContaining({
					id: question.id,
					why: expect.stringContaining(
						"this machine's node didn't say it to this session at a socket",
					),
				}),
			},
		]);
	}, 15_000);
});
