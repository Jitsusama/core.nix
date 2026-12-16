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
 * 0 means the session stays. What it reads, and what it never starts
 * or writes, is start-folder.ts's.
 *
 * It is asked of a folder alone, with no session named, so it can't
 * see a tree the session holds by a record: asked of one, it says no
 * carry takes it by its folder, which is so, though the carry takes
 * it by its record. And it answers for the carry of a session a pi
 * runs, which is that session's own: one no pi runs goes with its
 * hypha's rest (rest.ts), by the work tool's records alone, and takes
 * nothing of the folder it was started in yet, so each line says
 * which carry it speaks of.
 */

import { homedir } from "node:os";
import { isAbsolute } from "node:path";
import type { Exec } from "../../core/exec/index.ts";
import { codesShown, oneLine } from "../../mesh/one-line.ts";
import { questWorkspacesRoot } from "../quest/workspace/workspace-root.ts";
import { cutTreeDir } from "../work-records.ts";
import { ASKED_WRONGLY, BRINGS_UNREAD } from "./help.ts";
import {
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

/** The line that says what a carry would do with `folder`, read as `read`. */
export function bringsSaid(folder: string, read: StartFolder): string {
	const shown = codesShown(folder);
	const own = `The carry of a session a pi runs, started in ${shown},`;
	if (read.kind === "brought") {
		return oneLine(
			`${own} brings its checkout, ${codesShown(read.folder)}, whole: its branch, its commits no remote has and its changes go as a tree of that session's own, and the checkout stays here as it is${linkedSaid(read.linked)}.`,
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
 * flags `values`, having printed its one line; `places` and `exec`
 * are this machine's unless a test names others.
 */
export async function bringsAnswered(
	positionals: readonly string[],
	values: Readonly<Record<string, string | undefined>>,
	places: StartPlaces = {
		home: homedir(),
		trees: cutTreeDir(),
		scratches: questWorkspacesRoot(),
	},
	exec: Exec = startReads(),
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
	await printed(bringsSaid(folder, read));
	return read.kind === "brought" || read.kind === "clean" ? 0 : 1;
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
