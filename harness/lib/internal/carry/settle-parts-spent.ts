/**
 * Letting go of this machine's own parts of a scratch that left in
 * parts, once the node of the machine its session landed on counted,
 * outside the fence, that what each part holds stands there.
 *
 * The files of such a scratch go on the landing's word, held against
 * these parts (settle-scratch-parts.ts), and the parts stay: that
 * word is one a fenced command of the hypha can write, and the parts
 * are then this machine's last copy. What lets a part go is another
 * thing, which no fenced command writes: the landing's node runs
 * `pi-carry counts` there in no fence (counts-here.ts) and hands
 * what it said beside the arrival, as `counted`, by its own road.
 * That is read here at the top of what was handed and never from
 * inside the arrival, which is the session's word.
 *
 * A part goes only where the count handed of it is the count this
 * machine makes of its own part's headers, the part summed first
 * against its done file (scratch-part-counted.ts): every entry it
 * holds then stands on the landing as the kind it was, a file with
 * the bytes it had. Each part is judged alone, so one whose file the
 * session wrote over there stays and the rest go. As with the
 * scratch's entries, the first asking on a machine that would let a
 * part go names it and takes none, by a mark of its own: a machine
 * that let entries go before this could take a part hasn't yet
 * named one. Each part is written in the machine's record before it
 * goes, and it goes only where it is still the file that was
 * summed, in a folder held through no link.
 *
 * No part goes in an asking that began to take an entry of the
 * scratch and didn't finish: what is left of that entry goes on the
 * parts.
 *
 * What it doesn't close: a file renamed onto a part's name, inside
 * the folder held, between the last look at the part and its
 * removal goes in the part's place; it is a file of the scratch's
 * own parts folder and no other's. Where a system names no open
 * file, as a Mac does, the folder is held by its name and looked at
 * again before a part goes, and a link put there after that look
 * isn't seen.
 *
 * What it doesn't do: let go of the entries that stay for another
 * reason once the parts are gone, as one a process held open at the
 * asking. Nothing here holds them against a copy then, so they stay
 * until their hypha ends. Nor does it show that a file's bytes on
 * the landing are the part's: the count is of sizes.
 */

import { existsSync, lstatSync, mkdirSync, unlinkSync } from "node:fs";
import { join } from "node:path";
import { isRecord } from "../record.ts";
import { writeWhole } from "../write-whole.ts";
import { carryOf } from "./arrival-holds.ts";
import type { Handover } from "./handover.ts";
import { heldFolder, NOT_HELD } from "./held-folder.ts";
import { messageOf } from "./message.ts";
import { BULK } from "./scratch-goes.ts";
import { type Counted, countedIn, sameCount } from "./scratch-part-counted.ts";
import { partsFolderOf } from "./scratch-parts.ts";
import { type OwnPart, standsAsRead } from "./settle-scratch-parts.ts";

/** Why the first asking on a machine takes none. */
const FIRST =
	"No settle on this machine had named a part that would go, so this one names it and takes none. The same asking made again takes it.";

/** Why no part goes beside an entry whose removal didn't finish. */
const WAITS =
	"An entry of the scratch began to go in this asking and didn't finish, and what is left of it goes on this part, so the part stays until it has.";

/** What marks, in a machine's state folder, that an asking there named a part. */
const partsListedMark = (state: string): string =>
	join(state, ".left-parts-listed");

/** One line said of a part. */
export interface PartLine {
	readonly kind: "part";
	/** The part, whole. */
	readonly path: string;
	/** `listed`: it would go, and the machine had named none before it. */
	readonly did: "let go" | "listed" | "stays";
	readonly bytes?: number;
	readonly why?: string;
}

/** One asking's parts, and what it was handed of them. */
export interface Spent {
	/** The scratch, as the disk names it. */
	readonly top: string;
	/** The name this machine's carries lie under. */
	readonly here: string;
	/** The machine the session landed on. */
	readonly on: string;
	readonly own: readonly OwnPart[];
	/** What that machine's node counted of them, as handed. */
	readonly counted: Counted;
	/** Whether an asking before this one named a part that would go. */
	readonly listed: boolean;
	/** Whether an entry's removal began in this asking and didn't finish. */
	readonly kept: boolean;
	/**
	 * Says a line and writes it in the machine's record, or writes
	 * there what isn't said; answers whether it was written.
	 */
	readonly said: (line: PartLine | object) => boolean;
}

