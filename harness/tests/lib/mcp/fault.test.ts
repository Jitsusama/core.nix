import * as net from "node:net";
import { describe, expect, it } from "vitest";
import {
	type ConnectionFault,
	codeOf,
	connectionFaultOf,
	faultWords,
} from "../../../lib/mcp/fault.ts";

/** An error carrying a code, its message free text that names another fault. */
function coded(code: string, more: Record<string, unknown> = {}): Error {
	return Object.assign(new Error("ECONNRESET, or so this text says"), {
		code,
		...more,
	});
}

/** A failure as node's fetch throws one: a TypeError with the reason as its cause. */
function fetchFailed(cause: unknown): TypeError {
	return new TypeError("fetch failed", { cause });
}

/** What a fetch of `url` threw. */
async function thrownBy(url: string): Promise<unknown> {
	return await fetch(url, { method: "POST", body: "{}" }).then(
		() => undefined,
		(error: unknown) => error,
	);
}

/** A local server listening on a port of its own, and its address. */
async function listening(server: net.Server): Promise<string> {
	await new Promise<void>((resolve) => server.listen(0, "127.0.0.1", resolve));
	const address = server.address();
	if (address === null || typeof address === "string")
		throw new Error("the server has no port");
	return `http://127.0.0.1:${address.port}/`;
}

describe("connectionFaultOf", () => {
	it("reads a connection that timed out opening as never sent", () => {
		expect(
			connectionFaultOf(fetchFailed(coded("UND_ERR_CONNECT_TIMEOUT"))),
		).toEqual({
			kind: "timed-out-opening",
			code: "UND_ERR_CONNECT_TIMEOUT",
			sent: "never",
		});
	});

	it.each([
		["ECONNREFUSED", "refused"],
		["ENOTFOUND", "unresolved"],
		["EAI_AGAIN", "unresolved"],
	])("reads %s as %s and never sent", (code, kind) => {
		expect(connectionFaultOf(fetchFailed(coded(code)))).toEqual({
			kind,
			code,
			sent: "never",
		});
	});

	it.each([
		["ETIMEDOUT", "timed-out-opening"],
		["ENETUNREACH", "unreachable"],
		["EHOSTUNREACH", "unreachable"],
	])(
		"reads %s as never sent only where the connect itself failed",
		(code, kind) => {
			expect(
				connectionFaultOf(fetchFailed(coded(code, { syscall: "connect" }))),
			).toEqual({ kind, code, sent: "never" });
			// The same code from a read is an open connection lost, which
			// may have carried the call.
			expect(
				connectionFaultOf(fetchFailed(coded(code, { syscall: "read" }))),
			).toEqual({ kind: "cut", code, sent: "maybe" });
			expect(connectionFaultOf(fetchFailed(coded(code)))).toEqual({
				kind: "cut",
				code,
				sent: "maybe",
			});
		},
	);

	it("reads every address tried and refused as never sent", () => {
		const both = Object.assign(
			new AggregateError(
				[
					coded("ECONNREFUSED", { syscall: "connect" }),
					coded("ECONNREFUSED", { syscall: "connect" }),
				],
				"every address refused",
			),
			{ code: "ECONNREFUSED" },
		);
		expect(connectionFaultOf(fetchFailed(both))).toEqual({
			kind: "refused",
			code: "ECONNREFUSED",
			sent: "never",
		});
	});

	it("reads every address tried and timed out as never sent", () => {
		const both = Object.assign(
			new AggregateError(
				[
					coded("ETIMEDOUT", { syscall: "connect" }),
					coded("ENETUNREACH", { syscall: "connect" }),
				],
				"every address failed",
			),
			{ code: "ETIMEDOUT" },
		);
		expect(connectionFaultOf(fetchFailed(both))).toEqual({
			kind: "timed-out-opening",
			code: "ETIMEDOUT",
			sent: "never",
		});
	});

	it.each(["ECONNRESET", "EPIPE", "UND_ERR_SOCKET"])(
		"reads %s as a connection cut, which may have been sent",
		(code) => {
			expect(
				connectionFaultOf(fetchFailed(coded(code, { syscall: "connect" }))),
			).toEqual({ kind: "cut", code, sent: "maybe" });
		},
	);

	it("finds the code two causes down", () => {
		const deep = new Error("request failed", {
			cause: fetchFailed(coded("ECONNREFUSED")),
		});
		expect(connectionFaultOf(deep)?.kind).toBe("refused");
	});

	it("reads no fault from free text that names one", () => {
		expect(
			connectionFaultOf(new TypeError("fetch failed: ECONNREFUSED")),
		).toBeUndefined();
		expect(
			connectionFaultOf(fetchFailed(new Error("connect ETIMEDOUT"))),
		).toBeUndefined();
	});

	it("reads no fault from a server's answer or a code it doesn't know", () => {
		expect(
			connectionFaultOf({ code: 503, message: "unavailable" }),
		).toBeUndefined();
		expect(
			connectionFaultOf({ code: -32001, message: "timed out" }),
		).toBeUndefined();
		expect(
			connectionFaultOf(fetchFailed(coded("CERT_HAS_EXPIRED"))),
		).toBeUndefined();
		expect(connectionFaultOf(undefined)).toBeUndefined();
		expect(connectionFaultOf("ECONNREFUSED")).toBeUndefined();
	});

	// A code is whatever text a failure carries. Looked up in a plain
	// object, these find the object's own members and read as a known code.
	it.each(["constructor", "__proto__", "toString", "hasOwnProperty"])(
		"reads no fault from a code spelt %s",
		(code) => {
			expect(
				connectionFaultOf(fetchFailed(coded(code, { syscall: "connect" }))),
			).toBeUndefined();
		},
	);

	it("stops at a failure that is its own cause", () => {
		const looped: { cause?: unknown } = new Error("round");
		looped.cause = looped;
		expect(connectionFaultOf(looped)).toBeUndefined();
	});

	// The two below hold the table to what this runtime's own fetch throws,
	// so a runtime that words a failure otherwise fails here and not in a
	// session.
	it("reads a real refused connection as never sent", async () => {
		const server = net.createServer();
		const url = await listening(server);
		await new Promise((resolve) => server.close(resolve));
		expect(connectionFaultOf(await thrownBy(url))).toEqual({
			kind: "refused",
			code: "ECONNREFUSED",
			sent: "never",
		});
	});

	it("reads a real connection hung up on after the call as cut", async () => {
		const server = net.createServer((socket) => {
			socket.once("data", () => socket.destroy());
		});
		const url = await listening(server);
		try {
			const fault = connectionFaultOf(await thrownBy(url));
			expect(fault).toMatchObject({ kind: "cut", sent: "maybe" });
		} finally {
			server.close();
		}
	});
});

