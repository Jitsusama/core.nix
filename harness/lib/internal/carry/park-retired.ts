/**
 * Retiring, on the machine it left, the park of a session that was
 * packed where it lay parked (pack-parked.ts) and now stands where it
 * went: `pi-carry settle HYPHA --retire ID`.
 *
 * The pack removes nothing of the park, so that a carry that fails
 * leaves the session parked as it lay. Left for good, the marker
 * would go on saying the session is parked here, so a neighbour's
 * send would read it as parked on this machine and neighbours would
 * go on warming its cache carry, paid for, for a session that is
 * gone; nothing else clears a marker of this boot.
 *
 * Only a program run as the seat at a pi's own level writes the
 * park: a fenced command reads the harness's state and can't write
 * it, and a node's own account can't reach a seat's. So the node
 * starts this word as the parked hold's last program, once the
 * session stands where it went, and the hold ends with it. It names
 * its session by `--retire` and never `--session`, so no holder
 * reads it as a command that names a session to fall back to and
 * starts the pi of one that has left.
 *
 * It retires the marker the pack read and no other: the one whose
 * `parkedAt` is the done file's, and only a done file of this
 * session and this hypha is believed, since a fenced command writes
 * the handover. A node-held park names no wake of its own (its
 * marker's `wake` is empty), so the wake tells no later park from
 * this one, which is why park.ts's `clearParkedNaming` isn't what
 * clears it; the moment it parked does. The marker is judged twice
 * by that moment, as it stands and again once set aside, so a park
 * written between the two is put back, never over one standing, and
 * kept whole: the cache carry, the warms sent while it slept and its
 * timed wake's note go only once the marker set aside is known to be
 * the park that was packed, and the marker's file last. A retiring
 * cut short there leaves the marker aside for the next start's sweep
 * (park.ts's `recoverSetAside`), which puts it back.
 *
 * A fenced command of the session's hypha could still write a done
 * file that names the moment of a park standing here, and have that
 * park retired: it reaches the hypha's own session and nothing
 * else. A node that handed the moment it packed at as a word of its
 * own would close that; this word reads the file.
 *
 * It says one line, `retired`, or `kept` and why, and is safe run
 * twice: the second finds no such marker and says so. It exits 0
 * for retired, for a later park kept, and where no marker of this
 * boot stands. It exits 1 where a marker stands and nothing says
 * which park was packed, where this machine can't say which handover
 * is its own, and where the park was found and could be neither
 * retired nor rightly kept: each leaves a session reading as parked
 * here that may have left, which its node must hear. Never the codes
 * a holder parks or starts again on.
 */

import { randomUUID } from "node:crypto";
import {
	constants,
	copyFileSync,
	linkSync,
	readFileSync,
	renameSync,
	rmSync,
} from "node:fs";
import { flowFolder } from "../../mesh/own-flow.ts";
import { dropWill } from "../../mesh/own-wake.ts";
import {
	pendingWarmsDir,
	takePendingWarms,
	takeWarmingCarry,
	warmingCarryDir,
} from "../cache/warming-carry.ts";
import { type NamesHere, namesHere } from "../machine/machine.ts";
import { isId } from "../quest/creation/id.ts";
import { questWorkspacesRoot } from "../quest/workspace/workspace-root.ts";
import { isRecord } from "../record.ts";
import {
	type MarkerSaid,
	markerStandingAt,
	parkedPath,
	parkFolder,
} from "../session/park-marker.ts";
import { SESSION_ID } from "./asked-to-read.ts";
import { doneFileOf, readHandover } from "./handover.ts";
import { ASKED_WRONGLY } from "./help.ts";
import { messageOf } from "./message.ts";
import { handoverHere } from "./settle-here.ts";

/** What a retiring says of the park a carry left here. */
export interface ParkLine {
	readonly kind: "park";
	readonly session: string;
	/** Retired, or kept and why. */
	readonly did: "retired" | "kept";
	readonly why?: string;
}

