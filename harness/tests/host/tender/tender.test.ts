/**
 * The tender as its hold runs it: a node of its own, against a socket
 * that answers as a host does. What it asks, what ends it, and what it
 * asks of the host as its hold is stopped.
 */
import { type ChildProcess, spawn } from "node:child_process";
import { once } from "node:events";
import { readFileSync } from "node:fs";
import { mkdtemp, rm } from "node:fs/promises";
import { createServer, type Server, type Socket } from "node:net";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { afterEach, beforeEach, expect, it } from "vitest";
import { until } from "../../support/until.ts";
import { itOnlyOn } from "../end-to-end/support/only-on.mts";

const TENDER = resolve(import.meta.dirname, "../../../host/tender/tender.mjs");
const HOST = { key: "work-background", owner: { pid: 1, startedAt: 1 } };

/** How long the tender may take to do what a case waits on, on a busy machine. */
const WITHIN_MS = 20_000;

/** The most memory one tender may hold, as its hold is charged for it. */
const MOST_RESIDENT_KB = 96 * 1024;

interface Asked {
	readonly op: string;
	readonly sessionId?: string;
	readonly by?: string;
	readonly expectedHost?: unknown;
	readonly socket: Socket;
	/** Answer it well, with `result`. */
	ok(result: unknown): void;
	/** Refuse it with `code`. */
	refuse(code: string): void;
	/** Say `line` after its answer. */
	say(line: unknown): void;
}

let dir: string;
let path: string;
let server: Server;
let asked: Asked[];
let waiting: Array<() => void>;
let tender: ChildProcess | undefined;
let wrote: string;

beforeEach(async () => {
	dir = await mkdtemp(join(tmpdir(), "tn-"));
	path = join(dir, "host.sock");
	asked = [];
	waiting = [];
	wrote = "";
	server = createServer((socket) => {
		let kept = "";
		socket.setEncoding("utf8");
		socket.on("error", () => {});
		socket.on("data", (chunk: string) => {
			kept += chunk;
			for (let at = kept.indexOf("\n"); at >= 0; at = kept.indexOf("\n")) {
				const request = JSON.parse(kept.slice(0, at));
				kept = kept.slice(at + 1);
				const say = (line: unknown) =>
					socket.write(`${JSON.stringify(line)}\n`);
				asked.push({
					...request,
					socket,
					say,
					ok: (result) => say({ v: 1, id: request.id, ok: true, result }),
					refuse: (code) =>
						say({
							v: 1,
							id: request.id,
							ok: false,
							error: { code, message: `refused as ${code}` },
						}),
				});
			}
			for (const wake of waiting.splice(0)) wake();
		});
	});
	await new Promise<void>((listening) => server.listen(path, listening));
});
afterEach(async () => {
	tender?.kill("SIGKILL");
	tender = undefined;
	for (const one of asked) one.socket.destroy();
	await new Promise((closed) => server.close(closed));
	await rm(dir, { recursive: true, force: true });
});

/** Start the tender of `sessionId`, answering how it ends. */
function tending(sessionId: string): Promise<number | null> {
	const child = spawn(
		process.execPath,
		[TENDER, "--socket", path, "--session", sessionId],
		{ stdio: ["ignore", "pipe", "pipe"] },
	);
	tender = child;
	for (const stream of [child.stdout, child.stderr])
		stream.on("data", (chunk) => {
			wrote += String(chunk);
		});
	// any time: a tender that never ends is ended so its case fails, not hangs.
	const bound = setTimeout(() => child.kill("SIGKILL"), WITHIN_MS * 2);
	return once(child, "exit").then(([code]) => {
		clearTimeout(bound);
		return code;
	});
}

/** The host's `at`th ask, once the tender has made it. */
async function ask(at: number): Promise<Asked> {
	const bound = Date.now() + WITHIN_MS;
	while (asked.length <= at) {
		if (Date.now() > bound)
			throw new Error(`The tender asked ${asked.length} time(s):\n${wrote}`);
		await new Promise<void>((wake) => {
			waiting.push(wake);
			// any time: a look again, should no ask wake it.
			setTimeout(wake, 100);
		});
	}
	const one = asked[at];
	if (!one) throw new Error("no such ask");
	return one;
}

it("tends its session and ends, as its hold does, once the host says it ended", async () => {
	const ended = tending("a");

	const first = await ask(0);
	first.ok({ sessionId: "a" });
	first.say({ type: "ended" });

	expect(await ended, wrote).toBe(0);
	expect(first).toMatchObject({ op: "tend", sessionId: "a" });
	expect(wrote).toContain("with no screen of pi's");
});

it("ends at once for a session no host holds", async () => {
	const ended = tending("a");

	(await ask(0)).refuse("not-held");

	expect(await ended, wrote).toBe(0);
	expect(wrote).toContain("held by no host now");
});

it("asks again of a host that refused it for another reason, or closed its connection", async () => {
	const ended = tending("a");

	(await ask(0)).refuse("unsupported");
	const second = await ask(1);
	second.ok({ sessionId: "a" });
	second.socket.destroy();
	const third = await ask(2);
	third.ok({ sessionId: "a" });
	third.say({ type: "replaced" });

	expect(await ended, wrote).toBe(0);
	expect([second.op, third.op]).toEqual(["tend", "tend"]);
	expect(wrote).toContain("another hold tends a now");
});

it("closes the session it tends now, by the host's own identity, once its hold is stopped", async () => {
	const ended = tending("a");
	const first = await ask(0);
	first.ok({ sessionId: "a" });
	first.say({ type: "became", sessionId: "b" });
	// A key in a window on its hold ends nothing.
	tender?.kill("SIGINT");
	await until(
		"the tender says a key ends nothing",
		() => wrote.includes("a key ends nothing here"),
		WITHIN_MS,
	);

	tender?.kill("SIGTERM");
	(await ask(1)).ok({ sessions: [{ sessionId: "b" }], host: HOST });
	const close = await ask(2);
	close.ok({ sessionId: "b" });

	expect(await ended, wrote).toBe(0);
	expect(wrote).toContain("stop this hold to close b");
	expect(asked[1]).toMatchObject({ op: "list" });
	expect(close).toMatchObject({
		op: "close",
		sessionId: "b",
		by: "its hold, stopped (SIGTERM)",
		expectedHost: HOST,
	});
});

it("asks no close for a session the host no longer lists as its hold is stopped", async () => {
	const ended = tending("a");
	(await ask(0)).ok({ sessionId: "a" });

	tender?.kill("SIGHUP");
	(await ask(1)).ok({ sessions: [], host: HOST });

	expect(await ended, wrote).toBe(0);
	expect(asked.map((one) => one.op)).toEqual(["tend", "list"]);
});

itOnlyOn("linux", "a process's resident memory is read from /proc")(
	"holds little memory, since it is all a hold with no screen keeps",
	async () => {
		void tending("a");
		(await ask(0)).ok({ sessionId: "a" });

		const status = readFileSync(`/proc/${tender?.pid}/status`, "utf8");
		const resident = Number(/^VmRSS:\s+(\d+) kB$/m.exec(status)?.[1]);

		expect(resident, status).toBeGreaterThan(0);
		expect(resident, `it holds ${resident} kB resident`).toBeLessThan(
			MOST_RESIDENT_KB,
		);
	},
);
