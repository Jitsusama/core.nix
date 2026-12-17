/**
 * A host's tenders: what each is told as its conversation ends or
 * becomes another, and what the host does once a tender's connection
 * closes, on the roster alone and through a real socket.
 */
import { mkdtemp, rm } from "node:fs/promises";
import { createConnection, type Socket } from "node:net";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { ControlBackend } from "../../../host/service/dispatch.ts";
import type { HostRoster } from "../../../host/service/roster.ts";
import { listenControl } from "../../../host/service/server.ts";
import {
	NOT_HELD_CODE,
	TENDED_NOW,
	type TendLine,
	tenders,
} from "../../../host/service/tended.ts";
import type { RosterEntry } from "../../../lib/core/session/roster.ts";
import { socketName } from "../../../lib/internal/socket-name.ts";

const a = "a0000000-0000-4000-8000-000000000001";
const b = "b0000000-0000-4000-8000-000000000002";

function entry(sessionId: string): RosterEntry {
	return {
		sessionId,
		file: `/logs/${sessionId}.jsonl`,
		cwd: "/w",
		attended: false,
		since: "2026-12-16T00:00:00.000Z",
	};
}

/** A roster kept in memory, holding `held` at first. */
function rosterOf(...held: string[]): HostRoster {
	let entries = held.map(entry);
	return {
		key: "work-background",
		entries: () => entries,
		async hold(one) {
			entries = [...entries, one];
		},
		async replace(previousId, one) {
			entries = entries.map((kept) =>
				kept.sessionId === previousId ? one : kept,
			);
		},
		async drop(sessionId) {
			entries = entries.filter((kept) => kept.sessionId !== sessionId);
		},
		async close() {},
	};
}

/** A tender's connection that keeps what it is told. */
function connection() {
	const told: TendLine[] = [];
	let ended = false;
	return {
		told,
		ended: () => ended,
		send: (line: TendLine) => {
			told.push(line);
		},
		end: () => {
			ended = true;
		},
	};
}

let stopping: boolean;
let closed: string[];
let journal: string[];
/** The conversations that left for plain pi, as a move's note says. */
let moved: Map<string, { sessionFile: string; cwd: string }>;
function kept(...held: string[]) {
	const tended = tenders({
		leftForPlain: (sessionId) => moved.get(sessionId),
		close: async (sessionId) => {
			closed.push(sessionId);
		},
		stopping: () => stopping,
		report: (error) => {
			throw error;
		},
		say: (line) => journal.push(line),
	});
	return { tended, roster: tended.over(rosterOf(...held)) };
}
beforeEach(() => {
	stopping = false;
	closed = [];
	journal = [];
	moved = new Map();
});

describe("a host's tenders", () => {
	it("refuses to tend a conversation the host doesn't hold", () => {
		const { tended } = kept(a);

		expect(() => tended.bridge.tend(b, connection())).toThrow(
			"isn't held by this host",
		);
	});

	it("tells the tender its conversation ended, and ends its connection", async () => {
		const { tended, roster } = kept(a);
		const tender = connection();
		const { result, left } = tended.bridge.tend(a, tender);

		await roster.drop(a);
		left();

		expect(result).toEqual({ sessionId: a });
		expect(tender.told).toEqual([{ type: "ended" }]);
		expect(tender.ended(), "its connection is ended").toBe(true);
		expect(closed, "nothing is left to close").toEqual([]);
	});

	it("tells the tender of a conversation that left for plain pi its log and folder, and ends its connection", async () => {
		const { tended, roster } = kept(a, b);
		const tender = connection();
		const other = connection();
		const tending = tended.bridge.tend(a, tender);
		tended.bridge.tend(b, other);
		moved.set(a, { sessionFile: "/logs/moved.jsonl", cwd: "/moved" });

		await roster.drop(a);
		await roster.drop(b);
		tending.left();

		expect(tender.told).toEqual([
			{ type: "released", file: "/logs/moved.jsonl", cwd: "/moved" },
		]);
		expect(tender.ended(), "its connection is ended").toBe(true);
		expect(other.told, "one that left for nothing only ended").toEqual([
			{ type: "ended" },
		]);
		expect(closed, "nothing is left to close").toEqual([]);
		expect(journal).toContainEqual(
			expect.stringContaining(
				`(${a}): left for plain pi, so its tender is told to become it`,
			),
		);
	});

	it("tells the tender its conversation became another, and tends that one", async () => {
		const { tended, roster } = kept(a);
		const tender = connection();
		const { left } = tended.bridge.tend(a, tender);

		await roster.replace(a, entry(b));
		left();

		expect(tender.told).toEqual([{ type: "became", sessionId: b }]);
		expect(closed, "the one it became is closed once its tender goes").toEqual([
			b,
		]);
	});

	it("closes a conversation whose tender's connection closed while the host runs on", () => {
		const { tended } = kept(a);

		tended.bridge.tend(a, connection()).left();

		expect(closed).toEqual([a]);
		expect(journal, "first that it is tended, then why it is closed").toEqual([
			expect.stringContaining(TENDED_NOW),
			expect.stringContaining("its tender's connection closed"),
		]);
	});

	it("ends nothing for a connection a stopping host closed", () => {
		const { tended } = kept(a);
		const { left } = tended.bridge.tend(a, connection());

		stopping = true;
		left();

		expect(closed).toEqual([]);
	});

	it("takes a later tender in place of the earlier, which ends nothing as it goes", () => {
		const { tended } = kept(a);
		const earlier = connection();
		const first = tended.bridge.tend(a, earlier);
		const later = connection();
		tended.bridge.tend(a, later);

		first.left();

		expect(earlier.told).toEqual([{ type: "replaced" }]);
		expect(earlier.ended(), "the earlier connection is ended").toBe(true);
		expect(later.told).toEqual([]);
		expect(closed).toEqual([]);
	});
});

