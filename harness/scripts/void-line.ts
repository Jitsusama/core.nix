/**
 * The void's door, run by the launcher's agents daemon each time the
 * person presses Return at the talk line: what becomes of the line, by
 * a program, with no model's turn between their Return and being told
 * which cell has it (lib/internal/void-line/door.ts).
 *
 * It reads one ask as JSON on standard input and prints one answer as
 * JSON, and always exits 0 once it has read an ask, so the daemon
 * hands the shell the answer whole: `{"void": {...}}` saying where the
 * line went, or `{"error": {"code", "message"}}` saying what failed
 * and what to do next.
 *
 *   {"does":"say","text":"<words and Attached: rows>","at":<ms>,"hears":"<the void's address>"}
 *   {"does":"started","line":"YYYY-MM-DD HH:MM","at":<ms>,"cell":{"address":"…","machine":"…"}}
 *   {"does":"unstarted","line":"YYYY-MM-DD HH:MM","at":<ms>,"why":"…"}
 *   {"does":"reply","line":"YYYY-MM-DD HH:MM","text":"…","at":<ms>,"hears":"…"}
 *   {"does":"take","line":"YYYY-MM-DD HH:MM","at":<ms>,"hears":"…"}
 *
 * `--record <folder>` names the void's folder, which holds its day
 * files and `answers.jsonl`; left out, it is `void` under the state
 * folder. `--node <socket>` names the node whose cells count as live,
 * `--quests <folder>` the quests' folder and `--messages <folder>` the
 * mesh's; each left out is what a session on this machine would use.
 * It reads open quests' READMEs, the last two days of mesh
 * messages, the node's list of cells and, for a pull request he links,
 * the files it touches (three seconds at most), and writes only the
 * void's record and the message a claimed line goes out as.
 *
 *   printf '%s' "$ASK" | node scripts/void-line.ts --record ~/.local/state/void
 */

import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";
import { thisMachine } from "../lib/internal/machine/machine.ts";
import { questsDir, stateDir } from "../lib/internal/paths.ts";
import { isRecord } from "../lib/internal/record.ts";
import { claimOf } from "../lib/internal/void-line/claim.ts";
import {
	type Answer,
	asked,
	type Door,
} from "../lib/internal/void-line/door.ts";
import { mintedAt } from "../lib/internal/void-line/minted.ts";
import { homeOf } from "../lib/mesh/group.ts";
import { senderIdentity, shortId } from "../lib/mesh/message.ts";
import { homeNodeSocket, listAt } from "../lib/mesh/node.ts";
import { folderTransport, type Transport } from "../lib/mesh/transport.ts";
import { workerSocket } from "../lib/mesh/worker-socket.ts";
import { filesOf, openQuests, RELAYS, sendersIn } from "./void-owner.ts";

/** How long a pull request's files are waited for: he is waiting on the line. */
const FILES_PATIENCE_MS = 3000;

/** How long the node is given to list its cells. */
const CELLS_PATIENCE_MS = 2000;

/** The key every cell's record begins with at the node. */
const CELL = "cell:";

/**
 * The standings of a cell that has a session to read a line: one the
 * node lists with none, or as out of reach, takes nothing.
 */
const READS = new Set(["needs-you", "stuck", "moving", "quiet", "dormant"]);

/** What a pi window's title opens with, which says nothing of its work. */
const TITLE_OPENS = /^π\s*[-·]\s*/u;

/**
 * What each cell with a session is for, by address, from the node's
 * answer to a list of its cells; none where it gave no answer.
 */
export function cellsIn(answer: string | undefined): Map<string, string> {
	const cells = new Map<string, string>();
	if (answer === undefined) return cells;
	let listed: unknown;
	try {
		listed = JSON.parse(answer);
	} catch {
		// No list this reader knows: the node lists no cell.
		return cells;
	}
	const records = isRecord(listed) ? listed.records : undefined;
	if (!Array.isArray(records)) return cells;
	for (const record of records) {
		if (!isRecord(record)) continue;
		const { key, standing, title } = record;
		if (typeof key !== "string" || !key.startsWith(CELL)) continue;
		if (typeof standing !== "string" || !READS.has(standing)) continue;
		cells.set(
			key.slice(CELL.length),
			typeof title === "string" ? title.replace(TITLE_OPENS, "").trim() : "",
		);
	}
	return cells;
}

