/**
 * The tender as its hold runs it: a node of its own, against a socket
 * that answers as a host does. What it asks, what ends it, what it
 * asks of the host as its hold is stopped, and what it tells its
 * machine's mycelium node, against a socket that answers as one does.
 * And what it becomes once its session left its host for plain pi: the
 * program it was handed, in its place, standing in for pi here.
 */
import { type ChildProcess, spawn } from "node:child_process";
import { once } from "node:events";
import { existsSync, readFileSync, realpathSync } from "node:fs";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { createServer, type Server, type Socket } from "node:net";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { afterEach, beforeEach, expect, it } from "vitest";
import { socketName } from "../../../lib/internal/socket-name.ts";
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

/** One word a tender said to the stand-in node, and the connection it keeps. */
interface Told {
	readonly said: unknown;
	readonly socket: Socket;
}
let nodePath: string;
let node: Server;
let told: Told[];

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
	await new Promise<void>((listening) =>
		server.listen(socketName(path), listening),
	);
	nodePath = join(dir, "node.sock");
	told = [];
	node = createServer((socket) => {
		let kept = "";
		socket.setEncoding("utf8");
		socket.on("error", () => {});
		socket.on("data", (chunk: string) => {
			kept += chunk;
			for (let at = kept.indexOf("\n"); at >= 0; at = kept.indexOf("\n")) {
				told.push({ said: JSON.parse(kept.slice(0, at)), socket });
				kept = kept.slice(at + 1);
			}
		});
	});
	await new Promise<void>((listening) =>
		node.listen(socketName(nodePath), listening),
	);
});
afterEach(async () => {
	tender?.kill("SIGKILL");
	tender = undefined;
	for (const one of [...asked, ...told]) one.socket.destroy();
	await new Promise((closed) => server.close(closed));
	await new Promise((closed) => node.close(closed));
	await rm(dir, { recursive: true, force: true });
});

/**
 * Start the tender of `sessionId`, answering how it ends; told of the
 * stand-in node only where `more` names it, and started with `env`
 * over this process's own.
 */
