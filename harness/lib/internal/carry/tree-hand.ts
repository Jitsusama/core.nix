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
 * whole. A hand is given the tree's path and what the call it stands
 * for was given, as one word of its command line, and says one line.
 * The word is no file: a hand runs outside every fence, and the
 * temporary folder a file would lie in is one the session's fenced
 * commands write, so a file could be changed before its hand read
 * it. None of the five things it names is a secret.
 *
 * One that dies, says anything else or takes longer than
 * {@link HAND_SECONDS} reads as that tree refused, never as carried,
 * and stops no other tree; so does one whose line names files other
 * than those this carry names for that tree. A hand told to stop, as
 * its carry tells it at that clock or when its call is stopped,
 * stops the git it is running and takes away what it had made, as
 * the carry itself did; one killed outright leaves the copy of its
 * tree's index in the temporary folder, as a carry killed outright
 * always has.
 *
 * One thing a hand can't do is tell the room's node of a git it
 * refused for the tree's settings, which only a session's own
 * process can. So its line says it, and the carry tells the node.
 *
 * Only trees of the plain kind go to one: not the checkout a session
 * was started in, whose packing is told what a read of it found, and
 * not a snapshot the work tool pinned, which is weighed against its
 * owner's earlier carry. Those are packed by the carry itself, as
 * every tree is where fewer than four plain ones go (trees-packed.ts's
 * `HANDS_FROM`), since a hand takes a third of a second to start.
 *
 * That start is all compiling: a session's node (22) compiles each
 * file a hand loads at every start, and keeps none of it. So a hand
 * is started on the packing alone: pi-carry loads this file for
 * `packs-tree` and never its program (scripts/pi-carry.ts), and what
 * this file reaches is kept small (tree-away.ts, fence-kind.ts).
 * Loading the program a hand took 1.13 s to start and twenty at once
 * 1.6 s; so started, 0.31 s and 0.49 s (18 December 2026, a machine
 * of 48 cores at a load of 46).
 * tests/package/shipping/a-hand-loads-little.test.ts holds both.
 */

import { fileURLToPath } from "node:url";
import {
	type Exec,
	type ExecResult,
	spawnExec,
} from "../../core/exec/index.ts";
import { stoppedBySignals } from "../../core/exec/stopped-by-signals.ts";
import { codesShown, oneLine } from "../../mesh/one-line.ts";
import { countUnlike } from "../../mesh/worker-unlike.ts";
import { isRecord } from "../record.ts";
import { BRANCHES_BUNDLE } from "./branches-along.ts";
import { nameFor } from "./handed-name.ts";
import { isHandedTree, withinHome } from "./handover.ts";
import { ASKED_WRONGLY } from "./help.ts";
import { timed } from "./origin-view.ts";
import { ownSettingsAsideOnRoom, wholeOrNotRun } from "./room-git.ts";
import { carryTreeAway, type TreeCarried } from "./tree-away.ts";
import type { HandGiven, TreeHand } from "./trees-packed.ts";

/** How long a hand has to pack its tree, in seconds. */
const HAND_SECONDS = 600;

/**
 * How long a git a stopped hand was running has to end before the
 * hand kills it: half what its carry gives the hand itself, so the
 * git is gone before the hand is.
 */
const GIT_ENDS_MS = 1000;

/** The most of what a failed hand said last that its refusal repeats. */
const SAID_LAST = 400;

/** pi-carry, beside this package's scripts, in the version this process loaded. */
const PI_CARRY_SCRIPT = fileURLToPath(
	new URL("../../../scripts/pi-carry.ts", import.meta.url),
);

/** What a hand says of its tree, and whether a git of it was refused for the room's sake. */
interface Said {
	readonly carried: TreeCarried;
	readonly forRoom: boolean;
}

/** Whether `name` is absent or the one a carry gives, `own`. */
const absentOr = (name: unknown, own: string) =>
	name === undefined || name === own;

/**
 * `said` as what a hand says of the tree it was `given`; nothing
 * where it is anything else. A tree said carried is one named as
 * this carry names it: at its place within home, its bundle, patch
 * and other branches' bundle under the name its owner gives them.
 * Packed by the carry itself those names never left its memory.
 */
