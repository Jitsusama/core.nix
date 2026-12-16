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
import { ENVELOPE, type Message } from "../../../lib/mesh/message.ts";
import type { Said } from "../../../lib/mesh/receptor.ts";
import { dir, node, useStandInNode } from "../../support/worker-node.ts";
import { daemon, servedAs } from "./support/daemon.ts";
import {
	fixture,
	fromElsewhere,
	noNode,
	startSession,
} from "./support/mesh.ts";

useStandInNode();

type Session = Awaited<ReturnType<typeof startSession>>;

/** Past the time a question is asked again. */
const later = () => vi.setSystemTime(Date.now() + 5 * 60 * 1000 + 1000);
afterEach(() => vi.useRealTimers());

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
function onOsprey(env: NodeJS.ProcessEnv): NodeJS.ProcessEnv {
	const state = join(fixture.root, "state");
	mkdirSync(join(state, "mycelium"), { recursive: true });
	writeFileSync(join(state, "mycelium", "machine"), "osprey\n", "utf8");
	return { ...env, XDG_STATE_HOME: state };
}

/** What was handed over with a turn of its own. */
const turns = (sent: Session["sent"]) =>
	sent.filter((one) => JSON.stringify(one.options) === '{"triggerTurn":true}');

const said = (sent: Session["sent"]) =>
	sent.map((one) => String(one.message.content)).join("\n");

const unvouched = (entries: Session["entries"]) =>
	entries.filter((one) => one.type === UNVOUCHED);

const WORDS = "an item waits at your desk: take it or pass it on";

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
		const told: Message = {
			v: ENVELOPE,
			id: `${Date.now()}-mycelium@osprey-7-93f450e9`,
			at: new Date().toISOString(),
			from: "mycelium@osprey",
			to: ["@7M6JKG"],
			intent: "question",
			text: WORDS,
			pid: 7,
		};
		await node((heard) => {
			if ("Presence" in heard) return ['{"Ok":"Present"}'];
			if ("Watch" in heard) {
				return [
					'{"Ok":"Watching"}',
					JSON.stringify({ MessagesChanged: { messages: [told] } }),
				];
			}
			return ['{"Err":"not asked of a worker"}'];
		});
		const { sent, entries } = await start(
			onOsprey({
				...noNode(),
				MYCELIUM_WORKER_SOCKET: join(dir, "worker.sock"),
			}),
		);
		writeFileSync(
			join(fixture.paths.mesh, "messages", `${told.id}.json`),
			JSON.stringify(told),
			"utf8",
		);
		await vi.waitFor(() => expect(turns(sent)).toHaveLength(1));

		await neverAskedAgain(sent);
		expect(unvouched(entries), "the node's own was read as a peer's").toEqual(
			[],
		);
	});

	it("is asked again unanswered, signed by a peer", async () => {
		const { sent } = await start();

		asked("WCJQSG");
		await vi.waitFor(() => expect(turns(sent)).toHaveLength(1));

		await askedAgain(sent);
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
});
