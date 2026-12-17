/**
 * `pi-carry brings FOLDER`: whether a session's own carry would bring
 * the checkout it was started in, for whatever moves idle sessions
 * off a machine to ask before it orders a carry.
 *
 * That program reads nothing of a session's folder itself: which
 * folders a carry takes is this harness's to say, and a rule kept in
 * two places drifts. So it asks here, of one folder, and reads the
 * exit: 0 where the carry would bring the checkout it lies in whole,
 * or leaves nothing of it behind since it holds nothing of its own, 1
 * where it would not,
 * what an asking that is wrong gets, and {@link BRINGS_UNREAD} where
 * it couldn't be read; one line on stdout says which and why, and for
 * a folder that couldn't be read the why goes to stderr. Any exit but
 * 0 means the session stays. A checkout whose git settings a fenced
 * command can write is asked nothing here, since this runs as the
 * person with no session's fence to read it in: it answers
 * {@link BRINGS_BY_FENCE}, saying that the session's own carry reads
 * it inside its fence and brings it or is refused for it then, and
 * that a session with no fence goes without it. That is no 0, since
 * 0 never means work left behind: whoever asks keeps the session,
 * unless it knows its sessions run fenced. What it reads, and what
 * it never starts or writes, is start-folder.ts's.
 *
 * It is asked of a folder alone, with no session named, so it can't
 * see a tree the session holds by a record: asked of one, it says no
 * carry takes it by its folder, which is so, though the carry takes
 * it by its record. A checkout elsewhere that a record of the work
 * tool's names, as one a carry's arrival made in the person's own,
 * goes whole by that record where the session or its hypha holds
 * it, each file never added with it, however old. So of such a
 * checkout holding any, the line says that and not that they go as
 * a tree of the session's own: whoever lets a session leave on the
 * word that its carry leaves an older file reads a line it doesn't
 * know, and keeps it. And it answers for the carry of a session a pi
 * runs, which is that session's own: one no pi runs goes with its
 * hypha's rest (rest.ts), by the work tool's records alone, and takes
 * nothing of the folder it was started in yet, so each line says
 * which carry it speaks of.
 */

import { homedir } from "node:os";
import { isAbsolute } from "node:path";
import type { Exec } from "../../core/exec/index.ts";
import { codesShown, oneLine } from "../../mesh/one-line.ts";
import { cutTreeDir, recordedTrees } from "../work-records.ts";
import { folderAt } from "./held-once.ts";
import { ASKED_WRONGLY, BRINGS_BY_FENCE, BRINGS_UNREAD } from "./help.ts";
import {
	addedSaid,
	linkedSaid,
	type StartFolder,
	type StartPlaces,
	startFolderRead,
	startReads,
} from "./start-folder.ts";

/** How `pi-carry brings` is asked. */
const HOW =
	"Say one folder, named whole, and nothing else: pi-carry brings <folder>.";

/** Prints `line`, answering once its reader took it: what is printed and not yet taken is lost at an exit. */
function printed(line: string): Promise<void> {
	return new Promise((resolve) => {
		process.stdout.write(`${line}\n`, () => resolve());
	});
}

/** Whether a record of the work tool's among `trees` names a tree that holds `folder`. */
export function recordHolds(
	trees: readonly { readonly path: string }[],
	folder: string,
): boolean {
	const real = folderAt(folder);
	return trees.some((tree) => {
		const top = folderAt(tree.path);
		return real === top || real.startsWith(`${top}/`);
	});
}

/**
 * The line that says what a carry would do with `folder`, read as
 * `read`; `recorded` where a record of the work tool's names a tree
 * that holds it.
 */
export function bringsSaid(
	folder: string,
	read: StartFolder,
	recorded = false,
): string {
	const shown = codesShown(folder);
	const own = `The carry of a session a pi runs, started in ${shown},`;
	if (read.kind === "brought") {
		const go =
			recorded && read.added > 0
				? "go whole by the work tool's record of it where that session or its hypha holds one, each file never added with them, and else as a tree of that session's own"
				: "go as a tree of that session's own";
		return oneLine(
			`${own} brings its checkout, ${codesShown(read.folder)}, whole: its branch, its commits no remote has and its changes${addedSaid(read.added)} ${go}, and the checkout stays here as it is${linkedSaid(read.linked)}.`,
		);
	}
	if (read.kind === "fenced") {
		return oneLine(
			`${own} reads its checkout, ${codesShown(read.folder)}, inside that session's fence, since a sandboxed command can write its git settings, and brings it whole or is refused for it by what that read says: no git was started in it here, so this says neither. A session whose commands run in no fence goes without it, and is told so.`,
		);
	}
	if (read.kind === "clean") {
		return oneLine(`${own} leaves nothing of it behind. ${read.why}`);
	}
	return oneLine(
		read.kind === "apart"
			? `No carry brings ${shown} by its folder. ${read.why}`
			: `${own} would not bring it, and is refused for it. ${read.why}`,
	);
}

/**
 * What `pi-carry brings` exits with, asked by `positionals` and the
 * flags `values`, having printed its one line; `places`, `exec` and
 * the trees `records` gives are this machine's unless a test names
 * others.
 */
export async function bringsAnswered(
	positionals: readonly string[],
	values: Readonly<Record<string, string | undefined>>,
	places: StartPlaces = {
		home: homedir(),
		trees: cutTreeDir(),
	},
	exec: Exec = startReads(),
	records: () => readonly { readonly path: string }[] = recordedTrees,
): Promise<number> {
	const folder = positionals[1];
	const more = Object.values(values).some((word) => word !== undefined);
	if (
		positionals.length !== 2 ||
		more ||
		folder === undefined ||
		!isAbsolute(folder)
	) {
		await printed(JSON.stringify({ kind: "failed", why: HOW }));
		return ASKED_WRONGLY;
	}
	const read = await startFolderRead(exec, folder, places);
	if (read.kind === "unread") {
		process.stderr.write(
			`pi-carry: ${codesShown(folder)} wasn't read: ${oneLine(read.why)}\n`,
		);
		return BRINGS_UNREAD;
	}
	// Read only for a checkout with files never added, the one line a
	// record changes.
	const recorded =
		read.kind === "brought" && read.added > 0 && recordHolds(records(), folder);
	await printed(bringsSaid(folder, read, recorded));
	if (read.kind === "fenced") return BRINGS_BY_FENCE;
	return read.kind === "apart" || read.kind === "refused" ? 1 : 0;
}

/** Answers `pi-carry brings` as it was asked ({@link bringsAnswered}), and exits with what that gives. */
export async function bringsAsked(
	positionals: readonly string[],
	values: Readonly<Record<string, string | undefined>>,
): Promise<never> {
	let code = BRINGS_UNREAD;
	try {
		code = await bringsAnswered(positionals, values);
	} catch (error) {
		// Node would exit 1, which reads as a carry that would not bring it.
		process.stderr.write(`pi-carry: ${String(error)}\n`);
	}
	process.exit(code);
}
