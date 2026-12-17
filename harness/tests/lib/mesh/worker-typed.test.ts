/**
 * A line said typed at a worker socket: on the connection that holds
 * the session's presence, after the node took that presence, and of
 * that session alone; and a start's first words asked of there, the
 * same way.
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

const SHA = "b".repeat(64);
const AT = Date.parse("2026-12-16T18:00:00.000Z");
const SAID = { session: "sess-1", sha: SHA, at: AT };

useStandInNode();

/** The node as agreed, answering each `Typed` with `answer`. */
const marking =
	(answer: string): Answer =>
	(asked, on) =>
		"Typed" in asked ? [answer] : agreed()(asked, on);

/** A link whose presence its node holds, and that node. */
async function held(answer: Answer): Promise<Node> {
	const standIn = await node(answer);
	const session = linked();
	link?.present(presence());
	await answersRead(session);
	return standIn;
}

describe("a line said typed at a worker socket", () => {
	it("goes on the connection that holds the session's presence, after it, as the session, its sum and when", async () => {
		const standIn = await held(marking('{"Ok":"Typed"}'));

		expect(await link?.typed(SAID)).toEqual({ kind: "taken" });

		const [holding] = standIn.connections;
		const said = holding?.said ?? [];
		const at = said.findIndex((one) => "Typed" in (one as object));
		expect(said[at], "said whole, and nothing else").toEqual({ Typed: SAID });
		expect(
			said.slice(0, at).some((one) => "Presence" in (one as object)),
			"after the presence",
		).toBe(true);
		const elsewhere = standIn.connections
			.slice(1)
			.flatMap((on) => on.said)
			.filter((one) => "Typed" in (one as object));
		expect(elsewhere, "and on no other connection").toEqual([]);
	});

	it("is never written for a session the connection doesn't hold", async () => {
		const standIn = await held(marking('{"Ok":"Typed"}'));

		const answer = await link?.typed({ ...SAID, session: "another" });

		expect(answer?.kind).toBe("refused");
		expect(
			standIn.connections.flatMap((on) => on.said),
			"the node is told nothing of it",
		).not.toContainEqual(expect.objectContaining({ Typed: expect.anything() }));
	});

	it("is never written before the node holds the presence", async () => {
		const standIn = await node(marking('{"Ok":"Typed"}'));
		linked();

		expect(await link?.typed(SAID)).toEqual({ kind: "unreached" });
		expect(standIn.connections, "no connection was opened for it").toEqual([]);
	});

	it("reads a node from before marks as one, and the link stands", async () => {
		const standIn = await held(
			marking(
				'{"Err":"not an ask of the worker socket: unknown variant `Typed`"}',
			),
		);

		expect(await link?.typed(SAID)).toEqual({ kind: "older" });
		expect(standIn.connections[0]?.socket.destroyed, "still held").toBe(false);
	});

	it("keeps a refusal's line", async () => {
		const why =
			"sess-1 isn't the session this connection holds, so no line is marked typed for it: say `Typed` on the connection that holds its presence";
		await held(marking(JSON.stringify({ Err: why })));

		expect(await link?.typed(SAID)).toEqual({ kind: "refused", why });
	});

	it("answers that no node was reached where the connection drops before its answer", async () => {
		// A node that takes the line and says nothing.
		const standIn = await held((asked, on) =>
			"Typed" in asked ? [] : agreed()(asked, on),
		);

		const answering = link?.typed(SAID);
		await until("the node has the line", () =>
			(standIn.connections[0]?.said ?? []).some(
				(one) => "Typed" in (one as object),
			),
		);
		standIn.connections[0]?.socket.destroy();

		expect(await answering).toEqual({ kind: "unreached" });
	});
});

describe("a start's first words asked of at a worker socket", () => {
	const ASKED = { session: "sess-1", sha: SHA };
	const MARK = { surface: "ostiole", at: AT, typed: true };

	/** The node as agreed, answering each `WasStarted` with `answer`. */
	const vouching =
		(answer: string): Answer =>
		(asked, on) =>
			"WasStarted" in asked ? [answer] : agreed()(asked, on);

	it("goes on the connection that holds the session's presence, after it, and reads the mark", async () => {
		const standIn = await held(
			vouching(JSON.stringify({ Ok: { WasStarted: MARK } })),
		);

		expect(await link?.started(ASKED)).toEqual({ kind: "marked", mark: MARK });

		const [holding] = standIn.connections;
		const said = holding?.said ?? [];
		const at = said.findIndex((one) => "WasStarted" in (one as object));
		expect(said[at], "asked whole, and nothing else").toEqual({
			WasStarted: ASKED,
		});
		expect(
			said.slice(0, at).some((one) => "Presence" in (one as object)),
			"after the presence",
		).toBe(true);
		expect(
			standIn.connections
				.slice(1)
				.flatMap((on) => on.said)
				.filter((one) => "WasStarted" in (one as object)),
			"and on no other connection",
		).toEqual([]);
	});

	it("is never written for another session, nor before the node holds the presence", async () => {
		const standIn = await node(vouching('{"Ok":{"WasStarted":null}}'));
		const session = linked();

		expect(await link?.started(ASKED), "before the presence").toEqual({
			kind: "unreached",
		});
		link?.present(presence());
		await answersRead(session);
		const another = await link?.started({ ...ASKED, session: "another" });

		expect(another?.kind, "another session's").toBe("refused");
		expect(
			standIn.connections.flatMap((on) => on.said),
			"the node is asked nothing of either",
		).not.toContainEqual(
			expect.objectContaining({ WasStarted: expect.anything() }),
		);
	});

	it("reads null, and a node from before the word, each as it is, and the link stands", async () => {
		const standIn = await held((asked, on) => {
			if (!("WasStarted" in asked)) return agreed()(asked, on);
			const asks = on.said.filter((one) => "WasStarted" in (one as object));
			return asks.length === 1
				? ['{"Ok":{"WasStarted":null}}']
				: [
						'{"Err":"not an ask of the worker socket: unknown variant `WasStarted`"}',
					];
		});

		expect(await link?.started(ASKED)).toEqual({ kind: "unmarked" });
		expect(await link?.started(ASKED)).toEqual({ kind: "older" });
		expect(standIn.connections[0]?.socket.destroyed, "still held").toBe(false);
	});

	it("answers that no node was reached where the connection drops before its answer", async () => {
		const standIn = await held((asked, on) =>
			"WasStarted" in asked ? [] : agreed()(asked, on),
		);

		const answering = link?.started(ASKED);
		await until("the node has the ask", () =>
			(standIn.connections[0]?.said ?? []).some(
				(one) => "WasStarted" in (one as object),
			),
		);
		standIn.connections[0]?.socket.destroy();

		expect(await answering).toEqual({ kind: "unreached" });
	});
});
