/**
 * E36 and E37: a seat on a room whose node freezes a parked program.
 * A plain pi in a terminal, on a room as its launcher makes one (a
 * worker socket named, its conversation kept across a start), is
 * parked from outside its window. It says its park, has its node name
 * what a wake starts and mark its hold, and asks to be frozen where it
 * stands; the stand-in node stops it with SIGSTOP, as support/
 * freezing-node.ts says.
 *
 * E36 ends the frozen pi with a kill it can't hear, as its holder ends
 * one at a claim, a lay or a short machine. Nothing ran between the
 * freeze and the kill, so whatever a start needs was written before
 * the ask or is lost: the next pi on the conversation, started cold as
 * a wake starts one, reads the park's marker, says it woke from a
 * park, holds every word the conversation held, and answers.
 *
 * E37 thaws it. The same process reads its node's answer, says it
 * woke thawed where it stood, is present to its node on a connection
 * made anew, takes the words steered to it while it stood frozen, and
 * answers them.
 *
 * Runs on the host's pi, as support/host-pi.ts finds it, skipped saying
 * why without one. It starts no host: it is here for the seal, the
 * scripted model and the terminal pi.
 */

import { execFileSync } from "node:child_process";
import { randomUUID } from "node:crypto";
import { readFileSync } from "node:fs";
import { mkdir, realpath, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { afterEach, beforeEach, expect } from "vitest";
import { readParked } from "../../../lib/internal/session/park.ts";
import { sessionAddress } from "../../../lib/mesh/address.ts";
import {
	type FreezingNode,
	startFreezingNode,
} from "./support/freezing-node.ts";
import {
	entriesOf,
	onHostPi,
	ROUND_TRIP_MS,
	repliesIn,
	steerInbox,
	textOf,
	untilAnswered,
} from "./support/hosted-case.ts";
import { itOnlyOn } from "./support/only-on.mts";
import { SCRIPTED } from "./support/scripted-model.ts";
import { type Seal, seal } from "./support/seal.ts";
import {
	SCRIPTED_PROVIDER,
	START_MS,
	startTerminalPi,
	type TerminalPi,
} from "./support/terminal-pi.ts";

/** This harness, which the plain pi loads as its one package. */
const HARNESS = resolve(import.meta.dirname, "../../..");

/** The entry a session's log keeps of a wake from a park. */
const PARK_WOKE = "park-woke";

/**
 * How long a Park from outside may take to reach the ask: a look at
 * its inbox, its node's naming and mark, and the writes before a
 * freeze, each within its own bound.
 */
const PARK_MS = 90_000;

/** How long the stand-in keeps a pi frozen before it thaws it. */
const FROZEN_MS = 3_000;

/** How long a case may take: two starts at most, a park, and its turns. */
const CASE_MS = START_MS * 2 + PARK_MS + ROUND_TRIP_MS * 4;

let sealed: Seal;
let node: FreezingNode | undefined;
let plain: TerminalPi | undefined;
/** The pi the stand-in node stops and continues. */
let seat = 0;
beforeEach(async () => {
	sealed = await seal();
	node = undefined;
	plain = undefined;
	seat = 0;
	terminal = 0;
});
afterEach(async () => {
	// Continued first: a stopped pi hears no hang-up.
	signalSeat("SIGCONT");
	await plain?.stop();
	await node?.close();
	await sealed.dispose();
});

/** What the kernel says of `pid` after its name: its state, its parent and on. */
function statOf(pid: number): string[] {
	try {
		return (
			readFileSync(`/proc/${pid}/stat`, "utf8")
				.split(") ")
				.at(-1)
				?.split(" ") ?? []
		);
	} catch {
		// No such process.
		return [];
	}
}

/** The state the kernel says `pid` is in: `T` while stopped. */
function stateOf(pid: number): string | undefined {
	return statOf(pid)[0];
}

/** The terminal's own program, script(1), which runs the seat's pi. */
let terminal = 0;

/**
 * Signal the seat's pi, which may have gone. A freezer stops a hold's
 * whole scope, its terminal's program with it; here script(1) stops
 * itself as the pi it runs is stopped, as it does for a job a shell
 * suspends, and continues that pi only once it is continued itself.
 * So a continue goes to both, or the terminal would stand stopped
 * with nobody reading what the pi draws.
 */
function signalSeat(signal: NodeJS.Signals): void {
	if (seat === 0) return;
	if (signal === "SIGSTOP") terminal = Number(statOf(seat)[1] ?? 0);
	for (const pid of signal === "SIGCONT" ? [seat, terminal] : [seat]) {
		if (pid === 0) continue;
		try {
			process.kill(pid, signal);
		} catch {
			// It went on its own.
		}
	}
}

/** The seal's park folder, where a park's marker is written. */
function parkFolder(): string {
	return join(
		sealed.env.XDG_STATE_HOME ?? "",
		"pi",
		"agentic-harness.pi",
		"park-workflow",
	);
}

/**
 * Make the seal's home a place a bare pi loads this harness and the
 * scripted model in, and answer the trusted folder it starts in. No
 * host runs here to write the settings, so the case writes them.
 */
async function trustedFolder(): Promise<string> {
	const agent = join(sealed.home, ".pi", "agent");
	const cwd = join(sealed.home, "w");
	await mkdir(cwd, { recursive: true });
	// A repository of its own, so git run here never looks above the seal.
	execFileSync("git", ["init", "--quiet", cwd], { stdio: "ignore" });
	await mkdir(agent, { recursive: true });
	await writeFile(
		join(agent, "trust.json"),
		JSON.stringify({ [await realpath(sealed.home)]: true }),
	);
	await writeFile(
		join(agent, "settings.json"),
		JSON.stringify({
			defaultProvider: SCRIPTED.provider,
			defaultModel: SCRIPTED.id,
			packages: [HARNESS],
			// A seat takes no flag a start made again would lose.
			extensions: [SCRIPTED_PROVIDER, "-builtin:codemode"],
			retry: { enabled: false },
			compaction: { enabled: false },
		}),
	);
	return realpath(cwd);
}

/** What a room's launcher sets for a seat, with the stand-in as its node. */
function roomEnv(socket: string): NodeJS.ProcessEnv {
	return {
		MYCELIUM_WORKER_SOCKET: socket,
		PI_ROOM_KEEPS_SESSIONS: "1",
		PI_ROOM_BEGINS_WHERE_HELD: "1",
	};
}

/**
 * A seat on a room that has answered once, parked from outside its
 * window and stopped by its node: the seat, its log, and what stood as
 * it asked to be frozen.
 */
async function frozenSeat(pi: string) {
	const cwd = await trustedFolder();
	const socket = join(sealed.env.XDG_RUNTIME_DIR ?? "", "worker.sock");
	const standIn = await startFreezingNode(socket, {
		folder: cwd,
		signal: signalSeat,
	});
	node = standIn;
	const started = await startTerminalPi({
		seal: sealed,
		packageDir: pi,
		cwd,
		env: roomEnv(socket),
		bare: true,
	});
	plain = started;
	seat = started.pid;
	const word = `before-${randomUUID()}`;
	await started.prompt(word);
	await untilAnswered(
		"the seat answers",
		async () => repliesIn(started.file()) > 0,
		ROUND_TRIP_MS,
	);
	const file = started.file() ?? "";

	await steerInbox(sealed, sessionAddress(started.sessionId), "", "park");
	let stood: Awaited<ReturnType<FreezingNode["frozen"]>> | undefined;
	void standIn.frozen().then((at) => {
		stood = at;
	});
	await untilAnswered(
		"the seat asks its node to freeze it",
		async () => stood !== undefined,
		PARK_MS,
	);
	if (stood === undefined) throw new Error("it never asked to be frozen");
	return { started, standIn, file, word, cwd, socket, stood };
}

/** The entries of `file` that say a wake from a park. */
function wokes(file: string): Record<string, unknown>[] {
	return entriesOf(file).filter((entry) => entry.customType === PARK_WOKE);
}

/** Cases only Linux runs: the kernel's word on a stopped process is read from /proc. */
const onLinux = itOnlyOn(
	"linux",
	"a stopped process is told from a running one by /proc",
);

onLinux(
	"E36: a seat killed where its node froze it starts cold with nothing lost",
	async ({ skip }) => {
		await onHostPi(
			skip,
			() => plain?.errors() ?? "",
			async (pi) => {
				const { started, standIn, file, word, cwd, socket, stood } =
					await frozenSeat(pi);

				// Stopped where it stood, by the kernel's own word, with its
				// park whole: said to its node, marked, and no connection kept
				// but the one it asked on.
				expect(stateOf(started.pid), "it is stopped").toBe("T");
				const parkAsks = stood.asked.filter((word) =>
					["AgainOwn", "ParkOwn", "FreezeOwn"].includes(word),
				);
				expect(parkAsks, "named, marked parked, then frozen").toEqual([
					"AgainOwn",
					"ParkOwn",
					"FreezeOwn",
				]);
				expect(stood.asked.at(-1), "the freeze is asked last").toBe(
					"FreezeOwn",
				);
				expect(stood.others, "it keeps no other connection").toBe(0);
				expect(
					readParked(started.sessionId, parkFolder())?.session,
					"its marker stands",
				).toBe(started.sessionId);
				expect(standIn.named(), "a wake starts its conversation").toEqual(
					expect.arrayContaining(["--session", started.sessionId]),
				);
				const held = textOf(file);

				// Ended frozen, as its holder ends one: it hears nothing.
				process.kill(started.pid, "SIGKILL");
				// Its terminal runs again to find it gone.
				signalSeat("SIGCONT");
				await untilAnswered(
					"the frozen seat is gone",
					async () => started.ended(),
					ROUND_TRIP_MS,
				);
				expect(textOf(file), "nothing was written as it died").toBe(held);

				// A wake starts it cold, on the conversation its park named.
				const woken = await startTerminalPi({
					seal: sealed,
					packageDir: pi,
					cwd,
					file,
					env: roomEnv(socket),
					bare: true,
				});
				plain = woken;
				seat = woken.pid;
				await untilAnswered(
					"the cold start says it woke from a park",
					async () => wokes(file).length === 1,
					ROUND_TRIP_MS,
				);
				expect(woken.sessionId, "the same conversation").toBe(
					started.sessionId,
				);
				expect(wokes(file)[0]?.details).not.toMatchObject({ thawed: true });
				expect(
					readParked(started.sessionId, parkFolder()),
					"parked no more",
				).toBeUndefined();
				expect(
					textOf(file).startsWith(held),
					"its log keeps what it held",
				).toBe(true);
				expect(textOf(file)).toContain(word);

				const after = `after-${randomUUID()}`;
				const before = repliesIn(file);
				await woken.prompt(after);
				await untilAnswered(
					"it answers as itself",
					async () => repliesIn(file) > before,
					ROUND_TRIP_MS,
				);
			},
		);
	},
	CASE_MS,
);

onLinux(
	"E37: a seat its node thaws takes up in the same process, with what reached it while frozen",
	async ({ skip }) => {
		await onHostPi(
			skip,
			() => plain?.errors() ?? "",
			async (pi) => {
				const { started, standIn, file } = await frozenSeat(pi);
				expect(stateOf(started.pid), "it is stopped").toBe("T");
				expect(standIn.present(), "its node holds no presence of it").toBe(0);

				// Words steered to it while it stands frozen wait in its inbox.
				const steered = `while-frozen-${randomUUID()}`;
				const before = repliesIn(file);
				await steerInbox(sealed, sessionAddress(started.sessionId), steered);
				// any time: only how long it stands frozen, which its own clock
				// reads back; nothing is waited for.
				await new Promise((done) => setTimeout(done, FROZEN_MS));
				expect(textOf(file), "frozen, it took nothing").not.toContain(steered);

				standIn.thaw();

				await untilAnswered(
					"it says it woke, thawed where it stood",
					async () => wokes(file).length === 1,
					ROUND_TRIP_MS,
				);
				expect(wokes(file)[0]?.details).toMatchObject({ thawed: true });
				expect(started.ended(), "the same process runs on").toBe(false);
				expect(stateOf(started.pid)).not.toBe("T");
				expect(
					readParked(started.sessionId, parkFolder()),
					"parked no more",
				).toBeUndefined();
				await untilAnswered(
					"it is present to its node again, on a connection made anew",
					async () => standIn.present() === 1,
					ROUND_TRIP_MS,
				);
				await untilAnswered(
					"it takes the words steered to it while frozen, and answers",
					async () =>
						textOf(file).includes(steered) && repliesIn(file) > before,
					ROUND_TRIP_MS,
				);
				expect(standIn.freezes(), "frozen once").toBe(1);
			},
		);
	},
	CASE_MS,
);
