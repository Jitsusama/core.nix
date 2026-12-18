/**
 * A hand of its own for each tree a carry leaving a cloud room
 * packs: a process that packs one tree and says what came of it.
 *
 * Trees are packed beside one another (trees-packed.ts), yet every
 * git of every tree was started from the one thread of the process
 * that carries, and on a room each git has the tree's own settings
 * read before it, by a git that thread waits for (room-git.ts).
 * Twenty trees of 24,000 files took 5.6 to 7.3 seconds to leave, of
 * which the thread spent four starting some 800 gits and one walking
 * paths, while the gits themselves were short and 48 cores stood by.
 * In a session's own process that thread is the conversation's too.
 *
 * So each tree goes to a process of its own, `pi-carry packs-tree`,
 * which runs exactly what the carry ran for it, in the same order:
 * the settings read last before each git, the index listed for
 * repositories inside, a git that wasn't run making the tree not
 * whole. Only the thread changes. A hand is given the tree's path
 * and what the call it stands for was given, in a file only it
 * reads, and says one line. One that dies, says anything else or
 * takes longer than {@link HAND_SECONDS} reads as that tree refused,
 * never as carried, and stops no other tree.
 *
 * Only trees of the plain kind go to one: not the checkout a session
 * was started in, whose packing is told what a read of it found, and
 * not a snapshot the work tool pinned, which is weighed against its
 * owner's earlier carry. Those are packed by the carry itself, as
 * every tree is where fewer than four go (trees-packed.ts's
 * `HANDS_FROM`), since a hand takes half a second to start.
 */

import { mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { type Exec, spawnExec } from "../../core/exec/index.ts";
import { removeTree } from "../files/remove-tree.ts";
import { isRecord } from "../record.ts";
import { carryTreeAway, type TreeCarried } from "./carry-away.ts";
import { isHandedTree } from "./handover.ts";
import { ASKED_WRONGLY } from "./help.ts";
import { timed } from "./origin-view.ts";
import { ownSettingsAsideOnRoom, wholeOrNotRun } from "./room-git.ts";
import type { HandGiven, TreeHand } from "./trees-packed.ts";

/** How long a hand has to pack its tree, in seconds. */
const HAND_SECONDS = 600;

/** The most bytes read of what a hand was given. */
const GIVEN_BYTES = 64 * 1024;

/** pi-carry, beside this package's scripts, in the version this process loaded. */
const PI_CARRY_SCRIPT = fileURLToPath(
	new URL("../../../scripts/pi-carry.ts", import.meta.url),
);

/** `said` as what a hand says of the tree at `path`; nothing where it is anything else. */
function carriedIn(said: string, path: string): TreeCarried | undefined {
	let read: unknown;
	try {
		read = JSON.parse(said);
	} catch {
		// Not a hand's line.
		return undefined;
	}
	if (!isRecord(read) || read.path !== path) return undefined;
	if (read.kind === "carried") {
		return isHandedTree(read.tree)
			? { kind: "carried", path, tree: read.tree }
			: undefined;
	}
	if (read.kind !== "skipped" && read.kind !== "refused") return undefined;
	return typeof read.why === "string"
		? { kind: read.kind, path, why: read.why }
		: undefined;
}

/**
 * Hands that pack a tree each, started through `exec` by the `node`
 * and the pi-carry `script` this process runs, unless a test names
 * others.
 */
export function treeHands(
	exec: Exec,
	node: string = process.execPath,
	script: string = PI_CARRY_SCRIPT,
): TreeHand {
	return async (given) => {
		const no = (why: string): TreeCarried => ({
			kind: "refused",
			path: given.path,
			why: `${why} So nothing of it is carried, and it stays here.`,
		});
		// A folder of its own, so no other hand's file is read for this one.
		const folder = mkdtempSync(join(tmpdir(), "pi-carry-hand-"));
		try {
			const file = join(folder, "given.json");
			writeFileSync(file, JSON.stringify(given), { mode: 0o600 });
			const ran = await timed(HAND_SECONDS, () =>
				exec(node, [script, "packs-tree", file]),
			);
			if (ran.code !== 0) {
				return no(
					`The process that packed it ended ${ran.code}, or was stopped: ${ran.stderr.trim().slice(-400) || "it said nothing"}.`,
				);
			}
			return (
				carriedIn(ran.stdout.trim(), given.path) ??
				no("The process that packed it said nothing a packing says.")
			);
		} finally {
			removeTree(folder);
		}
	};
}

/** What the file at `file` gives a hand; nothing where it isn't one. */
function givenIn(file: string): HandGiven | undefined {
	let read: unknown;
	try {
		read = JSON.parse(readFileSync(file, "utf8").slice(0, GIVEN_BYTES));
	} catch {
		// No file, or none a carry wrote.
		return undefined;
	}
	if (!isRecord(read) || !isRecord(read.room)) return undefined;
	const { path, into, home, owner, room } = read;
	const { trees, store } = room;
	return typeof path === "string" &&
		typeof into === "string" &&
		typeof home === "string" &&
		typeof owner === "string" &&
		typeof trees === "string" &&
		(store === undefined || typeof store === "string")
		? {
				path,
				into,
				home,
				owner,
				room: { trees, ...(store === undefined ? {} : { store }) },
			}
		: undefined;
}

/**
 * Packs the tree `given` names as the carry itself does, through
 * `exec`: each git with the tree's own settings put aside, and the
 * tree refused where any wasn't run.
 */
export function packedAsGiven(
	exec: Exec,
	given: HandGiven,
): Promise<TreeCarried> {
	const { path, into, home, owner, room } = given;
	return wholeOrNotRun<TreeCarried>(
		ownSettingsAsideOnRoom(exec, room),
		(heard) =>
			carryTreeAway(heard, path, into, home, owner, undefined, room.store),
		(why) => ({ kind: "refused", path, why }),
	);
}

/**
 * Answers `pi-carry packs-tree FILE` and exits, where `positionals`
 * ask it; else nothing. It says one line, what came of the tree, and
 * ends 0; asked wrongly it ends 64, and 1 where the packing threw,
 * which its carry reads as the tree refused.
 */
export async function packsTreeAsked(
	positionals: readonly string[],
): Promise<void> {
	if (positionals[0] !== "packs-tree") return;
	const given =
		positionals[1] === undefined ? undefined : givenIn(positionals[1]);
	if (given === undefined || positionals.length !== 2) {
		process.stderr.write(
			"pi-carry: packs-tree takes the file its carry wrote for it.\n",
		);
		process.exit(ASKED_WRONGLY);
	}
	let code = 1;
	try {
		const packed = await packedAsGiven(spawnExec(), given);
		await new Promise<void>((done) =>
			process.stdout.write(`${JSON.stringify(packed)}\n`, () => done()),
		);
		code = 0;
	} catch (error) {
		process.stderr.write(`pi-carry: ${String(error)}\n`);
	}
	process.exit(code);
}
