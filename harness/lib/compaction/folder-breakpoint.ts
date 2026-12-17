/**
 * A cache marker kept where a session's standing text stops being
 * every session's: just before the folder it works in.
 *
 * pi sends the standing text as one block and marks its end. The
 * folder a session works in is said about three quarters of the way
 * through it, so two sessions in two folders send two blocks that
 * differ, and Anthropic reads a cached prefix only whole blocks at a
 * time. Every session begun in a folder of its own, as each cell on a
 * cloud machine is, so wrote the whole standing text to the cache
 * again at its start though three quarters of it was the text every
 * other session on the machine had sent: 20,558 tokens written where
 * about 15,000 could be read, counted on real starts on 17 December
 * 2026.
 *
 * So the block is sent as two, cut where the folder's element opens,
 * and the first is marked as the second is. No word moves: the two
 * blocks say together, letter for letter, what the one said. A
 * request is left as it is where it is not Anthropic's shape, where
 * its standing text marks nothing (caching is off), where that text
 * names no folder, and where it has no room for one more marker: a
 * session's first request has room, which is the one that reads what
 * another session wrote, and its later ones, which mark where the
 * last ended, read what it wrote itself.
 *
 * Anthropic reads the cache by the words and not by where a block
 * ends, so a session begun before this reads what it wrote as one
 * block once it sends two. Measured on 17 December 2026 with one
 * request of 4,397 tokens to one model: a second start in another
 * folder read 1,310 and wrote 3,087 as pi sends it, and read 4,255 and
 * wrote 142 cut; then a folder begun as one block and sent cut, and
 * one begun cut and sent as one block, each read all 4,397 and wrote
 * none.
 */

import { isRecord } from "../internal/record.ts";
import { MOST_MARKERS, markersIn } from "./last-end.ts";

/** How pi opens the element that names a session's folder, after the section before it. */
const FOLDER_OPENS = "\n\n<cwd>\n";

/** How pi closes that element, on the line after the folder's own. */
const FOLDER_CLOSES = "</cwd>";

/**
 * Where in `text` the folder's element begins, after the section
 * before it: the last such place, since the sections before it quote
 * what a person wrote and those after it are the package's own.
 */
function folderAt(text: string): number | undefined {
	const at = text.lastIndexOf(FOLDER_OPENS);
	if (at <= 0) return undefined;
	const lineEnds = text.indexOf("\n", at + FOLDER_OPENS.length);
	if (lineEnds < 0 || !text.startsWith(FOLDER_CLOSES, lineEnds + 1)) {
		return undefined;
	}
	return at;
}

/**
 * `payload` with its standing text cut in two before the session's
 * folder and both parts marked, or nothing where the request is left
 * as it is.
 */
export function withFolderBreakpoint(
	payload: unknown,
): Record<string, unknown> | undefined {
	if (!isRecord(payload) || !Array.isArray(payload.system)) return undefined;
	const system: unknown[] = payload.system;
	const last = system.at(-1);
	if (!isRecord(last) || last.type !== "text") return undefined;
	if (typeof last.text !== "string" || last.cache_control === undefined) {
		return undefined;
	}
	const at = folderAt(last.text);
	if (at === undefined || markersIn(payload) >= MOST_MARKERS) return undefined;
	return {
		...payload,
		system: [
			...system.slice(0, -1),
			{ ...last, text: last.text.slice(0, at) },
			{ ...last, text: last.text.slice(at) },
		],
	};
}
