/**
 * A connection that reaches a host's socket between its bind and the
 * moment the host has made it private. On 16 December a room's gate
 * failed early-attach at its first asking: a window that attached while
 * the next host was starting ended «with an error: Error: read
 * ECONNRESET», where a client retries a socket that is missing or
 * refuses and ends at a reset (socket.test.ts). The listener took the
 * connection and closed it, since it wasn't ready, and the wider that
 * moment is, as on a loaded machine, the likelier a window lands in it.
 * The socket's folder is this user's alone before the bind, so such a
 * connection is this user's, and is answered once the host is ready.
 *
 * The moment is held open here by holding the call that makes the
 * socket private, which nothing else can widen.
 */
import { mkdtemp, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
	controlRequest,
	nothingListens,
} from "../../../host/service/client.ts";
import type { ControlBackend } from "../../../host/service/dispatch.ts";
import type { ControlRequest } from "../../../host/service/protocol.ts";
import { listenControl } from "../../../host/service/server.ts";
import { quietFor } from "../../support/until.ts";

// The call that makes a socket private, told when it is asked and held
// until a case lets it go, or failed where a case says so.
const making = vi.hoisted(() => ({
	asked: (): void => undefined,
	held: Promise.resolve(),
	fails: false,
}));
vi.mock("node:fs/promises", async (original) => {
	const fs = await original<typeof import("node:fs/promises")>();
	return {
		...fs,
		chmod: async (...args: Parameters<typeof fs.chmod>) => {
			making.asked();
			await making.held;
			if (making.fails) throw new Error("the socket can't be made private");
			return fs.chmod(...args);
		},
	};
});

/**
 * How long a host takes to take a connection made to its socket: a
 * local socket's round trip is a few milliseconds, so ten of these is a
 * connection the listener has had in hand.
 */
const TAKEN_MS = 20;

const list: ControlRequest = { v: 1, id: "list", op: "list" };
const KEY = "work-attended";
const backend: ControlBackend = {
	identity: { key: KEY, owner: { pid: process.pid, startedAt: 1 } },
	execute: async () => [],
};

let dir: string;
let path: string;
let listener: Awaited<ReturnType<typeof listenControl>> | undefined;
beforeEach(async () => {
	// However long a session's temp folder: the host binds its socket, and
	// a client reaches it, by a name that fits a Unix address.
	dir = await mkdtemp(join(tmpdir(), "rt-"));
	path = join(dir, "host.sock");
	making.fails = false;
});
afterEach(async () => {
	await listener?.close();
	listener = undefined;
	await rm(dir, { recursive: true, force: true });
});

/**
 * A listener bound to its socket and held before making it private,
 * with a request made to it then, which it has had time to take.
 */
async function askedWhileBinding() {
	let letGo = (): void => undefined;
	making.held = new Promise<void>((go) => {
		letGo = go;
	});
	const bound = new Promise<void>((asked) => {
		making.asked = asked;
	});
	const listening = listenControl({ path, backend, report: vi.fn() });
	// A listener that failed to bind says why, rather than the case
	// waiting on a call it never makes.
	await Promise.race([bound, listening]);
	const asking = controlRequest(path, list).then(
		(reply) => reply,
		(error: unknown) => `ended with ${String(error)}`,
	);
	// Nothing outside the listener says it took a connection, so it is
	// given the time one takes.
	await quietFor(TAKEN_MS, 10);
	return { listening, asking, letGo };
}

describe("a connection made while a host binds its socket", () => {
	it("is answered once the socket is private, not ended", async () => {
		const { listening, asking, letGo } = await askedWhileBinding();
		letGo();
		listener = await listening;
		expect(await asking).toMatchObject({ ok: true });
	});

	it("is ended where the socket can't be made private, and the host doesn't listen", async () => {
		const { listening, asking, letGo } = await askedWhileBinding();
		making.fails = true;
		letGo();
		await expect(listening).rejects.toThrow("can't be made private");
		expect(await asking).toMatch(/^ended with /);
		// Nothing listens, as the client itself reads a failure: a listener
		// left open that only answered nothing would end a request otherwise.
		await expect(
			controlRequest(path, list),
			"a request made after it gave up",
		).rejects.toSatisfy(nothingListens);
	});
});