function saidIn(said: string, given: HandGiven): Said | undefined {
	let read: unknown;
	try {
		read = JSON.parse(said);
	} catch {
		// Not a hand's line.
		return undefined;
	}
	const { path, home, owner } = given;
	if (!isRecord(read) || read.path !== path) return undefined;
	if (read.kind === "carried") {
		const { tree } = read;
		const name = nameFor(path, owner);
		return isHandedTree(tree) &&
			tree.path === withinHome(path, home) &&
			absentOr(tree.bundle, `${name}.bundle`) &&
			absentOr(tree.patch, `${name}.patch`) &&
			absentOr(tree.others?.bundle, name + BRANCHES_BUNDLE)
			? { carried: { kind: "carried", path, tree }, forRoom: false }
			: undefined;
	}
	if (read.kind !== "skipped" && read.kind !== "refused") return undefined;
	return typeof read.why === "string"
		? {
				carried: { kind: read.kind, path, why: read.why },
				forRoom: read.kind === "refused" && read.forRoom === true,
			}
		: undefined;
}

/**
 * Hands that pack a tree each, started through `exec` by the `node`
 * and the pi-carry `script` this process runs, unless a test names
 * others. It never throws: a hand that can't be started is that
 * tree refused.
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
		let ran: ExecResult;
		try {
			ran = await timed(HAND_SECONDS, () =>
				exec(node, [script, "packs-tree", JSON.stringify(given)]),
			);
		} catch (error) {
			return no(
				`The process that packs it wasn't started: ${codesShown(oneLine(String(error))).slice(-SAID_LAST)}.`,
			);
		}
		// Its end is read before its line: one stopped after it wrote a
		// whole line still carried nothing its carry may count on.
		if (ran.code !== 0) {
			const last = codesShown(oneLine(ran.stderr)).slice(-SAID_LAST);
			return no(
				`The process that packed it ended ${ran.code}, or was stopped: ${last || "it said nothing"}.`,
			);
		}
		const said = saidIn(ran.stdout.trim(), given);
		if (said === undefined) {
			return no("The process that packed it said nothing a packing says.");
		}
		// Said here, in the session's own process, which has the node's ear.
		if (said.forRoom) countUnlike("harness:carry-git");
		return said.carried;
	};
}

/** What the word `said` gives a hand; nothing where it isn't one a carry wrote. */
function givenIn(said: string): HandGiven | undefined {
	let read: unknown;
	try {
		read = JSON.parse(said);
	} catch {
		// No word a carry wrote.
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
 * tree refused where any wasn't run, `forRoom` then saying so.
 */
export async function packedAsGiven(
	exec: Exec,
	given: HandGiven,
): Promise<TreeCarried & { readonly forRoom?: true }> {
	const { path, into, home, owner, room } = given;
	return wholeOrNotRun<TreeCarried & { readonly forRoom?: true }>(
		ownSettingsAsideOnRoom(exec, room),
		(heard) =>
			carryTreeAway(heard, path, into, home, owner, undefined, room.store),
		(why) => ({ kind: "refused", path, why, forRoom: true }),
	);
}

/**
 * Answers `pi-carry packs-tree GIVEN` and exits, where `positionals`
 * ask it; else nothing. It says one line, what came of the tree, and
 * ends 0; asked wrongly it ends 64, and 1 where the packing threw or
 * it was told to stop, which its carry reads as the tree refused.
 * Told to stop, it stops its git first and lets the packing take
 * away what it had made.
 */
export async function packsTreeAsked(
	positionals: readonly string[],
): Promise<void> {
	if (positionals[0] !== "packs-tree") return;
	const given =
		positionals[1] === undefined ? undefined : givenIn(positionals[1]);
	if (given === undefined || positionals.length !== 2) {
		process.stderr.write(
			"pi-carry: packs-tree takes the one word its carry wrote for it.\n",
		);
		process.exit(ASKED_WRONGLY);
	}
	// Each git runs in a group of its own, out of reach of the signal
	// its carry stops this hand with, so the stop is passed on.
	const signal = stoppedBySignals();
	let code = 1;
	try {
		const packed = await packedAsGiven(
			spawnExec({ signal, killGraceMs: GIT_ENDS_MS }),
			given,
		);
		if (!signal.aborted) {
			await new Promise<void>((done) =>
				process.stdout.write(`${JSON.stringify(packed)}\n`, () => done()),
			);
			code = 0;
		}
	} catch (error) {
		process.stderr.write(`pi-carry: ${String(error)}\n`);
	}
	process.exit(code);
}
