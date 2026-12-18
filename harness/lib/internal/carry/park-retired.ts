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
 * `parkedAt` is the done file's. A node-held park names no wake of
 * its own (its marker's `wake` is empty), so the wake tells no later
 * park from this one, which is why park.ts's `clearParkedNaming`
 * isn't what clears it; the moment it parked does. The marker is
 * judged twice by that moment, as it stands and again once set
 * aside, so a park written between the two is put back, never over
 * one standing, and kept. The cache carry, the warms sent while it
 * slept and its timed wake's note go first and the marker last, so a
 * retiring cut short is taken up again by the next.
 *
 * It says one line, `retired`, or `kept` and why, and is safe run
 * twice: the second finds no such marker and says so. It exits 0 for
 * either and 1 only where it found the park and could neither retire
 * nor rightly keep it, never the codes a holder parks or starts
 * again on.
 */

import { randomUUID } from "node:crypto";
import { linkSync, renameSync, rmSync } from "node:fs";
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
import { readParked } from "../session/park.ts";
import { markerIn, parkedPath, parkFolder } from "../session/park-marker.ts";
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

/** When the park `done` says its session lands with was made; nothing where it says none. */
function parkedAtOf(done: unknown): string | undefined {
	if (!isRecord(done) || done.landsParked !== true) return undefined;
	const { parked } = done;
	if (!isRecord(parked)) return undefined;
	return typeof parked.parkedAt === "string" ? parked.parkedAt : undefined;
}

/** Whether `error` is the system's, coded `code`. */
const coded = (error: unknown, code: string): boolean =>
	error instanceof Error && "code" in error && error.code === code;

/**
 * Takes away the marker at `path` where it is the park made at
 * `packed`, answering whether it went. It is set aside under a name
 * the next start's sweep knows (park.ts's `recoverSetAside`) and
 * read again there: another park's is linked back, unless a newer
 * one stands by then, which is that holder's word. One that can't be
 * linked back stays aside for that sweep, never removed, and the
 * link's error is thrown.
 */
function markerTaken(path: string, packed: string, self: number): boolean {
	const aside = `${path}.${self}.${randomUUID()}.clearing`;
	try {
		renameSync(path, aside);
	} catch (error) {
		// Gone since it was read, which is the aim.
		if (coded(error, "ENOENT")) return true;
		throw error;
	}
	if (markerIn(aside)?.parkedAt === packed) {
		rmSync(aside, { force: true });
		return true;
	}
	try {
		linkSync(aside, path);
	} catch (error) {
		if (!coded(error, "EEXIST")) throw error;
	}
	rmSync(aside, { force: true });
	return false;
}

/** What retiring a park came to: its line, and whether the word ends well. */
export interface ParkRetired {
	readonly line: ParkLine;
	/** False only where the park was found and could be neither retired nor rightly kept. */
	readonly well: boolean;
}

/**
 * Retires what `session`'s pack left parked on this machine, as its
 * done file `done` says it, and answers what it came to.
 */
export function parkRetired(
	session: string,
	done: unknown,
	from: RetiresFrom,
	self: number,
): ParkRetired {
	const kept = (why: string, well = true): ParkRetired => ({
		line: { kind: "park", session, did: "kept", why },
		well,
	});
	const packed = parkedAtOf(done);
	if (packed === undefined) {
		return kept(
			"no done file here says it was packed where it lay parked, so nothing of a park is this word's to retire",
		);
	}
	try {
		const standing = readParked(session, from.park);
		if (standing === undefined) {
			return kept(
				`no marker of this boot says it is parked here, so the park made at ${packed} is retired already or was never this boot's`,
			);
		}
		const again = `it parked here again after the park its carry took, made at ${packed}, and keeps that park`;
		if (standing.parkedAt !== packed) return kept(again);
		takeWarmingCarry(from.warming, session);
		takePendingWarms(from.pending, session);
		dropWill(from.flow, session);
		if (!markerTaken(parkedPath(session, from.park), packed, self))
			return kept(again);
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
	/** The asking process's id, which the marker it sets aside is named by. */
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
	const done =
		"untold" in found
			? undefined
			: readHandover(doneFileOf(found.from, session));
	const retired = parkRetired(session, done, at.from, at.self);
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
