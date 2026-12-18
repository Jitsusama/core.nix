/**
 * Taking away the folder a spawn made for a session on a cloud room,
 * once that session's work there has ended.
 *
 * A spawn makes each session it starts on a room a folder of its own
 * under the room's trees, and until 17 December 2026 nothing took one
 * away: 135 of them held 568 GiB across 30 machines that day, 76 with
 * no living session and nothing written in a week. The person's rule
 * is that the tool that makes a tree takes it away when its work
 * ends, a sweep being only the backstop. So the folder goes at its
 * session's end for good, its hypha's end or its own mesh_end
 * (`../session/ended-for-good.ts`), and at the settle of a carry that
 * took the session to another machine (`../carry/settle.ts`).
 *
 * Only the folder a spawn made for that session goes: right in the
 * room's trees, named by the session's own id (`lane.ts`), a real
 * folder of this account's that no link leads to. Anything else is
 * left without a word, as it is none of this rule's.
 *
 * It goes only once what is only there is captured
 * (`lane-capture.ts`) and the capture is kept in the hypha's record,
 * where the hypha's other machines read it, as text an attachment
 * may be, read back (`lane-kept.ts`); and never where a living session
 * stands in it or the work tool's record says another session holds
 * a tree in it. A session parked there stands there: a park is no
 * end. Who stands is asked before the capture and again after it,
 * since a capture takes a while. Whatever keeps the folder is said
 * with why in the hypha's Journey, and the line that says it goes,
 * written before it does, says where the capture is and how it comes
 * back.
 *
 * The machine's sweep takes the folders of sessions that ended before
 * this rule ran on their machine, by the same going
 * (`extensions/quest-workflow/sessions/lanes-swept.ts`). It has the folder
 * moved aside whole first, into a folder no fenced command writes, so
 * nothing comes to stand in it while it is captured: the capture is
 * made from there, and whatever keeps the folder puts it back whole
 * under its name. It asks again at each pass, so it says a stay in
 * its own list and the Journey takes only the line that a folder
 * goes.
 *
 * A folder that holds more than a capture keeps would be refused the
 * same at every pass. Where its caller names a place for such
 * folders, as the sweep does, it is set aside there whole with a
 * note in place of staying, said in the Journey with how it comes
 * back, and goes by that note alone (`lane-aside.ts`). A capture
 * that fails any other way keeps the folder as before.
 *
 * Known wrong: a session that comes to stand in the folder between
 * the second asking and the removal finds it gone, its files in the
 * capture; a folder kept at a session's end is not asked after again
 * by that end, and waits for the machine's sweep; a removal cut short
 * leaves what it didn't reach under the folder's name, or where it
 * was moved aside to, said in the Journey; and a folder moved aside
 * that can't be put back, since something came to lie at its name,
 * stays where it was moved to, said with where.
 */

