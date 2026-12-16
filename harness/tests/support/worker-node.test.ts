import { connect, type Socket } from "node:net";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { until } from "./until.ts";
import { agreed, dir, type Node, node, useStandInNode } from "./worker-node.ts";

useStandInNode();

const PRESENCE = { Presence: { session: "sess-1" } };

/** A connection to the stand-in node that reads nothing it is sent. */
function unreading(): Socket {
	const socket = connect(join(dir, "worker.sock"));
	socket.pause();
	return socket;
}

/** Waits until the node's first connection heard a line and is gone. */
async function gone(held: Node): Promise<void> {
	await until(
		"the node hears the line and its connection is gone",
		() =>
			held.connections[0]?.said.length === 1 &&
			held.connections[0]?.socket.destroyed === true,
	);
}

// A socket's error nobody hears is thrown, and vitest fails a run that
// throws outside a case: so each case here fails its run, every case
// passed, where the node doesn't hear a link's close as one.
describe("the stand-in node, of a link that closed", () => {
	it("hears a line the link closed behind, and its answer goes nowhere", async () => {
		const held = await node(agreed());
		const socket = unreading();
		socket.on("connect", () => {
			socket.write(`${JSON.stringify(PRESENCE)}\n`);
			socket.destroy();
		});

		await gone(held);

		expect(held.connections[0]?.said).toEqual([PRESENCE]);
	});

	it("hears the close of a link that left its answer unread", async () => {
		const held = await node(agreed());
		const socket = unreading();
		socket.on("connect", () => socket.write(`${JSON.stringify(PRESENCE)}\n`));
		await until(
			"the node answers the line",
			() => held.connections[0]?.said.length === 1,
		);

		socket.destroy();

		await gone(held);
	});

	it("throws any other error of a connection, as one nobody hears is", async () => {
		const held = await node(agreed());
		const socket = unreading();
		await until("the node takes it", () => held.connections.length === 1);
		const fault = Object.assign(new Error("read EIO"), { code: "EIO" });

		expect(() => held.connections[0]?.socket.emit("error", fault)).toThrow(
			fault,
		);

		socket.destroy();
	});
});