function tending(
	sessionId: string,
	more: readonly string[] = [],
	env: NodeJS.ProcessEnv = {},
): Promise<number | null> {
	const child = spawn(
		process.execPath,
		[
			"--disable-warning=MODULE_TYPELESS_PACKAGE_JSON",
			TENDER,
			"--socket",
			path,
			"--session",
			sessionId,
			...more,
		],
		{ stdio: ["ignore", "pipe", "pipe"], env: { ...process.env, ...env } },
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

/**
 * A program standing in for pi: it writes what it was started as to
 * the file its first word names, and ends with a code of its own.
 */
const STAND_IN = `import { writeFileSync } from "node:fs";
writeFileSync(process.argv[2], JSON.stringify({
	pid: process.pid,
	argv: process.argv.slice(3),
	cwd: process.cwd(),
	screen: process.env.PI_SCREEN ?? null,
	first: process.env.QUEST_WORKFLOW_FIRST_WORDS ?? null,
	kept: process.env.TENDER_CASE_KEPT ?? null,
}));
process.exit(7);
`;

it("becomes the pi it was handed, on its session's log and in its folder, once the host says it left for plain pi", async () => {
	const program = join(dir, "stand-in.mjs");
	const was = join(dir, "was.json");
	const work = join(dir, "work");
	await writeFile(program, STAND_IN);
	await mkdir(work);
	const ended = tending(
		"a",
		[
			"--without",
			"PI_SCREEN,QUEST_WORKFLOW_FIRST_WORDS",
			"--",
			program,
			was,
			"--model",
			"a-model",
		],
		{
			PI_SCREEN: "none",
			QUEST_WORKFLOW_FIRST_WORDS: "said once",
			TENDER_CASE_KEPT: "yes",
		},
	);
	const pid = tender?.pid;

	const first = await ask(0);
	first.ok({ sessionId: "a" });
	first.say({ type: "released", file: "/logs/a.jsonl", cwd: work });

	expect(await ended, wrote).toBe(7);
	expect(JSON.parse(readFileSync(was, "utf8"))).toEqual({
		// The same process, so its hold never saw an exit.
		pid,
		argv: ["--model", "a-model", "--session", "/logs/a.jsonl"],
		cwd: realpathSync(work),
		screen: null,
		first: null,
		kept: "yes",
	});
	expect(wrote).toContain("a left its host for plain pi");
	expect(
		asked.map((one) => one.op),
		"it asks no close",
	).toEqual(["tend"]);
});

it("ends, naming the log, where it was handed no pi to become", async () => {
	const ended = tending("a");

	const first = await ask(0);
	first.ok({ sessionId: "a" });
	first.say({ type: "released", file: "/logs/a.jsonl", cwd: dir });

	expect(await ended, wrote).toBe(0);
	expect(wrote).toContain(
		"a left its host for plain pi, and this hold was handed no pi to become, so it ends: the session is opened again from its log, /logs/a.jsonl",
	);
});

it("ends, saying why, where the folder its session ran in can't be entered", async () => {
	const program = join(dir, "stand-in.mjs");
	await writeFile(program, STAND_IN);
	const gone = join(dir, "gone");
	const ended = tending("a", ["--", program, join(dir, "was.json")]);

	const first = await ask(0);
	first.ok({ sessionId: "a" });
	first.say({ type: "released", file: "/logs/a.jsonl", cwd: gone });

	expect(await ended, wrote).toBe(1);
	expect(wrote).toContain(
		`a left its host for plain pi, and its folder, ${gone}, can't be entered`,
	);
	expect(wrote).toContain("opened again from its log, /logs/a.jsonl");
});

it("starts no pi where its hold was stopped before the host said its session left", async () => {
	const program = join(dir, "stand-in.mjs");
	const was = join(dir, "was.json");
	await writeFile(program, STAND_IN);
	const ended = tending("a", ["--", program, was]);
	const first = await ask(0);
	first.ok({ sessionId: "a" });

	tender?.kill("SIGTERM");
	// Its ask of what the host holds is out, and unanswered.
	await ask(1);
	first.say({ type: "released", file: "/logs/a.jsonl", cwd: dir });

	expect(await ended, wrote).toBe(0);
	expect(wrote).toContain(
		"a left its host for plain pi as this hold was stopped, so it ends: the session is opened again from its log, /logs/a.jsonl",
	);
	expect(existsSync(was), "the pi it was handed never ran").toBe(false);
});

/** The stand-in node's `at`th word from the tender, once it is said. */
async function word(at: number): Promise<Told> {
	await until(
		`the tender tells the node a word number ${at + 1}`,
		() => told.length > at,
		WITHIN_MS,
	);
	const one = told[at];
	if (!one) throw new Error("no such word");
	return one;
}

/** Answer `one` as a node does: `answer` under `Ok` or `Err`. */
function answered(one: Told, answer: Record<string, string>): void {
	one.socket.write(`${JSON.stringify(answer)}\n`);
}

it("tells its machine's node which session it tends, and again once the node closed its word", async () => {
	const ended = tending("a", ["--node", nodePath]);
	const first = await ask(0);
	first.ok({ sessionId: "a" });

	const kept = await word(0);
	answered(kept, { Ok: "Tends" });
	// A node that started again: its connections close, and it kept nothing.
	kept.socket.destroy();
	const again = await word(1);
	answered(again, { Ok: "Tends" });
	first.say({ type: "ended" });

	expect(await ended, wrote).toBe(0);
	expect(told.map((one) => one.said)).toEqual([
		{ Tends: { session: "a" } },
		{ Tends: { session: "a" } },
	]);
	expect(wrote).not.toContain("this machine's node");
});

it("tells the node the session its own became, on a new word, and drops the old", async () => {
	const ended = tending("a", ["--node", nodePath]);
	const first = await ask(0);
	first.ok({ sessionId: "a" });
	const old = await word(0);
	answered(old, { Ok: "Tends" });
	let dropped = false;
	old.socket.on("close", () => {
		dropped = true;
	});

	first.say({ type: "became", sessionId: "b" });
	const next = await word(1);
	answered(next, { Ok: "Tends" });
	await until("the tender drops its word for a", () => dropped, WITHIN_MS);
	first.say({ type: "ended" });

	expect(await ended, wrote).toBe(0);
	expect(next.said).toEqual({ Tends: { session: "b" } });
	expect(told, "the dropped word is not said again").toHaveLength(2);
});

// The second is what a node from before its worker socket took the word
// answers: no ask it knows. The lane it is said from lives on all the same.
it.each([
	["its word", "skiff: this process runs in no hold here"],
	[
		"the word as no ask it knows",
		"not an ask of the worker socket: unknown variant `Tends`, expected one of `Presence`, `Send`",
	],
])("tends on where the node refuses %s, saying why once", async (_, why) => {
	const ended = tending("a", ["--node", nodePath]);
	const first = await ask(0);
	first.ok({ sessionId: "a" });

	answered(await word(0), { Err: why });
	await until(
		"the tender says the node refused",
		() => wrote.includes("names no hold for a"),
		WITHIN_MS,
	);
	first.say({ type: "ended" });

	expect(await ended, wrote).toBe(0);
	expect(wrote).toContain(why);
	expect(wrote).toContain("the session runs on");
	expect(told, "a refused word is not said again at once").toHaveLength(1);
});

it("tends on with no node listening, saying so once however often it tries", async () => {
	const ended = tending("a", ["--node", join(dir, "none.sock")]);
	const first = await ask(0);
	first.ok({ sessionId: "a" });

	await until(
		"the tender says the node took no word",
		() => wrote.includes("took no word"),
		WITHIN_MS,
	);
	first.say({ type: "ended" });

	expect(await ended, wrote).toBe(0);
	expect(wrote.split("took no word")).toHaveLength(2);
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