/** What follows `flag` in the words the program was run with, if it is there. */
function named(argv: readonly string[], flag: string): string | undefined {
	const at = argv.indexOf(flag);
	return (at < 0 ? undefined : argv[at + 1]) || undefined;
}

/** Where the program reads and writes, as its words name it. */
export interface Places {
	/** The void's folder. */
	readonly record: string;
	/** The mesh's folder of messages. */
	readonly messages: string;
	/** The quests' folder. */
	readonly quests: string;
	/** The socket of the node whose cells count as live, if one is known. */
	readonly node: string | undefined;
}

/**
 * Where the program reads and writes: what its words name, and for
 * each they leave out, what a session on this machine would use. The
 * void's folder is `void` under the state folder, and the node is a
 * room's worker socket where there is one, else the home realm's.
 */
export function placesOf(
	argv: readonly string[],
	env: NodeJS.ProcessEnv = process.env,
): Places {
	const state =
		env.XDG_STATE_HOME?.trim() || join(homedir(), ".local", "state");
	return {
		record: named(argv, "--record") ?? join(state, "void"),
		messages:
			named(argv, "--messages") ?? join(stateDir("mesh-workflow"), "messages"),
		quests: named(argv, "--quests") ?? questsDir(),
		node: named(argv, "--node") ?? workerSocket(env) ?? homeNodeSocket(env),
	};
}

/** The door over these places, with the node's cells read by `cells`. */
export function doorAt(
	places: Places,
	transport: Transport,
	cells: () => Promise<Map<string, string>>,
	env: NodeJS.ProcessEnv = process.env,
): Door {
	let listed: Promise<Map<string, string>> | undefined;
	const once = (): Promise<Map<string, string>> => {
		listed ??= cells();
		return listed;
	};
	return {
		dir: places.record,
		machine: thisMachine(env),
		now: () => Date.now(),
		mint: () => mintedAt(Date.now()),
		claim: async (line) => {
			const live = await once();
			return claimOf(line, {
				quests: openQuests(places.quests),
				sendersOf: (needles) => sendersIn(places.messages, needles),
				filesOf: (pull) => filesOf(pull, promptly),
				relays: RELAYS,
				listed: (address) => live.get(address),
			});
		},
		title: async (address) => (await once()).get(address),
		send: (sending) => {
			const message = transport.send({
				from: sending.from,
				to: [homeOf(sending.to)],
				intent: "question",
				text: sending.text,
				...senderIdentity(),
				...(sending.re === undefined ? {} : { re: sending.re }),
				...(sending.supersedes === undefined
					? {}
					: { supersedes: sending.supersedes }),
			});
			return { id: message.id, short: shortId(message) };
		},
		whole: (short) => transport.ids().find((id) => shortId({ id }) === short),
	};
}

/** Asks a host for a pull request's files, giving up while he still waits. */
function promptly(command: string, args: readonly string[]): string {
	return execFileSync(command, args, {
		encoding: "utf8",
		timeout: FILES_PATIENCE_MS,
		stdio: ["ignore", "pipe", "ignore"],
	});
}

/** The ask standard input holds, or nothing where it is no JSON. */
function askIn(text: string): unknown {
	try {
		return JSON.parse(text);
	} catch {
		// Not an ask: the door says so in its own words.
		return undefined;
	}
}

if (import.meta.main) {
	const places = placesOf(process.argv.slice(2));
	const door = doorAt(places, folderTransport(places.messages), async () =>
		cellsIn(
			await listAt(
				places.node,
				"cell",
				["title", "standing"],
				CELLS_PATIENCE_MS,
			),
		),
	);
	let answer: Answer;
	try {
		answer = await asked(askIn(readFileSync(0, "utf8")), door);
	} catch (thrown) {
		answer = {
			error: {
				code: "failed",
				message: `The void's program failed on this line: ${thrown instanceof Error ? thrown.message : String(thrown)}. The words are still on the line; press Return again, and if it fails the same way, say so to a session.`,
			},
		};
	}
	process.stdout.write(`${JSON.stringify(answer)}\n`);
}