/**
 * What the node of the machine landed on counted of the parts of
 * the carry `done`, as `handed` says it at its top: nothing where
 * it says none, one that reads as none, or another carry's.
 */
export function countedFor(
	handed: unknown,
	done: Handover,
): Counted | undefined {
	const counted = isRecord(handed) ? countedIn(handed.counted) : undefined;
	const carry = carryOf(done.at);
	return carry !== undefined && counted?.carry === carry ? counted : undefined;
}

/** Why the part `own` stays, or nothing where what was counted lets it go. */
function staysBy(spent: Spent, own: OwnPart): string | undefined {
	const { on, counted, kept } = spent;
	const there = counted.parts.find(({ file }) => file === own.part.file);
	if (there === undefined) {
		return `${on}'s node counted nothing of this part where the session landed, so nothing made outside the fence says what it holds stands there.`;
	}
	if (!sameCount(there, own.counted)) {
		return `${on}'s node counted ${there.entries} of the ${own.counted.entries} entries this part holds standing where the session landed, or another size or kind of one, so this machine may hold the only copy of what differs.`;
	}
	return kept ? WAITS : undefined;
}

/** Lets the one part `own` go, or says why it stays. */
function shedOne(spent: Spent, own: OwnPart): PartLine["did"] {
	const { top, here, on, said } = spent;
	const { file, bytes } = own.part;
	const path = join(top, BULK, here, file);
	const line = { kind: "part", path } as const;
	const stays = (why: string): PartLine["did"] => {
		said({ ...line, did: "stays", why });
		return "stays";
	};
	const kept = staysBy(spent, own);
	if (kept !== undefined) return stays(kept);
	if (!spent.listed) {
		said({ ...line, did: "listed", bytes, why: FIRST });
		return "listed";
	}
	const dir = partsFolderOf(top, here);
	const folder = heldFolder(dir);
	if (folder === undefined) return stays(`${dir} ${NOT_HELD}.`);
	try {
		const at = join(folder.at, file);
		const stands = lstatSync(at);
		if (!stands.isFile() || !standsAsRead(own.stood, stands)) {
			return stays(
				"It is no longer the file that was summed, so what it holds now isn't known.",
			);
		}
		// Held by its name alone, the folder may have come to lead elsewhere.
		if (folder.byName && folder.lies() !== dir) {
			return stays(`${dir} ${NOT_HELD}.`);
		}
		const rests = { on, counted: own.counted };
		if (!said({ path, did: "going", bytes, rests })) {
			return stays(
				"It couldn't be written down in this machine's record before it goes, so it stays.",
			);
		}
		unlinkSync(at);
	} catch (error) {
		return stays(
			`It couldn't be taken away: ${messageOf(error).replaceAll(folder.at, () => dir)}`,
		);
	} finally {
		folder.close();
	}
	said({ ...line, did: "let go", bytes });
	return "let go";
}

/**
 * Lets go of each of this machine's own parts that `spent.counted`
 * counts as it counts itself, or says why one stays; answers what
 * became of each, in their order.
 */
export function shedSpent(spent: Spent): PartLine["did"][] {
	return spent.own.map((own) => shedOne(spent, own));
}

/** One asking's parts as its letting-go of the scratch's entries left them. */
export interface PartsAsked extends Omit<Spent, "own" | "counted" | "listed"> {
	/** This machine's own parts, where the scratch left in parts and they read. */
	readonly own: readonly OwnPart[] | undefined;
	/** What was handed counted of them, where it was (see {@link countedFor}). */
	readonly counted: Counted | undefined;
	/** This machine's state folder for settles, where its mark lies. */
	readonly state: string;
	readonly now: () => number;
}

/**
 * Judges this machine's own parts once an asking is through the
 * scratch's entries: nothing where the scratch left in no parts or
 * nothing was handed counted of them; else each part goes, is named
 * as one that would, or stays with why ({@link shedSpent}). The
 * first asking on a machine that names one writes the mark that
 * lets the next take it.
 */
export function shedParts(asked: PartsAsked): void {
	const { own, counted, state, now } = asked;
	if (own === undefined || counted === undefined) return;
	const mark = partsListedMark(state);
	const became = shedSpent({
		...asked,
		own,
		counted,
		listed: existsSync(mark),
	});
	if (became.includes("listed")) {
		mkdirSync(state, { recursive: true });
		writeWhole(mark, `${new Date(now()).toISOString()}\n`);
	}
}
