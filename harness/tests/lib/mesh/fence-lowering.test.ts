/**
 * A node asked to lower the fence it kept for a session, and its answer
 * read: lowered, refused in its own words, an ask it doesn't know, or
 * nothing asked at all.
 */

import { mkdtempSync, rmSync } from "node:fs";
import { createServer, type Server } from "node:net";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { socketName } from "../../../lib/internal/socket-name.ts";
import {
	loweringFrom,
	lowerFenceAt,
	WHY_MOST_BYTES,
} from "../../../lib/mesh/fence-lowering.ts";

const SESSION = "019a0000-0000-7000-8000-000000000002";

let root: string;
const servers: Server[] = [];

beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "lowering-"));
});
afterEach(async () => {
	for (const server of servers.splice(0)) {
		await new Promise((closed) => server.close(closed));
	}
	rmSync(root, { recursive: true, force: true });
});

/** A node at a socket that answers each ask with `answer`, keeping it. */
async function serving(answer: (ask: unknown) => string | undefined) {
	const socket = join(root, "work.sock");
	const asked: unknown[] = [];
	const server = createServer((client) => {
		client.setEncoding("utf8");
		client.on("data", (line: string) => {
			const ask: unknown = JSON.parse(line.trim());
			asked.push(ask);
			const said = answer(ask);
			if (said !== undefined) client.write(`${said}\n`);
		});
	});
	servers.push(server);
	await new Promise<void>((listening) =>
		server.listen(socketName(socket), listening),
	);
	return { socket, asked };
}

const lowered = (said: object) =>
	JSON.stringify({ Ok: { FenceLowered: { session: SESSION, ...said } } });

describe("a node's answer to an ask to lower a session's fence", () => {
	it("reads a lowering with what the node kept of it, as the node wrote it", () => {
		const read = loweringFrom(
			lowered({
				lowered: {
					was: "fence",
					at: "2026-12-18T09:00:00Z",
					by: "session",
					asker: "TERN02",
					asking_session: "019a0000-0000-7000-8000-000000000009",
					why: "it drives the desktop",
				},
			}),
		);

		expect(read, "the lowering and every field of it").toEqual({
			kind: "lowered",
			lowered: {
				was: "fence",
				at: "2026-12-18T09:00:00Z",
				by: "session",
				asker: "TERN02",
				asking_session: "019a0000-0000-7000-8000-000000000009",
				why: "it drives the desktop",
			},
		});
	});

	it("reads an Ok that lowered nothing as go on, with no lowering to tell", () => {
		expect(
			loweringFrom(lowered({})),
			"a session the node kept no fence for",
		).toEqual({ kind: "lowered" });
		expect(
			loweringFrom(JSON.stringify({ Ok: "Done" })),
			"any Ok means go on, whatever it holds",
		).toEqual({ kind: "lowered" });
	});

	it("hands a refusal on in the node's own words", () => {
		const words = `kestrel lowers no fence of ${SESSION}: its hypha's needs ask for that fence; take it off the hypha's needs, then begin a new session`;

		expect(
			loweringFrom(JSON.stringify({ Err: words })),
			"word for word",
		).toEqual({ kind: "refused", refusal: words });
	});

	it("takes no escape sequence a refusal carries as its words", () => {
		const read = loweringFrom(
			JSON.stringify({ Err: "kestrel lowers no fence\u001b[2J of it" }),
		);

		expect(read, "the sequence is dropped, the words kept").toEqual({
			kind: "refused",
			refusal: "kestrel lowers no fence of it",
		});
	});

	it("tells a node too old to know the ask from one that refused it", () => {
		const read = loweringFrom(
			JSON.stringify({
				Err: "not a request: unknown variant `LowerFence`, expected one of `Sessions`, `Start`",
			}),
		);

		expect(read, "no refusal of this session's lowering").toEqual({
			kind: "unknown",
		});
	});

	it("says what it can't read rather than taking it for a yes or a no", () => {
		const read = loweringFrom("mycelium: not json");

		expect(read.kind, "neither lowered nor refused").toBe("unasked");
		expect(read.kind === "unasked" && read.why, "quoted as it shows").toBe(
			"the node answered what this harness can't read: mycelium: not json",
		);
	});

	it("keeps of a lowering only fields that are words or numbers, a line each", () => {
		const read = loweringFrom(
			lowered({
				lowered: {
					was: "fence",
					at: 1_797_584_400,
					why: "two\nlines",
					odd: { nested: true },
				},
			}),
		);

		expect(read, "the nested field is left out, the break folded").toEqual({
			kind: "lowered",
			lowered: { was: "fence", at: 1_797_584_400, why: "two lines" },
		});
	});
});

describe("asking a node to lower a session's fence", () => {
	it("asks at its socket with the session and the why, and reads the answer", async () => {
		const { socket, asked } = await serving(() =>
			lowered({ lowered: { was: "fence", why: "it drives the desktop" } }),
		);

		const read = await lowerFenceAt(socket, SESSION, "it drives the desktop");

		expect(asked, "one ask, in the node's shape").toEqual([
			{ LowerFence: { session: SESSION, why: "it drives the desktop" } },
		]);
		expect(read.kind, "the node's answer is read").toBe("lowered");
	});

	it("sends a why as one line of at most the bytes a node takes", async () => {
		const { socket, asked } = await serving(() => lowered({}));
		const long = `it drives\nthe desktop ${"é".repeat(WHY_MOST_BYTES)}`;

		await lowerFenceAt(socket, SESSION, long);

		const [ask] = asked as { LowerFence: { why: string } }[];
		const why = ask?.LowerFence.why ?? "";
		expect(why, "the break is folded to a space").toMatch(
			/^it drives the desktop é+$/,
		);
		expect(
			Buffer.byteLength(why),
			"it is cut at a whole character within the node's bound",
		).toBeLessThanOrEqual(WHY_MOST_BYTES);
		expect(
			Buffer.byteLength(why),
			"and no shorter than the bound allows",
		).toBeGreaterThan(WHY_MOST_BYTES - 2);
	});

	it("asks nothing for an id no node takes, and says so", async () => {
		const { socket, asked } = await serving(() => lowered({}));

		const read = await lowerFenceAt(socket, "../etc/passwd", "a why");

		expect(asked, "the node was never asked").toEqual([]);
		expect(read.kind, "nothing was asked").toBe("unasked");
	});

	it("says no node answered where none serves the socket", async () => {
		const read = await lowerFenceAt(join(root, "none.sock"), SESSION, "a why");

		expect(read, "nothing asked, and why").toEqual({
			kind: "unasked",
			why: `no mycelium node answered at ${join(root, "none.sock")}`,
		});
	});

	it("says no realm is named where there is no socket to ask at", async () => {
		const read = await lowerFenceAt(undefined, SESSION, "a why");

		expect(read, "nothing asked, and why").toEqual({
			kind: "unasked",
			why: "no mycelium realm is named here, so there is no node to ask",
		});
	});

	it("says a node that took the ask and answered nothing may still lower it", async () => {
		const { socket } = await serving(() => undefined);

		const read = await lowerFenceAt(socket, SESSION, "a why", 50);

		expect(read.kind, "nothing is known of it").toBe("unasked");
		expect(
			read.kind === "unasked" && read.why,
			"it says the lowering may still be made",
		).toContain("answered nothing within");
	});
});
