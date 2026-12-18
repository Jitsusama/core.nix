/**
 * The ask to be frozen, made for real: a process of its own asks a
 * stand-in node, which stops it with SIGSTOP as a holder's freezer
 * stops a hold's program, and continues it a second later.
 *
 * The cases beside this one stand in for the stop with a clock the
 * test moves. Here the kernel stops the asker in the middle of its
 * read, so what is shown is what a thaw relies on: the machine's
 * clock ran on while it stood, a beat reads the gap, a timer that came
 * due meanwhile fires as it runs again, and an answer that never came
 * is still a thaw where the gap says so.
 */

import { type ChildProcess, spawn } from "node:child_process";
import { rmSync } from "node:fs";
import { createServer, type Server, type Socket } from "node:net";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { socketName } from "../../../lib/internal/socket-name.ts";
import type { Freeze } from "../../../lib/mesh/own-freeze.ts";
import { socketFolder } from "../../setup/temp-root.ts";

const ASKER = join(import.meta.dirname, "fixtures/asks-freeze.mts");

/** How long the stand-in keeps the asker stopped. */
const STOPPED_MS = 1_200;

/** How long a case may take: node's start, the stop, and its end. */
const CASE_MS = 30_000;

let sockets = "";
let server: Server | undefined;
let asker: ChildProcess | undefined;

beforeEach(() => {
	sockets = socketFolder("freeze-");
});
afterEach(async () => {
	asker?.kill("SIGCONT");
	asker?.kill("SIGKILL");
	asker = undefined;
	await new Promise<void>((done) => {
		if (server) server.close(() => done());
		else done();
	});
	server = undefined;
	rmSync(sockets, { recursive: true, force: true });
});

/** What the asker said, read once it has ended. */
interface Said {
	/** How it answered its ask. */
	readonly answer: Freeze;
	/** How late its timer fired, in milliseconds. */
	readonly timerLate: number;
	/** The lines it wrote, in order, by their first word. */
	readonly order: readonly string[];
}

/**
 * Run the asker against a stand-in node that stops it as it asks,
 * continues it {@link STOPPED_MS} later and then does `thawed` with
 * the connection it asked on.
 */
async function frozenThen(
	stoppedForMs: number,
	thawed: (asked: Socket) => void,
): Promise<Said> {
	const socket = join(sockets, "worker.sock");
	const serving = createServer((asked) => {
		asked.setEncoding("utf8");
		// The asker hangs up once it has judged; that is no fault here.
		asked.on("error", () => undefined);
		asked.once("data", () => {
			asker?.kill("SIGSTOP");
			// any time: how long it stands stopped, which the asker's own
			// clock reads back; nothing is waited for.
			setTimeout(() => {
				asker?.kill("SIGCONT");
				thawed(asked);
			}, STOPPED_MS);
		});
	});
	server = serving;
	await new Promise<void>((done) => serving.listen(socketName(socket), done));
	const child = spawn(
		process.execPath,
		[
			"--disable-warning=MODULE_TYPELESS_PACKAGE_JSON",
			ASKER,
			socket,
			String(stoppedForMs),
		],
		{ stdio: ["ignore", "pipe", "inherit"] },
	);
	asker = child;
	let out = "";
	child.stdout?.setEncoding("utf8");
	child.stdout?.on("data", (chunk: string) => {
		out += chunk;
	});
	await new Promise((ended) => child.once("exit", ended));
	const lines = out.split("\n").filter((line) => line !== "");
	const after = (word: string) =>
		lines.find((line) => line.startsWith(`${word} `))?.slice(word.length + 1);
	const answer: Freeze = JSON.parse(after("answer") ?? "null");
	return {
		answer,
		timerLate: Number(after("timer")),
		order: lines.map((line) => line.split(" ")[0] ?? ""),
	};
}

describe("a process its node stops as it asks to be frozen", () => {
	it(
		"reads the answer as it runs again, having stood stopped as long as it was, and fires a timer that came due meanwhile",
		async () => {
			const said = await frozenThen(60_000, (asked) =>
				asked.write('{"Ok":"Frozen"}\n'),
			);

			expect(said.answer.kind).toBe("thawed");
			if (said.answer.kind !== "thawed") return;
			// Its own clock read back how long it stood: most of the stop,
			// and no more than the stop with a loaded machine's slack.
			expect(said.answer.frozenMs).toBeGreaterThan(STOPPED_MS * 0.6);
			expect(said.answer.frozenMs).toBeLessThan(STOPPED_MS + 10_000);
			// Due a quarter second in, the timer fired only once it ran again.
			expect(said.timerLate).toBeGreaterThan(STOPPED_MS * 0.5);
			expect(said.order).toEqual(["asking", "timer", "answer"]);
		},
		CASE_MS,
	);

	it(
		"is thawed by its stopped clock where its node's answer never came",
		async () => {
			const said = await frozenThen(STOPPED_MS / 2, (asked) => asked.destroy());

			expect(said.answer.kind).toBe("thawed");
		},
		CASE_MS,
	);

	it(
		"is unanswered where it stood stopped for less than reads as a freeze",
		async () => {
			const said = await frozenThen(60_000, (asked) => asked.destroy());

			expect(said.answer).toEqual({
				kind: "unanswered",
				why: "its node hung up without an answer",
			});
		},
		CASE_MS,
	);
});
