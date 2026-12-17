/**
 * A session's footer, said over pi's bus by whoever draws it, held in
 * the session's presence for a window that frames the session.
 */

import { mkdirSync } from "node:fs";
import { createServer, type Server, type Socket } from "node:net";
import { dirname, join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import {
	SESSION_FOOTER,
	SESSION_FOOTER_LAID,
} from "../../../lib/internal/session/footer.ts";
import { socketName } from "../../../lib/internal/socket-name.ts";
import { sessionAddress } from "../../../lib/mesh/address.ts";
import { TONE_READ_EVERY_MS } from "../../../lib/mesh/footer-tone.ts";
import { STEP_MS } from "../../../lib/mesh/peer.ts";
import { fixture, ownPresence, session, startSession } from "./support/mesh.ts";

const footer = {
	drawn: true,
	left: [{ text: "~/work", rank: 0 }],
	right: [{ text: "main", rank: 80 }],
};

/** A footer said for `whose` session, as the status line says one. */
const said = (parts: object = footer, whose = session) => ({
	session: whose,
	footer: parts,
});

/** Each footer the mesh said its presence took, in order. */
const laidIn = (emitted: readonly [string, unknown][]) =>
	emitted
		.filter(([channel]) => channel === SESSION_FOOTER_LAID)
		.map(([, laid]) => laid);

describe("a session's footer on the mesh", () => {
	// The status line stands down only on this word, and a footer in
	// the presence is not yet one a window reads: so with no node read
	// to hold it, here none at all, pi goes on drawing its own line.
	it("says nothing on the bus of windows drawing where no node was read to hold it", async () => {
		const { emit, emitted } = await startSession();

		emit(SESSION_FOOTER, said({ ...footer, drawn: false }));
		emit(SESSION_FOOTER, said(footer, "another-session"));
		emit(SESSION_FOOTER, "~/work  main");
		// With no socket a read is answered at once, so one turn of the
		// loop is when a telling made on its answer would show.
		await new Promise((turned) => setImmediate(turned));

		expect(ownPresence()?.footer).toMatchObject({ drawn: false });
		expect(laidIn(emitted)).toEqual([]);
	});

	it("says so for one said before its peer was made, once that peer holds it", async () => {
		const { emitted } = await startSession(
			{},
			{},
			[],
			undefined,
			undefined,
			(early) => early(SESSION_FOOTER, said()),
		);

		expect(laidIn(emitted)).toEqual([{ session, drawn: true }]);
	});

	it("is held in its presence each time it is said", async () => {
		const { emit } = await startSession();
		expect(ownPresence()).not.toHaveProperty("footer");

		emit(SESSION_FOOTER, said());
		const first = ownPresence()?.footer;
		emit(SESSION_FOOTER, said({ ...footer, right: [] }));

		expect(first).toEqual(footer);
		expect(ownPresence()?.footer).toEqual({ ...footer, right: [] });
	});

	it("holds one said before the session's peer was made, as a start says it", async () => {
		await startSession({}, {}, [], undefined, undefined, (early) =>
			early(SESSION_FOOTER, said()),
		);

		expect(ownPresence()?.footer).toEqual(footer);
	});

	// A node built before tones drops a footer for a part's third key,
	// so a tone reaches the presence only once its own node was read to
	// hold one, and here no node answers.
	it("is held without its tones where no node was read to hold them", async () => {
		const { emit } = await startSession();
		const warns = {
			...footer,
			right: [{ text: "182k", rank: 10, tone: "warning" }],
		};

		emit(SESSION_FOOTER, said(warns));

		expect(ownPresence()?.footer).toEqual({
			...footer,
			right: [{ text: "182k", rank: 10 }],
		});
	});

	// The status line's first footer is said as the extension loads,
	// before the session's peer: it takes the same road as any other.
	it("holds one said with tones before its peer was made without them", async () => {
		const warns = {
			...footer,
			right: [{ text: "182k", rank: 10, tone: "warning" }],
		};
		await startSession({}, {}, [], undefined, undefined, (early) =>
			early(SESSION_FOOTER, said(warns)),
		);

		expect(ownPresence()?.footer).toEqual({
			...footer,
			right: [{ text: "182k", rank: 10 }],
		});
	});

	// One process may start the same session again with no shutdown
	// between; the footer is then said through the peer that stands.
	it("is held for a session started again in the same process", async () => {
		const { emit, restart } = await startSession();
		emit(SESSION_FOOTER, said());

		await restart();
		emit(SESSION_FOOTER, said({ ...footer, right: [] }));

		expect(ownPresence()?.footer).toEqual({ ...footer, right: [] });
	});

	// The peer that stood holds words for their time
	// (lib/mesh/presence-pace.ts), and the process lives on in a host.
	it("says nothing more of the peer that stood, once its session started again", async () => {
		const { emit, fire, restart } = await startSession();
		const branch = (text: string) =>
			said({ ...footer, right: [{ text, rank: 80 }] });
		vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout", "Date"] });
		try {
			emit(SESSION_FOOTER, said());
			emit(SESSION_FOOTER, branch("topic"));
			emit(SESSION_FOOTER, branch("trunk"));
			expect(ownPresence()?.footer?.right, "held by the first").toEqual([
				{ text: "topic", rank: 80 },
			]);

			await restart();
			await fire("agent_start");
			vi.advanceTimersByTime(STEP_MS);

			expect(ownPresence()).toMatchObject({ busy: true });
		} finally {
			vi.useRealTimers();
		}
	});

	it("leaves the presence as it was for what is no footer", async () => {
		const { emit } = await startSession();
		emit(SESSION_FOOTER, said());

		emit(SESSION_FOOTER, "~/work  main");
		emit(SESSION_FOOTER, footer);
		emit(SESSION_FOOTER, said({ left: [], right: [] }));

		expect(ownPresence()?.footer).toEqual(footer);
	});

	// A session started again in the same process is another status
	// line saying on the same bus: its parts are not this session's.
	it("takes no footer said for another session, running or before its peer was made", async () => {
		const another = said(
			{ ...footer, left: [{ text: "~/other", rank: 0 }] },
			"x",
		);
		const { emit } = await startSession(
			{},
			{},
			[],
			undefined,
			undefined,
			(early) => early(SESSION_FOOTER, another),
		);
		const atStart = ownPresence();
		emit(SESSION_FOOTER, said());
		emit(SESSION_FOOTER, another);

		expect(atStart).not.toHaveProperty("footer");
		expect(ownPresence()?.footer).toEqual(footer);
	});

	// The status line says a footer once and not again while it stands,
	// so one lost at the start would be missing until a field moved.
	it("holds its own said before its peer was made, whoever else's was said after it", async () => {
		const another = said(
			{ ...footer, left: [{ text: "~/other", rank: 0 }] },
			"x",
		);
		await startSession({}, {}, [], undefined, undefined, (early) => {
			early(SESSION_FOOTER, said());
			early(SESSION_FOOTER, another);
		});

		expect(ownPresence()?.footer).toEqual(footer);
	});
});

describe("a session's tones, tried at its own node", () => {
	let servers: Server[] = [];
	let clients: Socket[] = [];
	afterEach(async () => {
		// A session on a worker machine keeps a connection to its door
		// open, and a server closes only once each one has ended.
		for (const client of clients) client.destroy();
		clients = [];
		await Promise.all(
			servers.map((server) => new Promise((done) => server.close(done))),
		);
		servers = [];
	});

	const warns = {
		...footer,
		right: [{ text: "182k", rank: 10, tone: "warning" }],
	};
	const plain = { ...footer, right: [{ text: "182k", rank: 10 }] };

	/**
	 * A node that holds this session's cell with the footer its presence
	 * says, as a node hears a presence; one built before tones holds no
	 * footer where a part says one. It says which keys it was asked for
	 * and how many toned footers it met. With a `door` it serves only
	 * the socket a worker machine names for its sessions, and no node's
	 * socket is in the runtime folder; a door that is `refusing` turns
	 * away each that opens with it and hangs up, as a worker's does one
	 * it may not read for, and says how many it turned away.
	 */
	async function node(takesTones: boolean, door?: "door" | "refusing") {
		const runtime = join(fixture.root, door ? "no-node" : "run");
		const socket = door
			? join(fixture.root, "door", "work-worker.sock")
			: join(runtime, "mycelium", "work.sock");
		mkdirSync(dirname(socket), { recursive: true });
		const met = {
			keys: [] as string[][],
			toned: 0,
			refused: 0,
			server: undefined as Server | undefined,
		};
		const server = createServer((client) => {
			clients.push(client);
			client.setEncoding("utf8");
			client.on("error", () => client.destroy());
			client.on("data", (lines: string) => {
				for (const line of lines.split("\n").filter((one) => one !== "")) {
					const ask = JSON.parse(line);
					if (door === "refusing") {
						met.refused += 1;
						const error = { code: "refused", message: "no hold reads here" };
						client.end(`${JSON.stringify({ id: ask.id, error })}\n`);
						return;
					}
					if (ask.ask === "hello") {
						client.write(`${JSON.stringify({ id: ask.id, version: 1 })}\n`);
						continue;
					}
					if (ask.ask !== "get") {
						// The session asks its node more than this; none of it is held here.
						client.write(
							`${JSON.stringify({ id: ask.id, error: { code: "unknown-kind" } })}\n`,
						);
						continue;
					}
					met.keys.push(ask.keys);
					const said = ownPresence()?.footer;
					const toned =
						said !== undefined &&
						[...said.left, ...said.right].some((part) => "tone" in part);
					if (toned) met.toned += 1;
					// As a real node answers: the cell says whose it is, and a
					// key the node doesn't hold is left out.
					const cell = {
						key: `cell:${sessionAddress(session)}`,
						kind: "cell",
						id: session,
						...(said && (takesTones || !toned) ? { footer: said } : {}),
					};
					const records = ask.keys.includes(cell.key) ? [cell] : [];
					client.write(`${JSON.stringify({ id: ask.id, records })}\n`);
				}
			});
		});
		servers.push(server);
		met.server = server;
		await new Promise<void>((listening) =>
			server.listen(socketName(socket), listening),
		);
		const env = {
			MYCELIUM_REALM: "work",
			XDG_RUNTIME_DIR: runtime,
			...(door ? { MYCELIUM_WORKER_SOCKET: socket } : {}),
		};
		return { env, met };
	}

	/** Lets reads that were due by now be made: two of a try's paces. */
	const twoReadsOn = () =>
		// any time: a read is due half a second after the last, so two of
		// those is when one more would show.
		new Promise((done) => setTimeout(done, 2 * TONE_READ_EVERY_MS));

	it("are said once its node is read to hold them, asked by each of its addresses", async () => {
		const { env, met } = await node(true);
		const { emit } = await startSession(env);

		emit(SESSION_FOOTER, said(warns));
		expect(ownPresence()?.footer, "plain until a try has passed").toEqual(
			plain,
		);

		// A footer offered during the try is held until its verdict, so
		// one said at once shows the try passed.
		const next = { ...warns, left: [] };
		await vi.waitFor(
			() => {
				expect(met.toned, "the try reached the node").toBeGreaterThan(0);
				emit(SESSION_FOOTER, said(next));
				expect(ownPresence()?.footer).toEqual(next);
			},
			{ timeout: 5_000 },
		);
		expect(met.keys[0]).toEqual(
			expect.arrayContaining([
				...(ownPresence()?.addresses ?? []).map((one) => `cell:${one}`),
				`cell:${sessionAddress(session)}`,
			]),
		);
	});

	// A session on a worker machine can't open its node's own socket:
	// the node serves it a door, named in its environment, and with
	// nothing read there it would draw its own line for good and never
	// say a tone.
	it("are tried, and its windows said to draw, at the door a worker machine names", async () => {
		const { env, met } = await node(true, "door");
		const { emit, emitted } = await startSession(env);

		emit(SESSION_FOOTER, said({ ...warns, drawn: false }));

		await vi.waitFor(
			() => {
				expect(met.toned, "the try reached the door").toBeGreaterThan(0);
				expect(ownPresence()?.footer).toEqual({ ...warns, drawn: false });
				expect(laidIn(emitted).at(-1)).toEqual({ session, drawn: false });
			},
			// under the test's own five seconds, so what is missing is said
			{ timeout: 4_000 },
		);
	});

	// A door reads only for a hold its node keeps, and never for a
	// strict one: a read it turns away shows no footer held, so no
	// window is said to draw and no tone is tried.
	it("has pi draw, with no tone, where the door refuses its read", async () => {
		const { env, met } = await node(true, "refusing");
		const { emit, emitted } = await startSession(env);

		emit(SESSION_FOOTER, said({ ...warns, drawn: false }));
		await vi.waitFor(() => expect(met.refused).toBeGreaterThan(0), {
			// under the test's own five seconds, so what is missing is said
			timeout: 3_000,
		});
		await twoReadsOn();

		expect(ownPresence()?.footer).toEqual({ ...plain, drawn: false });
		expect(laidIn(emitted)).toEqual([]);
	});

	// Only the look on the clock sees a node go and another come: the
	// status line says a footer once while it stands.
	it("has its windows said to draw once its node is read to hold that footer, and anew at a look once another node is", async () => {
		const first = await node(true);
		const { emit, emitted } = await startSession(
			first.env,
			{},
			[],
			undefined,
			undefined,
			undefined,
			100,
		);

		emit(SESSION_FOOTER, said({ ...footer, drawn: false }));
		await vi.waitFor(
			() => expect(laidIn(emitted)).toEqual([{ session, drawn: false }]),
			{ timeout: 5_000 },
		);
		await new Promise((closed) => first.met.server?.close(closed));
		await node(true);

		await vi.waitFor(
			() =>
				expect(laidIn(emitted)).toEqual([
					{ session, drawn: false },
					{ session, drawn: true },
					{ session, drawn: false },
				]),
			{ timeout: 5_000 },
		);
	});

	// A node built before tones drops the footer a try says, so no
	// window has a line to draw until the try is over.
	it("has pi draw through a try of its tones, and its windows once the try is over", async () => {
		const { env, met } = await node(false);
		const { emit, emitted } = await startSession(env);

		emit(SESSION_FOOTER, said({ ...warns, drawn: false }));

		await vi.waitFor(
			() => {
				expect(met.toned, "the try reached the node").toBeGreaterThan(0);
				expect(laidIn(emitted)).toContainEqual({ session, drawn: true });
				expect(laidIn(emitted).at(-1)).toEqual({ session, drawn: false });
			},
			{ timeout: 5_000 },
		);
	});

	it("are tried once and taken back at a node that drops a footer for them", async () => {
		const { env, met } = await node(false);
		const { emit } = await startSession(env);

		emit(SESSION_FOOTER, said(warns));
		await vi.waitFor(
			() => {
				expect(met.toned, "the try reached the node").toBeGreaterThan(0);
				expect(ownPresence()?.footer).toEqual(plain);
			},
			{ timeout: 5_000 },
		);
		const asked = met.keys.length;
		emit(SESSION_FOOTER, said({ ...warns, left: [] }));
		await twoReadsOn();

		expect(ownPresence()?.footer).toEqual({ ...plain, left: [] });
		expect(met.keys, "a failed try reads no more").toHaveLength(asked);
	});

	// The status line says a footer once while it stands, so a session
	// whose try passed says no more of it: only its look on the clock
	// sees that another node took the socket.
	it("are taken back at its next look once another node stands at the socket", async () => {
		const first = await node(true);
		const { emit } = await startSession(
			first.env,
			{},
			[],
			undefined,
			undefined,
			undefined,
			100,
		);
		emit(SESSION_FOOTER, said(warns));
		await vi.waitFor(
			() => {
				expect(first.met.toned, "the try reached the node").toBeGreaterThan(0);
				emit(SESSION_FOOTER, said(warns));
				expect(ownPresence()?.footer).toEqual(warns);
			},
			{ timeout: 5_000 },
		);

		await new Promise((closed) => first.met.server?.close(closed));
		await node(false);

		await vi.waitFor(() => expect(ownPresence()?.footer).toEqual(plain), {
			timeout: 5_000,
		});
	});

	it("are read no more once the session is shut down in the middle of a try", async () => {
		const { env, met } = await node(true);
		const { emit, fire } = await startSession(env);
		emit(SESSION_FOOTER, said(warns));
		await vi.waitFor(() => expect(met.keys.length).toBeGreaterThan(0), {
			timeout: 5_000,
		});

		await fire("session_shutdown");
		const asked = met.keys.length;
		await twoReadsOn();

		expect(met.keys, "a stopped try reads no more").toHaveLength(asked);
	});
});