import {
	existsSync,
	lstatSync,
	mkdirSync,
	mkdtempSync,
	realpathSync,
	renameSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { basename, dirname, join, sep } from "node:path";
import type { Exec } from "../../core/exec/index.ts";
import { oneLine } from "../../mesh/one-line.ts";
import { messageOf } from "../carry/message.ts";
import { removeNamedIn, tidyTree } from "../files/remove-tree.ts";
import { appendJourneyByPath } from "../quest/documents/append-journey.ts";
import { giveTheGroupItsRead } from "../quest/group-read.ts";
import { asideUndone, setAside } from "./lane-aside.ts";
import {
	CAPTURE_NOTE,
	captureLane,
	LANE_BOUNDS,
	type LaneBounds,
	type LaneCapture,
} from "./lane-capture.ts";
import { keepInRecord } from "./lane-kept.ts";

/** A tree the work tool's record names, and the sessions it names as holding it. */
export interface HeldTree {
	readonly path: string;
	readonly sessions: readonly string[];
}

/** What taking a session's lane needs. */
export interface LaneGoing {
	/** Runs git, on a room with each repository's own settings put aside. */
	readonly exec: Exec;
	/** The folder the session began in. */
	readonly folder: string;
	/** The session whose work there has ended. */
	readonly session: string;
	/** The room's folder of trees, or nothing on a machine that is no room. */
	readonly trees: string | undefined;
	/** Whether a folder is the one a spawn names for the session. */
	readonly made: (folder: string) => boolean;
	/** Where this machine keeps the hypha's record, or nothing where it keeps none. */
	readonly record: string | undefined;
	/** How the session's work there ended, as a line says it. */
	readonly ended: string;
	/** This machine, as a line names it. */
	readonly machine: string;
	/** Why something living stands in the folder, or nothing where nobody does. */
	readonly standsIn: (folder: string) => Promise<string | undefined>;
	/** The trees the work tool's record names on this machine. */
	readonly held: () => readonly HeldTree[];
	/** Writes a line in the Journey of the hypha whose record is given; the hypha's own unless said. */
	readonly journal?: (record: string, line: string) => boolean;
	/** Removes the one name from the folder of trees; this machine's removal unless said. */
	readonly remove?: (trees: string, name: string) => void;
	/**
	 * A folder on the trees' own disk that no fenced command writes,
	 * into which the folder is moved whole before its capture; captured
	 * where it stands unless given.
	 */
	readonly aside?: string;
	/**
	 * Where a folder that holds more than a capture keeps is set aside
	 * whole with its note, and what the note and the Journey say of it;
	 * left out, such a folder stays as any other a capture fails.
	 */
	readonly overAside?: OverAside;
	/** That a stay is its caller's to say, so the Journey takes none. */
	readonly staysUnsaid?: true;
	readonly now?: () => Date;
	readonly bounds?: Partial<LaneBounds>;
}

/** What a caller says of the folders it has set aside for holding more than a capture keeps. */
export interface OverAside {
	/** The folder, on the trees' own disk, that no fenced command writes. */
	readonly place: string;
	/** When such a folder goes, as a line ends "It goes whole". */
	readonly goes: string;
	/** How a living session asks for the folder of this name back, in a sentence. */
	readonly back: (name: string) => string;
	/** The bytes it holds as its caller counted them, and whether it holds more. */
	readonly bytes?: number;
	readonly more?: boolean;
}

/** What came of a session's lane. */
export type LaneWent =
	/** It began in no folder a spawn made for it: nothing was looked at. */
	| { readonly kind: "none" }
	/** The folder stays, with why, and whether the Journey took that. */
	| { readonly kind: "stays"; readonly why: string; readonly said: boolean }
	/** The folder is gone, and its capture lies here. */
	| { readonly kind: "went"; readonly capture: string }
	/** The folder holds more than a capture keeps, and lies whole at `at` with its note. */
	| {
			readonly kind: "aside";
			readonly why: string;
			readonly at: string;
			readonly note: string;
	  };

/**
 * The name of the lane a spawn made for the session, where the folder
 * it began in is one: right in the room's trees, named for it, and a
 * real folder of this account's at that very path.
 */
function laneOf(going: LaneGoing): string | undefined {
	const { folder, trees } = going;
	if (trees === undefined || dirname(folder) !== trees) return undefined;
	if (!going.made(folder)) return undefined;
	try {
		const at = lstatSync(folder);
		if (!at.isDirectory()) return undefined;
		if (process.getuid !== undefined && at.uid !== process.getuid()) {
			return undefined;
		}
		return realpathSync(folder) === folder ? basename(folder) : undefined;
	} catch {
		// Gone, or not to be looked at: no folder of this session's to take.
		return undefined;
	}
}

/** `path` as the disk has it, or as it is written where it can't be asked. */
function onDisk(path: string): string {
	try {
		return realpathSync(path);
	} catch {
		// Gone or out of reach: compared as written.
		return path;
	}
}

/** Why another session's tree keeps the folder, or nothing where none lies in it. */
function heldByAnother(going: LaneGoing): string | undefined {
	const { folder, session } = going;
	for (const tree of going.held()) {
		const path = onDisk(tree.path);
		if (path !== folder && !path.startsWith(folder + sep)) continue;
		const other = tree.sessions.find((one) => one !== session);
		if (other !== undefined) {
			return `the work tool's record says session ${other} holds the tree at ${tree.path}, which lies in it; once that tree is released, the machine's sweep takes the folder`;
		}
	}
	return undefined;
}

/** The first folder of `wanted`'s name, or that name and a number, that nothing lies at. */
function freeAt(wanted: string): string {
	if (!existsSync(wanted)) return wanted;
	for (let n = 2; ; n += 1) {
		if (!existsSync(`${wanted}.${n}`)) return `${wanted}.${n}`;
	}
}

/** Who stands in the folder at `path`, a reading that fails standing for somebody. */
async function standing(
	going: LaneGoing,
	path: string = going.folder,
): Promise<string | undefined> {
	try {
		return await going.standsIn(path);
	} catch (error) {
		return `this machine couldn't say who stands in it (${oneLine(messageOf(error))})`;
	}
}

/** What the line that the folder goes says of what its capture holds. */
function heldSaid({ files, clones }: LaneCapture): string {
	const loose = files.length === 1 ? "1 file" : `${files.length} files`;
	const repos =
		clones.length === 1
			? "1 repository its"
			: `each of ${clones.length} repositories its`;
	return `${loose} that lay outside .tmp and outside any repository, and of ${repos} uncommitted changes and the commits no remote holds`;
}

/**
 * Captures the lane, which lies at `from`, and keeps the capture at
 * `into`, in the hypha's record, for its group to read as the rest of
 * the record is; answers what it holds, or why nothing is kept. It is
 * written first to a folder of this run's own, which goes either way.
 */
async function capturedInto(
	going: LaneGoing,
	from: string,
	into: string,
): Promise<LaneCapture | { readonly why: string; readonly over?: true }> {
	const bounds = { ...LANE_BOUNDS, ...going.bounds };
	let stage: string | undefined;
	try {
		stage = mkdtempSync(join(tmpdir(), "lane-capture-"));
		const raw = join(stage, "raw");
		const captured = await captureLane({
			exec: going.exec,
			folder: from,
			into: raw,
			session: going.session,
			at: (going.now ?? (() => new Date()))(),
			bounds,
		});
		if (!captured.ok) return captured;
		const kept = keepInRecord(captured.capture, raw, into, bounds.record);
		if (!kept.ok) return kept;
		giveTheGroupItsRead(dirname(dirname(into)));
		return captured.capture;
	} catch (error) {
		tidyTree(into);
		return {
			why: `its capture couldn't be kept (${oneLine(messageOf(error))})`,
		};
	} finally {
		if (stage !== undefined) tidyTree(stage);
	}
}

/**
 * Moves the lane `name` whole into the folder its going names for
 * that, and answers where it lies now: where it stood, where none is
 * named. Why it couldn't be moved otherwise, the folder then standing
 * where it was. What was moved is looked at again where it lies: a
 * link put in the folder's place between the look at it and the move
 * is put back, since a capture and a removal would follow it.
 */
function movedAside(
	going: LaneGoing,
	name: string,
): { readonly at: string } | { readonly why: string } {
	const { aside, folder } = going;
	if (aside === undefined) return { at: folder };
	const at = join(aside, name);
	try {
		mkdirSync(aside, { recursive: true });
		if (existsSync(at)) {
			return {
				why: `something lies already at ${at}, where it is moved aside`,
			};
		}
		renameSync(folder, at);
		if (!lstatSync(at).isDirectory()) {
			const unput = putBack(folder, at);
			return {
				why:
					unput ??
					`what stood at ${folder} when it was moved aside was no real folder, and it was put back`,
			};
		}
		return { at };
	} catch (error) {
		return {
			why: `it couldn't be moved aside to ${at} (${oneLine(messageOf(error))})`,
		};
	}
}

/**
 * Puts a lane moved aside to `at` back whole under its name, and
 * answers nothing; or, where it can't be, what a line says of that.
 * Nothing lies at its name unless something was made there since, and
 * a rename onto that would hide it, so then it stays aside.
 */
function putBack(folder: string, at: string): string | undefined {
	if (at === folder) return undefined;
	try {
		if (existsSync(folder)) throw new Error("something lies at its name now");
		renameSync(at, folder);
		return undefined;
	} catch (error) {
		return `it was moved aside to ${at} and couldn't be put back (${oneLine(messageOf(error))}), so it stays there whole`;
	}
}

/**
 * Takes the folder a spawn made for `going.session`, once what is only
 * there is captured in its hypha's record; answers what came of it.
 * It never throws: what fails keeps the folder, and says why.
 */
export async function laneGoes(going: LaneGoing): Promise<LaneWent> {
	const name = laneOf(going);
	const { folder, session, record, machine, trees } = going;
	if (name === undefined || trees === undefined) return { kind: "none" };
	if (record === undefined || !existsSync(join(record, "README.md"))) {
		return {
			kind: "stays",
			why: "this machine keeps no record of a hypha to keep its capture in",
			said: false,
		};
	}
	const journal = going.journal ?? appendJourneyByPath;
	const says = (line: string): boolean => {
		try {
			return journal(record, line);
		} catch {
			// A Journey that can't be written took nothing.
			return false;
		}
	};
	const stays = (why: string): LaneWent => ({
		kind: "stays",
		why,
		said:
			going.staysUnsaid !== true &&
			says(
				`The folder ${folder} on ${machine}, which a spawn made for session ${session}, stays there though that session's work has ended (${going.ended}): ${why}. Nothing of it was taken.`,
			),
	});
	const held = heldByAnother(going);
	if (held !== undefined) return stays(held);
	const stood = await standing(going);
	if (stood !== undefined) return stays(stood);
	const moved = movedAside(going, name);
	if ("why" in moved) return stays(moved.why);
	const from = moved.at;
	/** The folder stays, put back under its name where it was moved aside. */
	const staysBack = (why: string): LaneWent => {
		const unput = putBack(folder, from);
		return stays(unput === undefined ? why : `${why}; ${unput}`);
	};
	const into = freeAt(join(record, "attachments", "lanes", name));
	const captured = await capturedInto(going, from, into);
	/** Who came to stand in it, or to hold a tree in it, since it was first asked. */
	const stoodSince = async (): Promise<string | undefined> =>
		heldByAnother(going) ??
		(await standing(going)) ??
		(from === folder ? undefined : await standing(going, from));
	if ("why" in captured) {
		const over = going.overAside;
		if (captured.over !== true || over === undefined) {
			return staysBack(captured.why);
		}
		const stoodNow = await stoodSince();
		if (stoodNow !== undefined) return staysBack(stoodNow);
		const at = (going.now ?? (() => new Date()))().toISOString();
		const set = setAside(from, over.place, name, {
			stood: folder,
			machine,
			session,
			whose: going.ended,
			record,
			why: captured.why,
			movedAt: at,
			quietSince: at,
			...(over.bytes === undefined ? {} : { bytes: over.bytes }),
			...(over.more === true ? { more: true } : {}),
			back: over.back(name),
		});
		if ("why" in set) return staysBack(`${captured.why}; and ${set.why}`);
		const said = says(
			`A spawn made the folder ${folder} on ${machine} for session ${session}, whose work there has ended (${going.ended}). Nothing of it is captured in this record, since ${captured.why}: it is moved aside whole to ${set.at}, on the same disk, with a note beside it at ${set.note} of where it stood and whose it was. It goes whole ${over.goes}. ${over.back(name)}`,
		);
		if (said) return { kind: "aside", why: captured.why, ...set };
		const unput = asideUndone(set.at, set.note, folder);
		const why =
			"its hypha's Journey didn't take the line that it is moved aside";
		return {
			kind: "stays",
			why: unput === undefined ? why : `${why}; ${unput}`,
			said: false,
		};
	}
	const since = await stoodSince();
	if (since !== undefined) {
		tidyTree(into);
		return staysBack(since);
	}
	const first = from === folder ? "" : `, moved aside whole to ${from} first`;
	const goes = says(
		`A spawn made the folder ${folder} on ${machine} for session ${session}, whose work there has ended (${going.ended}), so the folder is taken${first}. What was only in it is kept in this hypha's attachments/lanes/${basename(into)}/, as ${CAPTURE_NOTE} there names it: ${heldSaid(captured)}. Each file of it is kept there as it was where it is text, and as base64 in parts where not, which the note names in order. It comes back by decoding those, copying its files/ into a folder and, for each repository, cloning its origin, fetching its bundle and applying its patch, as the note says step by step. What lay in .tmp outside a repository, and what git ignores, went with the folder.`,
	);
	if (!goes) {
		tidyTree(into);
		const unput = putBack(folder, from);
		const why = "its hypha's Journey didn't take the line that it goes";
		return {
			kind: "stays",
			why: unput === undefined ? why : `${why}; ${unput}`,
			said: false,
		};
	}
	try {
		(going.remove ?? removeHere)(dirname(from), name);
	} catch (error) {
		const why = `it didn't go whole (${oneLine(messageOf(error))})`;
		const left = from === folder ? "under its name" : `at ${from}`;
		return {
			kind: "stays",
			why,
			said: says(
				`The folder ${folder} on ${machine} was being taken and ${why}: what is left of it stays ${left}, and what was only in it is in the capture the line before this names.`,
			),
		};
	}
	return { kind: "went", capture: into };
}

/** Removes `name` from `trees`, what a build left read-only included. */
function removeHere(trees: string, name: string): void {
	removeNamedIn(trees, name, undefined, { evenReadOnly: true });
}