/** This machine's folders a park is retired from. */
export interface RetiresFrom {
	/** Where park markers lie. */
	readonly park: string;
	/** Where cache carries lie. */
	readonly warming: string;
	/** Where the warms sent while a session was parked wait. */
	readonly pending: string;
	/** Where a session's timed wake is noted. */
	readonly flow: string;
	/** How the marker's file is looked at; park-marker.ts's own unless given. */
	readonly said?: MarkerSaid;
}

/** This machine's own folders. */
function retiresHere(): RetiresFrom {
	return {
		park: parkFolder(),
		warming: warmingCarryDir(),
		pending: pendingWarmsDir(),
		flow: flowFolder(),
	};
}

/**
 * When the park was made that `done` says `session` of `hypha`
 * lands with; nothing where it says none, or is another's: a fenced
 * command can write a file of a done file's name.
 */
function parkedAtOf(
	done: unknown,
	hypha: string,
	session: string,
): string | undefined {
	if (!isRecord(done) || done.landsParked !== true) return undefined;
	if (done.session !== session || done.quest !== hypha) return undefined;
	const { parked } = done;
	if (!isRecord(parked)) return undefined;
	return typeof parked.parkedAt === "string" ? parked.parkedAt : undefined;
}

/** Whether `error` is the system's, coded `code`. */
const coded = (error: unknown, code: string): boolean =>
	error instanceof Error && "code" in error && error.code === code;

/**
 * Puts the marker set aside at `aside` back at `path`, unless a
 * newer one stands there by now, which is that holder's word: by a
 * link, or a copy where the folder takes no link, neither of which
 * writes over a file. One that can't go back stays aside for the
 * next start's sweep, never removed, and the error is thrown.
 */
function putBack(aside: string, path: string): void {
	try {
		linkSync(aside, path);
	} catch (error) {
		// A newer one standing is left; else a folder that takes no link.
		if (!coded(error, "EEXIST")) {
			try {
				copyFileSync(aside, path, constants.COPYFILE_EXCL);
			} catch (copying) {
				if (!coded(copying, "EEXIST")) throw copying;
			}
		}
	}
	rmSync(aside, { force: true });
}

/**
 * Sets the marker at `path` aside where it is the park made at
 * `packed`, answering where it now lies, or nothing where it is no
 * such park's and stays. It is set aside under a name the next
 * start's sweep knows (park.ts's `recoverSetAside`) and read again
 * there: another park's is put back ({@link putBack}), and so is one
 * a fault of the moment kept from being read, whose error is thrown,
 * since nothing then says whose it is.
 */
function setAside(
	path: string,
	packed: string,
	self: number,
): string | undefined {
	const aside = `${path}.${self}.${randomUUID()}.clearing`;
	try {
		renameSync(path, aside);
	} catch (error) {
		// Gone since it was read: whoever took it holds what lay beside it.
		if (coded(error, "ENOENT")) return undefined;
		throw error;
	}
	let said: unknown;
	try {
		said = JSON.parse(readFileSync(aside, "utf8"));
	} catch (error) {
		putBack(aside, path);
		throw error;
	}
	if (isRecord(said) && said.parkedAt === packed) return aside;
	putBack(aside, path);
	return undefined;
}

/** What retiring a park came to: its line, and whether the word ends well. */
export interface ParkRetired {
	readonly line: ParkLine;
	/** False only where the park was found and could be neither retired nor rightly kept. */
	readonly well: boolean;
}

/** The park a retiring is asked to retire, and where it reads. */
export interface Retiring {
	readonly hypha: string;
	readonly session: string;
	/** The session's done file in this machine's handover, as read; none where none reads. */
	readonly done: unknown;
	readonly from: RetiresFrom;
	/** The asking process's id, which the marker it sets aside is named by. */
	readonly self: number;
}

/**
 * Retires what the session's pack left parked on this machine, as its
 * done file says it, and answers what it came to.
 */