describe("codeOf", () => {
	it("says the first code a failure's causes carry, in text", () => {
		expect(codeOf(fetchFailed(coded("CERT_HAS_EXPIRED")))).toBe(
			"CERT_HAS_EXPIRED",
		);
	});

	it("says none for a number or no code", () => {
		expect(codeOf({ code: 401, message: "unauthorized" })).toBeUndefined();
		expect(codeOf(new Error("plain"))).toBeUndefined();
	});
});

describe("faultWords", () => {
	const opening: ConnectionFault = {
		kind: "timed-out-opening",
		code: "UND_ERR_CONNECT_TIMEOUT",
		sent: "never",
	};
	const cut: ConnectionFault = {
		kind: "cut",
		code: "ECONNRESET",
		sent: "maybe",
	};

	it("says the machine, the cause and that nothing was run", () => {
		expect(faultWords({ tool: "notes_read", fault: opening, asked: 4 })).toBe(
			"This machine could not reach notes_read's server: the connection timed out before it opened (UND_ERR_CONNECT_TIMEOUT), each of the 4 times it was asked. The call never left this machine, so nothing was run. Ask it again; where it still fails this way, tell the person, since the machine's network is not a session's to mend.",
		);
	});

	it.each([
		["refused", "ECONNREFUSED", "the connection was refused"],
		["unresolved", "ENOTFOUND", "the server's name did not resolve"],
		["unreachable", "ENETUNREACH", "no route led to the server's address"],
	] as const)("says a connection %s in its own words", (kind, code, words) => {
		expect(
			faultWords({
				tool: "notes_read",
				fault: { kind, code, sent: "never" },
				asked: 4,
			}),
		).toContain(`notes_read's server: ${words} (${code}), each of the 4 times`);
	});

	it("says a read cut each time is safe to ask again", () => {
		expect(
			faultWords({ tool: "notes_read", fault: cut, asked: 4, onlyReads: true }),
		).toBe(
			"This machine lost its connection to notes_read's server: it was cut before an answer came (ECONNRESET), each of the 4 times it was asked. notes_read only reads, so asking again repeats nothing. Ask it again; where it still fails this way, tell the person, since the machine's network is not a session's to mend.",
		);
	});

	it("says a write that may have been sent was asked once", () => {
		expect(faultWords({ tool: "notes_post", fault: cut, asked: 1 })).toBe(
			"This machine lost its connection to notes_post's server: it was cut before an answer came (ECONNRESET). The call may have reached the server first and notes_post may write, so it was not asked again. Find out whether it ran before asking it again.",
		);
	});

	it("says no count of a write cut on a later ask", () => {
		const words = faultWords({ tool: "notes_post", fault: cut, asked: 2 });
		expect(words).not.toContain("times it was asked");
		expect(words).toContain("(ECONNRESET). The call may have reached");
	});

	it("names no count for a call asked once", () => {
		expect(
			faultWords({ tool: "notes_read", fault: opening, asked: 1 }),
		).toContain("(UND_ERR_CONNECT_TIMEOUT). The call never left");
	});
});
