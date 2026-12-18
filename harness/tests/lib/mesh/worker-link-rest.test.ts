/**
 * A worker's link resting while its node holds the session frozen: it
 * hangs up both connections with what it wrote gone, dials nothing
 * until it is woken, and then takes up as after a drop, so what was
 * sent to the session meanwhile reaches it.
 */

import { describe, expect, it } from "vitest";
import { quietFor, until } from "../../support/until.ts";
import {
	agreed,
	link,
	linked,
	message,
	node,
	presence,
	RETRY_MS,
	stamped,
	useStandInNode,
} from "../../support/worker-node.ts";

useStandInNode();

/** How many of a stand-in node's connections still stand. */
const standing = (held: Awaited<ReturnType<typeof node>>) =>
	held.connections.filter((on) => !on.socket.destroyed).length;

describe("a worker's link resting while its session is frozen", () => {
	it("hangs up both connections, the presence it said last heard first", async () => {
		const held = await node(agreed());
		linked();
		link?.present(presence());
		await until("the watch opens", () => held.connections.length === 2);
		const parked = { ...presence(), parked: true };

		link?.present(parked);
		await link?.rest();
		await until("its node hears both hang up", () => standing(held) === 0);

		expect(held.connections[0]?.said.at(-1)).toEqual({
			Presence: { presence: parked },
		});
	});

	it("dials nothing while it rests, whatever is said to it", async () => {
		const held = await node(agreed());
		const session = linked();
		link?.present(presence());
		await until("the watch opens", () => held.connections.length === 2);

		await link?.rest();
		link?.present({ ...presence(), busy: true });
		link?.relay(message("5-W0RK3R-42-ee"));
		link?.leasesChanged();
		await quietFor(RETRY_MS);

		expect(held.connections).toHaveLength(2);
		expect(session.refused).toEqual([]);
		expect(session.went, "its send waits, told as nothing yet").toEqual([]);
	});

	it("says at the wake the presence and the send that waited, and watches again", async () => {
		const held = await node(agreed());
		const session = linked();
		link?.present(presence());
		await until("the watch opens", () => held.connections.length === 2);
		await link?.rest();
		const awake = { ...presence(), busy: true };
		link?.present(awake);
		link?.relay(message("5-W0RK3R-42-ee"));

		link?.wake();
		await until("both open again", () => held.connections.length === 4);
		await until("its send is answered", () => session.went.length === 1);

		expect(held.connections[2]?.said).toEqual([
			{ Presence: { presence: awake } },
			{ Send: { message: message("5-W0RK3R-42-ee") } },
		]);
		expect(session.went).toEqual([["5-W0RK3R-42-ee", true]]);
	});

	it("takes up at the wake from the last it heard, so what came meanwhile is kept", async () => {
		const before = stamped(2_000, "KP0L6A", "aa");
		const meanwhile = stamped(1_000, "KP0L6A", "bb");
		let frozen = false;
		const held = await node((asked, on) =>
			"Watch" in asked
				? [
						'{"Ok":"Watching"}',
						JSON.stringify({
							MessagesChanged: {
								messages: [message(frozen ? meanwhile : before)],
							},
						}),
					]
				: agreed()(asked, on),
		);
		const session = linked();
		link?.present(presence());
		await until("what its node held is kept", () => session.kept.length === 1);

		await link?.rest();
		frozen = true;
		link?.wake();
		await until("what came meanwhile is kept", () => session.kept.length === 2);

		expect(held.connections[3]?.said).toEqual([
			{ Watch: { session: "sess-1", groups: null, since: before } },
		]);
		expect(session.kept.map(({ id }) => id)).toEqual([before, meanwhile]);
	});

	it("rests at once with nothing held, and wakes to nothing it wasn't resting from", async () => {
		const held = await node(agreed());
		linked();

		await link?.rest();
		link?.wake();
		await link?.rest();
		link?.present(presence());
		await quietFor(RETRY_MS);
		expect(held.connections, "at rest it holds nothing").toHaveLength(0);

		link?.wake();
		link?.wake();
		await until("the watch opens", () => held.connections.length === 2);
		await quietFor(RETRY_MS);
		expect(held.connections, "woken once").toHaveLength(2);
	});

	it("opens nothing again once it is closed at rest", async () => {
		const held = await node(agreed());
		linked();
		link?.present(presence());
		await until("the watch opens", () => held.connections.length === 2);

		await link?.rest();
		link?.close();
		link?.wake();
		await quietFor(RETRY_MS);

		expect(held.connections).toHaveLength(2);
	});
});
