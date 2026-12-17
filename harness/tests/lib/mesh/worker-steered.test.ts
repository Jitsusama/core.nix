/**
 * A steer asked of at a worker socket: on the connection that holds
 * the session's presence, after the node took that presence, and what
 * each of the node's answers there reads as.
 */

import { describe, expect, it } from "vitest";
import { until } from "../../support/until.ts";
import {
	type Answer,
	agreed,
	answersRead,
	link,
	linked,
	type Node,
	node,
	presence,
	useStandInNode,
} from "../../support/worker-node.ts";

const ASKED = { address: "W0RK3R", name: "1-a.json", sha: "b".repeat(64) };
const MARK = { surface: "launcher", at: 1_797_517_000_000, typed: true };

useStandInNode();

/** Whether `said` is an ask of a steer. */
const asksSteered = (said: unknown): boolean =>
	typeof said === "object" && said !== null && "WasSteered" in said;

/** The node as agreed, answering each `WasSteered` with `answer`. */
const vouching =
	(answer: string): Answer =>
	(asked, on) =>
		"WasSteered" in asked ? [answer] : agreed()(asked, on);

/** A link whose presence its node holds, and that node. */
async function held(answer: Answer): Promise<Node> {
	const standIn = await node(answer);
	const session = linked();
	link?.present(presence());
	await answersRead(session);
	return standIn;
}

describe("a steer asked of at a worker socket", () => {
	it("goes on the connection that holds the session's presence, after it, and reads the vouch", async () => {
		const standIn = await held(
			vouching(JSON.stringify({ Ok: { WasSteered: MARK } })),
		);

		expect(await link?.steered(ASKED)).toEqual({
			kind: "vouched",
			vouch: MARK,
		});

		const [holding] = standIn.connections;
		const said = holding?.said ?? [];
		const at = said.findIndex(asksSteered);
		expect(said[at], "asked whole, and nothing else").toEqual({
			WasSteered: ASKED,
		});
		expect(
			said.slice(0, at).some((one) => "Presence" in (one as object)),
			"after the presence",
		).toBe(true);
		expect(
			standIn.connections
				.slice(1)
				.flatMap((on) => on.said)
				.filter(asksSteered),
			"and on no other connection",
		).toEqual([]);
	});

	it("reads a mark of no surface as a vouch that names none", async () => {
		await held(
			vouching('{"Ok":{"WasSteered":{"surface":null,"at":7,"typed":false}}}'),
		);

		expect(await link?.steered(ASKED)).toEqual({
			kind: "vouched",
			vouch: { at: 7, typed: false },
		});
	});

	it("reads null, and a refusal that names no presence going by the address, as nothing laid", async () => {
		const none =
			"this connection holds no presence that goes by W0RK3R, so it is told nothing of a steer sent there: ask on the connection that holds that session's presence";
		const standIn = await held((asked, on) => {
			if (!("WasSteered" in asked)) return agreed()(asked, on);
			return on.said.filter(asksSteered).length === 1
				? ['{"Ok":{"WasSteered":null}}']
				: [JSON.stringify({ Err: none })];
		});

		expect(await link?.steered(ASKED), "null").toEqual({ kind: "nothing" });
		expect(await link?.steered(ASKED), "refused").toEqual({ kind: "nothing" });
		expect(standIn.connections[0]?.socket.destroyed, "still held").toBe(false);
	});

	it("reads a node from before the word as one, and the link stands", async () => {
		const standIn = await held(
			vouching(
				'{"Err":"not an ask of the worker socket: unknown variant `WasSteered`, expected one of `Presence`"}',
			),
		);

		expect(await link?.steered(ASKED)).toEqual({ kind: "older" });
		expect(standIn.connections[0]?.socket.destroyed, "still held").toBe(false);
	});

	it("is never written before the node holds the presence, though the presence is said", async () => {
		const standIn = await node(vouching('{"Ok":{"WasSteered":null}}'));
		const session = linked();

		expect(await link?.steered(ASKED), "with no presence said").toBeUndefined();
		link?.present(presence());
		expect(
			await link?.steered(ASKED),
			"said as never asked, so it may be asked again",
		).toBeUndefined();
		await answersRead(session);

		expect(
			standIn.connections.flatMap((on) => on.said).filter(asksSteered),
			"the node is asked nothing of either",
		).toEqual([]);
		expect(await link?.steered(ASKED), "and once it holds it").toEqual({
			kind: "nothing",
		});
	});

	it("answers that no node was reached where the connection drops before its answer", async () => {
		// A node that takes the ask and says nothing.
		const standIn = await held((asked, on) =>
			"WasSteered" in asked ? [] : agreed()(asked, on),
		);

		const answering = link?.steered(ASKED);
		await until("the node has the ask", () =>
			(standIn.connections[0]?.said ?? []).some(asksSteered),
		);
		standIn.connections[0]?.socket.destroy();

		expect(await answering).toEqual({ kind: "unreached" });
	});
});
