/**
 * What a worker machine's launcher says of itself, read as it is asked.
 *
 * A launcher tells a session what it does on a start made again: that
 * it keeps a conversation across one, where such a start begins, which
 * tree its cut takes. It said each only as a variable on the pi it
 * started, read once as the process began. So a launcher laid anew
 * under a running session was never read: the session judged by what
 * was said as it began, and one begun before a word was said stayed on
 * the code it ran until a hand started it again.
 *
 * So the machine lays its launcher's words in a file, at a path fixed
 * here, and they are read from it at each judgement. A fixed path is
 * read by a session begun before the file was laid; one named by a
 * variable would not be.
 *
 * The file is plain text, a word a line. A line is read with the
 * blanks around it dropped; an empty one and one opening `#` are
 * skipped. A word alone on its line is said, and a word not there is
 * not: `keeps-sessions=1` is no word and says nothing. A line that is
 * no word known here is skipped, so a later launcher may say more to
 * an older harness.
 *
 * Where the file stands it alone is read, for every word: a launcher
 * laid since may have taken a word back, and the variable still says
 * what the older one said. Where nothing is at the path the variables
 * are read, as before, so a session on a machine that lays no file
 * works as it did. Something there that can't be read (a folder, a
 * link that leads nowhere, more than a few lines, no permission) says
 * nothing: less, never more, since each word lets a session quit for
 * a start, and a quit nothing follows is not undone.
 *
 * Not seen: a file changed between two words read in one judgement,
 * which the machine avoids by laying it whole.
 */

import {
	closeSync,
	constants,
	fstatSync,
	lstatSync,
	openSync,
	readSync,
} from "node:fs";
import { isGone } from "../files/errno.ts";

/** Where a machine lays what its launcher says. */
export const LAUNCHER_SAYS = "/etc/pi-launcher/says";

/** The most such a file holds: four words and what is said of them. */
const MOST_BYTES = 4096;

/** Opened to read without waiting on whatever lies there. */
const AT_ONCE = constants.O_RDONLY | constants.O_NONBLOCK;

/** One thing a launcher says of itself. */
export interface LauncherWord {
	/** The word as the file holds it, alone on a line. */
	readonly laid: string;
	/** The variable set to `1` that said it as a session began. */
	readonly began: string;
}

/**
 * Where a launcher's words are read from now: the file it lays, the
 * variables a session began with where none is laid, or nowhere,
 * where something is laid that can't be read.
 */
export type ReadFrom = "file" | "began" | "nowhere";

/** The path the tests read instead, where they set one. */
let fileForTests: string | undefined;

/**
 * Read the launcher's words from `file` rather than the machine's own
 * path, or from that path again where none is given. For the tests:
 * a worker machine that runs them lays the real file.
 */
export function useLauncherFileForTests(file: string | undefined): void {
	fileForTests = file;
}

/** The file a launcher's words are read from. */
export function launcherFile(): string {
	return fileForTests ?? LAUNCHER_SAYS;
}

/**
 * The words `file` holds; nothing where no file stands, and `null`
 * where something stands there that can't be read.
 */
function wordsLaid(file: string): ReadonlySet<string> | null | undefined {
	try {
		// The link itself: one that leads nowhere is still something laid.
		lstatSync(file);
	} catch (error) {
		return isGone(error) ? undefined : null;
	}
	let opened: number | undefined;
	try {
		opened = openSync(file, AT_ONCE);
		const found = fstatSync(opened);
		if (!found.isFile() || found.size > MOST_BYTES) return null;
		const held = Buffer.alloc(MOST_BYTES + 1);
		const read = readSync(opened, held, 0, held.length, 0);
		if (read > MOST_BYTES) return null;
		const lines = held.toString("utf8", 0, read).split("\n");
		return new Set(
			lines
				.map((line) => line.trim())
				.filter((line) => line !== "" && !line.startsWith("#")),
		);
	} catch {
		// Whatever kept it from being read, nothing was read.
		return null;
	} finally {
		if (opened !== undefined) closeSync(opened);
	}
}

/**
 * Whether this machine's launcher says `word` now: in the file it lays
 * at `file`, or where none is laid, as `env` began with.
 */
export function launcherSays(
	word: LauncherWord,
	env: NodeJS.ProcessEnv = process.env,
	file: string = launcherFile(),
): boolean {
	const laid = wordsLaid(file);
	if (laid === undefined) return env[word.began] === "1";
	return laid?.has(word.laid) === true;
}

/** Where this machine's launcher's words are read from now. */
export function launcherReadFrom(file: string = launcherFile()): ReadFrom {
	const laid = wordsLaid(file);
	if (laid === undefined) return "began";
	return laid === null ? "nowhere" : "file";
}
