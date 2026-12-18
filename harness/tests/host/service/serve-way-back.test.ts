/**
 * A serving host's way back: what it says it holds before a restart,
 * what its stop then tells each window, and the steps that stop says in
 * the journal. A stop no restart asked for says none of it.
 */
import { randomUUID } from "node:crypto";
import { mkdtemp, rm, writeFile } from "node:fs/promises";
import { createConnection } from "node:net";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { SessionHost } from "../../../host/engine/index.ts";
import type { ConversationEngine } from "../../../host/service/backend.ts";
import { controlRequest } from "../../../host/service/client.ts";
import { parseOpenResult } from "../../../host/service/protocol.ts";
import { serveHost } from "../../../host/service/serve.ts";
import { socketName } from "../../../lib/internal/socket-name.ts";
import { sessionAddress } from "../../../lib/mesh/address.ts";

// The net is process-wide, so the worker running these tests keeps its own.
vi.mock("../../../lib/internal/reload/stale-rejections.ts", () => ({
	spareStaleRejections: vi.fn(),
}));

let dir: string;
let run: string;
let said: string[];
// Every host a case served, stopped after it, so a failed case leaves none.
let hosts: Awaited<ReturnType<typeof serveHost>>[];
beforeEach(async () => {
	dir = await mkdtemp(join(tmpdir(), "h2-back-"));
	run = await mkdtemp(join(tmpdir(), "rt-"));
	said = [];
	hosts = [];
});
afterEach(async () => {
	for (const host of hosts) await host.stop().catch(() => undefined);
	await rm(dir, { recursive: true, force: true });
	await rm(run, { recursive: true, force: true });
});

function places() {
	return {
		realm: "work",
		kind: "attended" as const,
		runtimeDir: run,
		rosterDir: join(dir, "rosters"),
		registryDir: join(dir, "hosts"),
		rejectionLog: join(dir, "stale-rejections.jsonl"),
		report: vi.fn(),
		say: (line: string) => {
			said.push(line);
		},
	};
}

/**
 * A fake engine over the real SessionHost, whose conversations each keep
 * a session file on disk unless `unwritten`, and which fails to resume
 * each in `refused`.
 */
function engine(
	host: SessionHost,
	options: { unwritten?: boolean; refused?: ReadonlySet<string> } = {},
): ConversationEngine {
	const register = (c: { sessionId: string; file: string; cwd: string }) =>
		host.register({
			id: c.sessionId,
			file: c.file,
			cwd: c.cwd,
			env: {},
			close: () => {},
		});
	return {
		prepare: async (request) => {
			const file = join(dir, `${randomUUID()}.jsonl`);
			if (!options.unwritten) await writeFile(file, "");
			return {
				sessionId: randomUUID(),
				file,
				cwd: request.op === "open" ? request.cwd : dir,
			};
		},
		start: async (prepared) => register(prepared),
		discard: async () => {},
		resume: async (entry) => {
			if (options.refused?.has(entry.sessionId))
				throw new Error("pi would not open it");
			register(entry);
		},
		abort: async () => {},
		backgroundOf: () => 0,
	};
}

/** Serve a host over `fake`, with a window's attach answered when `viewed`. */
async function serve(
	fake: (host: SessionHost) => ConversationEngine = (h) => engine(h),
	viewed = true,
) {
	const served = await serveHost({
		...places(),
		engine: async (h) => fake(h),
		...(viewed
			? {
					viewer: () => ({
						attach: () => ({ input() {}, resize() {}, detach() {} }),
					}),
				}
			: {}),
	});
	hosts.push(served);
	return served;
}

/** Open a conversation in the host at `path`, answering its id. */
async function opened(path: string): Promise<string> {
	const reply = await controlRequest(path, {
		v: 1,
		id: randomUUID(),
		op: "open",
		cwd: "/work",
		attended: true,
	});
	if (!reply.ok) throw new Error(reply.error.message);
	return parseOpenResult(reply.result).sessionId;
}

