/**
 * The workflow wired into pi, on a machine a person sits at, whose
 * config lists the realms that carry: a carried line typed on that
 * machine is kept only where its node says the message may leave. On
 * 17 December a rig's node marked a need as staying, and the cell
 * beside its sender kept the line whole in a record that travels.
 */

import { mkdirSync } from "node:fs";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { Message } from "../../../lib/mesh/message.ts";
import {
	keepsMarks,
	type MarkAnswer,
	type MarkingNode,
	markingNode,
} from "../../lib/mesh/support/marking-node.ts";
import {
	config,
	laid,
	QUEST,
	refHere,
	SESSION,
	session,
	WORDS,
} from "./wired.ts";

const { lineNeedText } = await import("../../../lib/mesh/line-need.ts");
const { readLines } = await import(
	"../../../lib/internal/quest/documents/person-lines.ts"
);
const { thisMachine } = await import(
	"../../../lib/internal/machine/machine.ts"
);

const MESSAGE = "1797492734081-0SPR3Y-1-77aa01bc";

describe("a carried line typed on a machine whose config lists realms", () => {
	let node: MarkingNode | undefined;
	/** What the node's judge answered of each message, by its id. */
	let judged: Record<string, boolean> = {};
	beforeEach(async () => {
		judged = {};
		vi.stubEnv("MYCELIUM_WORKER_SOCKET", "");
		vi.stubEnv("AGENTS_RUNTIME_DIR", laid("run"));
		mkdirSync(laid("run", "mycelium"), { recursive: true });
		config({ sections: { "line-needs": { realms: ["tern"] } } });
		const marks = keepsMarks(thisMachine());
		const answer: MarkAnswer = (asked) => {
			if (asked.ask === "hello") {
				return JSON.stringify({ id: asked.id, version: 1 });
			}
			if (asked.ask !== "get") return marks(asked);
			const keys = Array.isArray(asked.keys) ? asked.keys : [];
			const records = keys.flatMap((key: string) => {
				const message = key.slice("leaves:".length);
				const leaves = judged[message];
				return leaves === undefined
					? []
					: [{ key, kind: "leaves", heard: 1, message, leaves }];
			});
			return JSON.stringify({ id: asked.id, records });
		};
		node = await markingNode(laid("run", "mycelium", "tern.sock"), answer);
	});
	afterEach(async () => {
		await node?.close();
		node = undefined;
	});

	const frame = (machine = thisMachine()) =>
		lineNeedText({
			at: "2026-12-16T04:00:00.000Z",
			session: "session-b",
			address: "T3RN01",
			machine,
			how: "typed",
			words: WORDS,
		});
	/** The need as the mesh keeps it, sent by a cell of this machine. */
	const need = (machine?: string): Message => ({
		v: 1,
		id: MESSAGE,
		at: "2026-12-16T04:00:02.000Z",
		from: "0SPR3Y",
		to: ["@K3STRL"],
		intent: "finding",
		text: frame(machine),
		pid: 1,
		bears: "typed-line",
	});
	const held = () => readLines(laid("quests", QUEST)).lines;
	/** Whether the node was asked for a record of what leaves. */
	const askedOfLeaving = () =>
		(node?.heard.flat() ?? []).filter(
			(asked) => (asked as { ask?: string }).ask === "get",
		);

	it("is kept by nothing where the node marked its message as staying, and is counted", async () => {
		judged[MESSAGE] = false;
		const { hands, starts, ends, counted } = session();
		await starts();

		hands([need()]);
		await ends();

		expect(held(), "the taker's hypha's lines").toEqual([]);
		expect(counted).toEqual([
			{
				at: expect.any(String),
				mechanism: "line-leaves",
				fired: 0,
				session: SESSION,
				ref: await refHere(WORDS),
				why: "this machine's node marked its message as staying here",
			},
		]);
	});

	it("is kept where the node says its message may leave, and is counted", async () => {
		judged[MESSAGE] = true;
		const { hands, starts, ends, counted } = session();
		await starts();

		hands([need()]);
		await ends();

		expect(held()).toMatchObject([
			{ words: WORDS, sentBy: "0SPR3Y", came: { need: "77aa01bc" } },
		]);
		expect(counted).toMatchObject([
			{ mechanism: "line-leaves", fired: 1, ref: await refHere(WORDS) },
		]);
		expect(askedOfLeaving()).toEqual([
			{ id: 2, ask: "get", keys: [`leaves:${MESSAGE}`] },
		]);
	});

	it("is kept by nothing while the node says nothing of its message, and is asked of again when the message is next read", async () => {
		vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });
		try {
			const { hands, reads, starts, ends, counted } = session();
			await starts();

			hands([need()]);
			for (let asks = 1; asks <= 5; asks += 1) {
				await vi.waitFor(() => expect(askedOfLeaving()).toHaveLength(asks));
				await vi.advanceTimersByTimeAsync(2_000);
			}
			await vi.waitFor(() => expect(counted).toHaveLength(1));
			const before = held().length;
			judged[MESSAGE] = true;
			await reads(`Mesh message [77aa01bc]:\n${frame()}`, "custom", {
				messages: [need()],
			});
			await ends();

			expect(before, "lines held while the node said nothing").toBe(0);
			expect(counted).toMatchObject([
				{
					fired: 0,
					why: "this machine's node said nothing of whether its message may leave",
				},
				{ fired: 1 },
			]);
			expect(held()).toMatchObject([{ words: WORDS, sentBy: "0SPR3Y" }]);
		} finally {
			vi.useRealTimers();
		}
	});

	it("is kept by nothing where it came as the words a session was started with, which name no message", async () => {
		judged[MESSAGE] = true;
		const { reads, ends, counted } = session();

		await reads(frame());
		await ends();

		expect(held()).toEqual([]);
		expect(counted).toMatchObject([
			{
				mechanism: "line-leaves",
				fired: 0,
				why: "the mesh named no message it came in, so no node could be asked whether it may leave",
			},
		]);
		expect(askedOfLeaving()).toEqual([]);
	});

	it("is kept with no node asked where it was typed on another machine, since it crossed a link to come", async () => {
		const { hands, starts, ends, counted } = session();
		await starts();

		hands([need("osprey")]);
		await ends();

		expect(held()).toMatchObject([
			{ words: WORDS, node: { kind: "elsewhere", machine: "osprey" } },
		]);
		expect(counted).toEqual([]);
		expect(askedOfLeaving()).toEqual([]);
	});
});