describe("a tender on the host's socket", () => {
	let dir: string;
	let path: string;
	let listener: Awaited<ReturnType<typeof listenControl>> | undefined;
	let sockets: Socket[];
	const backend: ControlBackend = {
		identity: { key: "work-background", owner: { pid: 1, startedAt: 1 } },
		execute: vi.fn(async () => null),
	};
	beforeEach(async () => {
		dir = await mkdtemp(join(tmpdir(), "td-"));
		path = join(dir, "host.sock");
		sockets = [];
	});
	afterEach(async () => {
		for (const socket of sockets) socket.destroy();
		await listener?.close();
		listener = undefined;
		await rm(dir, { recursive: true, force: true });
	});

	/** Ask to tend `sessionId`, answering each line the host sends, as it comes. */
	function tend(sessionId: string) {
		const socket = createConnection(socketName(path));
		sockets.push(socket);
		const lines: unknown[] = [];
		const waiting: Array<() => void> = [];
		let kept = "";
		socket.setEncoding("utf8");
		socket.on("connect", () =>
			socket.write(
				`${JSON.stringify({ v: 1, id: "t", op: "tend", sessionId })}\n`,
			),
		);
		socket.on("data", (chunk: string) => {
			kept += chunk;
			for (let at = kept.indexOf("\n"); at >= 0; at = kept.indexOf("\n")) {
				lines.push(JSON.parse(kept.slice(0, at)));
				kept = kept.slice(at + 1);
			}
			for (const wake of waiting.splice(0)) wake();
		});
		const closed = new Promise<void>((done) => socket.on("close", done));
		return {
			socket,
			closed,
			async line(at: number): Promise<unknown> {
				while (lines.length <= at)
					await new Promise<void>((wake) => waiting.push(wake));
				return lines[at];
			},
		};
	}

	it("answers a tend, tells its tender the end, and closes what an unplugged tender left", async () => {
		const { tended, roster } = kept(a, b);
		listener = await listenControl({
			path,
			backend,
			tend: tended.bridge,
			report: () => {},
		});
		const first = tend(a);
		const second = tend(b);

		expect(await first.line(0)).toEqual({
			v: 1,
			id: "t",
			ok: true,
			result: { sessionId: a },
		});
		await second.line(0);
		await roster.drop(a);
		expect(await first.line(1)).toEqual({ type: "ended" });
		await first.closed;
		second.socket.destroy();

		await vi.waitFor(() => expect(closed).toEqual([b]));
		expect(
			backend.execute,
			"a tend never reaches the backend",
		).not.toBeCalled();
	});

	it("refuses a tend of what the host doesn't hold, by its code", async () => {
		const { tended } = kept();
		listener = await listenControl({
			path,
			backend,
			tend: tended.bridge,
			report: () => {},
		});

		expect(await tend(a).line(0)).toMatchObject({
			ok: false,
			error: { code: NOT_HELD_CODE },
		});
	});
});
