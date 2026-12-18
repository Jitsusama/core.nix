/**
 * The carries from this machine that a hypha's end would leave with
 * no way to be settled.
 *
 * A session carried away leaves its trees on the machine it left
 * until a settle lets them go (settle.ts). A settle reads what the
 * carry left from the done file in the hypha's scratch, under
 * `handover/<this machine>/`, and holds each tree against the patch
 * and the bundle beside it. A hypha's sealing removes its scratch
 * (extensions/quest-workflow/verbs/scratch-removal.ts), the done
 * file with it: sealed on the machine left before that settle was
 * asked, every settle after it found no done file, and the trees
 * stood for good with nothing left that knew them a carry's.
 *
 * So a sealing asks here first, and leaves the scratch standing
 * while a carry is owed a settle. One is owed where all of these
 * hold, each read from this machine's own files:
 *
 * - Its done file lies in a handover folder this machine's own name
 *   is on, names the session its file is named for, and bears a
 *   stamp. One an older harness wrote bears none, so nothing is kept
 *   of its settles to say one ended, and a tree it names that the
 *   person works in would hold the scratch for good: it is owed
 *   nothing here, and its scratch goes as it did.
 * - No settle of the whole carry ended, by what this machine keeps
 *   of its settles in its own state (left-kept.ts), where no fenced
 *   command of the hypha writes. The record beside the done file
 *   says the same and is not asked: such a command can write it.
 * - A tree it names still stands here, as a folder and no link.
 * - The session doesn't run here again: one that does came back,
 *   and its trees are in use, not left.
 *
 * A sealing doesn't settle them itself. That the session landed is
 * for a settle's asker to know (settle.ts), and all a sealing could
 * read of it is the word home in the scratch, which a fenced command
 * can write: it would let trees go on a word no settle is asked on.
 *
 * What a fenced command writes here costs only disk: a done file it
 * makes up keeps a scratch that would have gone, and one it takes
 * away lets the scratch go as it went before.
 */

import { lstatSync, readdirSync } from "node:fs";
import { homedir } from "node:os";
import { isAbsolute } from "node:path";
import { count } from "../../ui/count.ts";
import { type NamesHere, namesHere } from "../machine/machine.ts";
import { sessionRegistryDir } from "../quest/sessions/loaded.ts";
import { doneNames, handoverOf, underHome } from "./handover.ts";
import { runsAgain } from "./quest-here.ts";
import { carriedHere } from "./settle-recorded.ts";

/** One session carried from this machine whose carry is owed a settle. */
export interface Unsettled {
	readonly session: string;
	/** How many of the trees its carry left still stand here. */
	readonly trees: number;
}

/** Which hypha's carries are asked after, and what a test names of the machine. */
export interface UnsettledAsked {
	/** Where hyphae's scratch folders lie. */
	readonly workspaces: string;
	readonly hypha: string;
	/** The home a done file's paths are within. */
	readonly home?: string;
	/** The names this machine reads for itself. */
	readonly names?: NamesHere;
	/** Where what the asks of a carry said is kept. */
	readonly state?: string;
	/** Whether a pi on this machine runs a session again. */
	readonly runs?: (session: string) => boolean;
}

/** The names of the done files in `dir`, or none where it is no folder. */
function doneIn(dir: string): string[] {
	try {
		// A link where the folder would be leads where a fenced command
		// pointed it, to the done files of another hypha perhaps.
		if (!lstatSync(dir).isDirectory()) return [];
		return doneNames(readdirSync(dir));
	} catch {
		// No such folder, or one that won't list: no carry is read there.
		return [];
	}
}

/** Whether a tree a done file names at `path` stands under `home`, as a folder and no link. */
function stands(path: string, home: string): boolean {
	const at = underHome(path, home);
	if (!isAbsolute(at)) return false;
	return lstatSync(at, { throwIfNoEntry: false })?.isDirectory() === true;
}

/**
 * The sessions carried from this machine under `asked.hypha` whose
 * carries are owed a settle, by their ids in order. None where the
 * hypha has no handover of this machine's.
 */
export function leftUnsettled(asked: UnsettledAsked): Unsettled[] {
	const { workspaces, hypha } = asked;
	const names = asked.names ?? namesHere();
	const home = asked.home ?? homedir();
	const runs =
		asked.runs ??
		((session: string) => runsAgain(sessionRegistryDir(), session));
	// The name its node recorded, or with none recorded both it may go
	// by, as a settle finds its done file (settle-here.ts).
	const own =
		names.record === undefined
			? [names.kept ?? names.hostname, names.hostname]
			: [names.record];
	const sessions = new Set(
		own.flatMap((name) => doneIn(handoverOf(workspaces, hypha, name))),
	);
	const owed: Unsettled[] = [];
	for (const session of [...sessions].sort()) {
		const carried = carriedHere({ ...asked, session }, names);
		if (carried === undefined) continue;
		const { done, kept } = carried;
		if (done.session !== session || typeof done.at !== "string") continue;
		if (kept?.settled?.some(({ kind }) => kind === "settled")) continue;
		const trees = done.trees.filter(({ path }) => stands(path, home)).length;
		if (trees === 0 || runs(session)) continue;
		owed.push({ session, trees });
	}
	return owed;
}

/**
 * What a sealing says of the carries in `owed` it keeps `hypha`'s
 * scratch for, after it says the folder stays: the trees this machine
 * holds, whose they are, and the settle that lets them go. Nothing
 * where none is owed.
 */
export function unsettledSaid(
	hypha: string,
	owed: readonly Unsettled[],
): string | undefined {
	const [first] = owed;
	if (first === undefined) return undefined;
	const trees = owed.reduce((sum, one) => sum + one.trees, 0);
	const held = `this machine still holds ${count(trees, "tree")} that session ${first.session}`;
	const settle = `\`pi-carry settle ${hypha} --session ${first.session}\``;
	const more = owed.length - 1;
	if (more === 0) {
		return `${held} left as a carry took it to another machine, and the record a settle lets them go by lies in that folder. ${settle} lets them go once that session runs where it was carried to.`;
	}
	return `${held} and ${count(more, "more session")} left as carries took them to other machines, and the records a settle lets them go by lie in that folder. ${settle} lets that session's go once it runs where it was carried to, and the same asked of each other session lets its own go.`;
}
