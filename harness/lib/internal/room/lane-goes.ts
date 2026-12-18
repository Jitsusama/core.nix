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
 * Known wrong: a session that comes to stand in the folder between
 * the second asking and the removal finds it gone, its files in the
 * capture; a folder kept is not asked after again, and waits for the
 * machine's sweep; and a removal cut short leaves what it didn't
 * reach under the folder's name, said in the Journey.
 */

import { existsSync, lstatSync, mkdtempSync, realpathSync } from "node:fs";
import { tmpdir } from "node:os";
import { basename, dirname, join, sep } from "node:path";
import type { Exec } from "../../core/exec/index.ts";
import { oneLine } from "../../mesh/one-line.ts";
import { messageOf } from "../carry/message.ts";
import { removeNamedIn, tidyTree } from "../files/remove-tree.ts";
import { appendJourneyByPath } from "../quest/documents/append-journey.ts";
import { giveTheGroupItsRead } from "../quest/group-read.ts";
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
	readonly now?: () => Date;
	readonly bounds?: Partial<LaneBounds>;
}

/** What came of a session's lane. */
export type LaneWent =
	/** It began in no folder a spawn made for it: nothing was looked at. */
	| { readonly kind: "none" }
	/** The folder stays, with why, and whether the Journey took that. */
	| { readonly kind: "stays"; readonly why: string; readonly said: boolean }
	/** The folder is gone, and its capture lies here. */
	| { readonly kind: "went"; readonly capture: string };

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

/** Who stands in the folder, a reading that fails standing for somebody. */
async function standing(going: LaneGoing): Promise<string | undefined> {
	try {
		return await going.standsIn(going.folder);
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
 * Captures the lane and keeps the capture at `into`, in the hypha's
 * record, for its group to read as the rest of the record is; answers
 * what it holds, or why nothing is kept. It is written first to a
 * folder of this run's own, which goes either way.
 */
async function capturedInto(
	going: LaneGoing,
	into: string,
): Promise<LaneCapture | { readonly why: string }> {
	const bounds = { ...LANE_BOUNDS, ...going.bounds };
	let stage: string | undefined;
	try {
		stage = mkdtempSync(join(tmpdir(), "lane-capture-"));
		const raw = join(stage, "raw");
		const captured = await captureLane({
			exec: going.exec,
			folder: going.folder,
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
		said: says(
			`The folder ${folder} on ${machine}, which a spawn made for session ${session}, stays there though that session's work has ended (${going.ended}): ${why}. Nothing of it was taken.`,
		),
	});
	const held = heldByAnother(going);
	if (held !== undefined) return stays(held);
	const stood = await standing(going);
	if (stood !== undefined) return stays(stood);
	const into = freeAt(join(record, "attachments", "lanes", name));
	const captured = await capturedInto(going, into);
	if ("why" in captured) return stays(captured.why);
	const since = heldByAnother(going) ?? (await standing(going));
	if (since !== undefined) {
		tidyTree(into);
		return stays(since);
	}
	const goes = says(
		`A spawn made the folder ${folder} on ${machine} for session ${session}, whose work there has ended (${going.ended}), so the folder is taken. What was only in it is kept in this hypha's attachments/lanes/${basename(into)}/, as ${CAPTURE_NOTE} there names it: ${heldSaid(captured)}. Each file of it is kept there as it was where it is text, and as base64 in parts where not, which the note names in order. It comes back by decoding those, copying its files/ into a folder and, for each repository, cloning its origin, fetching its bundle and applying its patch, as the note says step by step. What lay in .tmp outside a repository, and what git ignores, went with the folder.`,
	);
	if (!goes) {
		tidyTree(into);
		return {
			kind: "stays",
			why: "its hypha's Journey didn't take the line that it goes",
			said: false,
		};
	}
	try {
		(going.remove ?? removeHere)(trees, name);
	} catch (error) {
		const why = `it didn't go whole (${oneLine(messageOf(error))})`;
		return {
			kind: "stays",
			why,
			said: says(
				`The folder ${folder} on ${machine} was being taken and ${why}: what is left of it stays under its name, and what was only in it is in the capture the line before this names.`,
			),
		};
	}
	return { kind: "went", capture: into };
}

/** Removes `name` from `trees`, what a build left read-only included. */
function removeHere(trees: string, name: string): void {
	removeNamedIn(trees, name, undefined, { evenReadOnly: true });
}