/** Attach a window to `sessionId`, keeping the frames it hears past its attach's answer. */
async function attached(path: string, sessionId: string) {
	const socket = createConnection(socketName(path));
	let heard = "";
	const answered = new Promise<void>((resolve) =>
		socket.on("data", (chunk) => {
			heard += String(chunk);
			if (heard.includes('"id":"view"')) resolve();
		}),
	);
	const closed = new Promise<void>((resolve) => socket.on("close", resolve));
	socket.write(
		`${JSON.stringify({ v: 1, id: "view", op: "attach", sessionId, rows: 20, columns: 80 })}\n`,
	);
	await answered;
	return {
		closed,
		frames: () =>
			heard
				.split("\n")
				.filter(Boolean)
				.map((line) => JSON.parse(line))
				.filter((frame) => frame.id === undefined),
	};
}

describe("a serving host's way back", () => {
	it("says what it holds before a restart, tells each window as it stops, and says each step of the stop", async () => {
		const served = await serve();
		const sessionId = await opened(served.path);
		const window = await attached(served.path, sessionId);
		const roster = join(dir, "rosters", "work-attended.json");

		served.restartComing(true);
		const journal = served.wayBack?.() ?? [];
		expect(journal[0]).toContain(
			`It holds 1 conversation, 1 idle, and each can come back: it is parked as the host stops and taken up again as the next host starts, from its hold in "${roster}"`,
		);
		said.length = 0;
		await served.stop();
		await window.closed;

		expect(window.frames().slice(-2)).toEqual([
			{
				type: "output",
				data: `\r\n\u001b[?7hpi-host: this host restarts. It holds 1 conversation, 1 idle. Each is parked and comes back as the host starts again, and this window joins its own by itself. If the host doesn't start, each stays held in "${roster}".\r\n`,
			},
			{ type: "restarting" },
		]);
		expect(said).toEqual([
			"Restart step: telling each window to join again, and closing the socket",
			"Restart step: parking 1 conversation, its bash calls carried",
			`Restart step: letting go of the roster, which keeps 1 hold in "${roster}" for the next host`,
			"Restart step: stopped, with every hold kept",
		]);
	});

	it("tells no window and says no step once a restart it said its way back for is refused", async () => {
		const served = await serve();
		const window = await attached(served.path, await opened(served.path));

		served.restartComing(true);
		served.wayBack?.();
		served.restartComing(false);
		said.length = 0;
		await served.stop();
		await window.closed;

		expect(window.frames(), "nothing drawn, and no word to join again").toEqual(
			[],
		);
		expect(said.filter((line) => line.startsWith("Restart step"))).toEqual([]);
	});

	it("names a conversation whose session file is gone before the restart, and tells its window", async () => {
		const served = await serve((h) => engine(h, { unwritten: true }));
		const sessionId = await opened(served.path);
		const window = await attached(served.path, sessionId);

		served.restartComing(true);
		const journal = served.wayBack?.() ?? [];
		await served.stop();
		await window.closed;

		const named = `1 cannot come back: ${sessionAddress(sessionId)} (${sessionId}), since its session file`;
		expect(journal[0]).toContain(
			"and 1 cannot come back: each other is parked",
		);
		expect(journal[2]).toContain(named);
		expect(window.frames().at(-2)?.data).toContain(named);
	});

	it("names apart a conversation the host could not resume as it started", async () => {
		const first = await serve();
		const sessionId = await opened(first.path);
		await first.stop();
		const served = await serve((h) =>
			engine(h, { refused: new Set([sessionId]) }),
		);

		const journal = served.wayBack?.() ?? [];

		expect(journal[0]).toContain(
			"It holds 1 conversation, 1 held but not running, and 1 may not come back: each other is parked",
		);
		expect(journal[2]).toBe(
			`1 held but not running may stay so, since this host could not resume it as it started and the next start tries again: ${sessionAddress(sessionId)} (${sessionId}): pi would not open it.`,
		);
	});

	it("says no step as it stops for any other reason", async () => {
		const served = await serve();
		await opened(served.path);
		said.length = 0;

		await served.stop();

		expect(said.filter((line) => line.startsWith("Restart step"))).toEqual([]);
	});
});
