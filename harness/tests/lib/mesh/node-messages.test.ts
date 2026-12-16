/**
 * The node's watch of messages: each message as the node says it, read
 * back as the mesh's file has it, and the watch's lines heard in turn.
 */
import { mkdtempSync, rmSync } from "node:fs";
import { createServer, type Server, type Socket } from "node:net";
import { tmpdir } from "node:os";
import { join } from "node:path";
import {
	afterEach,
	beforeEach,
	describe,
	expect,
	it,
	type Mock,
	vi,
} from "vitest";
import type { Message } from "../../../lib/mesh/message.ts";
import {
	type MessageEvents,
	messageOfNode,
	messagesHeard,
	watchMessages,
} from "../../../lib/mesh/node-messages.ts";
import { SOCKET_ROOT } from "../../setup/temp-root.ts";

/** A message as mycelium's `Message` says it on a watch. */
const said = (fields: Record<string, unknown> = {}) => ({
	id: "1793046604647-OSPHT4-101-1a2b3c4d",
	at: "2026-11-21T18:00:00.000Z",
	from: "OSPHT4",
	groups: ["peer.wcjqsg", "quest.wcjqsg", "all"],
	intent: "question",
	text: "may I",
	pid: 101,
	...fields,
});

/** Events that keep what a watch says. */
function hearing(): MessageEvents & {
	ready: Mock<() => void>;
	heard: Mock<(message: Message) => void>;
	ended: Mock<() => void>;
} {
	return {
		ready: vi.fn<() => void>(),
		heard: vi.fn<(message: Message) => void>(),
		ended: vi.fn<() => void>(),
	};
}

describe("a message as the node says it", () => {
	it("reads as the mesh's file has it, its groups as targets", () => {
		expect(
			messageOfNode(
				said({
					re: "1793046600000-WCJQSG-7-00000000",
					hosted: true,
					invite: "#harness",
					endsHold: true,
					fromRealm: "work",
				}),
			),
		).toEqual({
			v: 1,
			id: "1793046604647-OSPHT4-101-1a2b3c4d",
			at: "2026-11-21T18:00:00.000Z",
			from: "OSPHT4",
			to: ["@WCJQSG", "#quest/wcjqsg", "#all"],
			intent: "question",
			text: "may I",
			pid: 101,
			hosted: true,
			invite: "#harness",
			re: "1793046600000-WCJQSG-7-00000000",
			endsHold: true,
			fromRealm: "work",
		});
	});

	it("is none without its process, or bound for another realm", () => {
		const { pid: _pid, ...unsent } = said();
		expect(messageOfNode(unsent), "no process").toBeUndefined();
		expect(
			messageOfNode(said({ forRealm: "work" })),
			"another realm's",
		).toBeUndefined();
		expect(messageOfNode({ ...said(), groups: "all" }), "no groups").toBe(
			undefined,
		);
	});
});

describe("the lines a watch of messages says", () => {
	it("is ready at its yes, then hears the latest and each one after", () => {
		const events = hearing();
		const end = vi.fn();
		const hear = messagesHeard(events, end);
		hear(JSON.stringify({ Ok: "Watching" }));
		expect(events.ready, "ready at its yes").toHaveBeenCalledTimes(1);
		hear(JSON.stringify({ SessionsChanged: { sessions: [] } }));
		hear(
			JSON.stringify({
				MessagesChanged: { messages: [said({ id: "1-A-1-a" })] },
			}),
		);
		hear(JSON.stringify({ Message: { message: said({ id: "2-A-1-b" }) } }));
		hear(JSON.stringify({ SessionForgotten: { id: "s" } }));
		hear(JSON.stringify({ SomethingNewer: {} }));
		expect(
			events.heard.mock.calls.map(([message]) => message.id),
			"each message, in turn",
		).toEqual(["1-A-1-a", "2-A-1-b"]);
		expect(end, "sessions and newer events end nothing").not.toHaveBeenCalled();
	});

	it("passes a session's line over unread, whatever it holds", () => {
		const events = hearing();
		const end = vi.fn();
		const hear = messagesHeard(events, end);
		hear(JSON.stringify({ Ok: "Watching" }));
		const parse = vi.spyOn(JSON, "parse");
		try {
			// A node that sends sessions to every watch says each one whole.
			hear(JSON.stringify({ SessionsChanged: { sessions: [{ id: "s" }] } }));
			hear(JSON.stringify({ SessionChanged: { session: { id: "s" } } }));
			hear(JSON.stringify({ SessionForgotten: { id: "s" } }));
			hear('{"SessionChanged":{"session":{"id":"cut sho');
			expect(parse, "no session's line is parsed").not.toHaveBeenCalled();
		} finally {
			parse.mockRestore();
		}
		expect(end, "nor ends the watch").not.toHaveBeenCalled();
		hear(JSON.stringify({ Message: { message: said({ id: "3-A-1-c" }) } }));
		expect(
			events.heard.mock.calls.map(([message]) => message.id),
			"a message after them is still heard",
		).toEqual(["3-A-1-c"]);
	});

	it("passes over a message it can't read, and ends at a line it can't", () => {
		const events = hearing();
		const end = vi.fn();
		const hear = messagesHeard(events, end);
		hear(JSON.stringify({ Ok: "Watching" }));
		hear(JSON.stringify({ Message: { message: { id: "torn" } } }));
		expect(events.heard, "the torn one passed over").not.toHaveBeenCalled();
		expect(end, "a torn message ends nothing").not.toHaveBeenCalled();
		hear("not json");
		expect(end, "a line it can't read").toHaveBeenCalledTimes(1);
	});

	it("ends at anything but its yes", () => {
		const events = hearing();
		const end = vi.fn();
		messagesHeard(events, end)(JSON.stringify({ Err: "no such request" }));
		expect(end, "a refusal").toHaveBeenCalledTimes(1);
		expect(events.ready, "never ready").not.toHaveBeenCalled();
	});
});

describe("a watch of messages on a node's socket", () => {
	let dir: string;
	let server: Server | undefined;
	let clients: Socket[];
	beforeEach(() => {
		// The run's short folder for sockets, where it names one: a socket's
		// path past 108 bytes, as under a quest's scratch, can't be listened on.
		dir = mkdtempSync(join(process.env[SOCKET_ROOT] ?? tmpdir(), "nm-"));
		clients = [];
	});
	afterEach(async () => {
		for (const client of clients) client.destroy();
		await new Promise<void>((done) => {
			if (server === undefined) done();
			else server.close(() => done());
		});
		server = undefined;
		rmSync(dir, { recursive: true, force: true });
	});

	it("asks for every group's messages, and for messages alone", async () => {
		const asks: string[] = [];
		const path = join(dir, "n.sock");
		server = createServer((client) => {
			clients.push(client);
			client.setEncoding("utf8");
			client.once("data", (ask: string) => {
				asks.push(ask);
				client.write(`${JSON.stringify({ Ok: "Watching" })}\n`);
			});
		});
		const listening = server;
		await new Promise<void>((done) => listening.listen(path, done));
		const events = hearing();

		const watch = watchMessages(path, events);
		await vi.waitFor(() => expect(events.ready).toHaveBeenCalledTimes(1));
		watch.close();

		expect(
			asks.map((ask) => JSON.parse(ask)),
			"what the node is asked",
		).toEqual([{ Watch: { groups: ">", recent: 32, messages_only: true } }]);
	});
});