export function parkRetired(retiring: Retiring): ParkRetired {
	const { hypha, session, from } = retiring;
	const kept = (why: string, well = true): ParkRetired => ({
		line: { kind: "park", session, did: "kept", why },
		well,
	});
	const packed = parkedAtOf(retiring.done, hypha, session);
	try {
		const path = parkedPath(session, from.park);
		// It throws where a fault of the moment kept the marker unread.
		const standing = markerStandingAt(path, undefined, from.said);
		if (standing === undefined) {
			return kept(
				packed === undefined
					? "no marker of this boot says it is parked here, so there is nothing to retire"
					: `no marker of this boot says it is parked here, so the park made at ${packed} is retired already or was never this boot's`,
			);
		}
		if (packed === undefined) {
			return kept(
				`a marker of this boot says it is parked here, and no done file of ${session} in ${hypha}'s handover says which park was packed, so it is kept and nothing retires it`,
				false,
			);
		}
		const again = `it parked here again after the park its carry took, made at ${packed}, and keeps that park`;
		if (standing.parkedAt !== packed) return kept(again);
		const aside = setAside(path, packed, retiring.self);
		if (aside === undefined) return kept(again);
		// Only now, with the marker in hand known to be the park packed.
		takeWarmingCarry(from.warming, session);
		takePendingWarms(from.pending, session);
		dropWill(from.flow, session);
		rmSync(aside, { force: true });
		return { line: { kind: "park", session, did: "retired" }, well: true };
	} catch (error) {
		return kept(
			`its park here couldn't be retired, so it still reads as parked on this machine: ${messageOf(error)}`,
			false,
		);
	}
}

/** What a settle was asked with that bears on a retiring. */
export interface RetireWords {
	readonly retire?: readonly string[] | undefined;
	readonly session?: string | undefined;
	readonly tree?: string | undefined;
	readonly landed?: string | boolean | undefined;
}

/** Where a retiring reads; this machine's own where a test names none. */
export interface RetiresAt {
	readonly workspaces: string;
	readonly names: NamesHere;
	readonly from: RetiresFrom;
	/** The asking process's id ({@link Retiring.self}). */
	readonly self: number;
}

const RETIRES = "pi-carry settle <hypha> --retire <id>";

/**
 * Answers `pi-carry settle HYPHA --retire ID`: the code to end with,
 * having said its one line, or nothing where `words` hold no
 * `--retire`, which leaves the form to whoever else reads it.
 */
export function retireAnswered(
	positionals: readonly string[],
	words: RetireWords,
	say: (line: ParkLine | { kind: "failed"; why: string }) => void,
	at: RetiresAt,
): number | undefined {
	const { retire } = words;
	if (retire === undefined) return undefined;
	const wrongly = (why: string): number => {
		say({ kind: "failed", why });
		return ASKED_WRONGLY;
	};
	const [form, hypha] = positionals;
	const session = retire[0];
	if (form !== "settle" || hypha === undefined || !isId(hypha)) {
		return wrongly(`Only a settle takes --retire: ${RETIRES}.`);
	}
	if (positionals.length > 2 || retire.length !== 1) {
		return wrongly(`Say one session to retire the park of: ${RETIRES}.`);
	}
	const { session: named, tree, landed } = words;
	if (named !== undefined || tree !== undefined || landed !== undefined) {
		return wrongly(
			`--retire names its session itself and takes no --session, --tree or --landed: ${RETIRES}.`,
		);
	}
	if (session === undefined || !SESSION_ID.test(session)) {
		return wrongly(`Say which session's park to retire: ${RETIRES}.`);
	}
	const found = handoverHere(at.workspaces, hypha, session, at.names);
	if ("untold" in found) {
		// Which handover is this machine's own isn't known, so nothing is judged.
		say({ kind: "failed", why: found.untold });
		return 1;
	}
	const retired = parkRetired({
		hypha,
		session,
		done: readHandover(doneFileOf(found.from, session)),
		from: at.from,
		self: at.self,
	});
	say(retired.line);
	return retired.well ? 0 : 1;
}

/** Answers `--retire` and exits, where `words` ask it; else nothing. */
export function retireAsked(
	positionals: readonly string[],
	words: RetireWords,
	self: number,
): void {
	const code = retireAnswered(
		positionals,
		words,
		(line) => process.stdout.write(`${JSON.stringify(line)}\n`),
		{
			workspaces: questWorkspacesRoot(),
			names: namesHere(),
			from: retiresHere(),
			self,
		},
	);
	if (code !== undefined) process.exit(code);
}
