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
 * names no folder, where it has no room for one more marker, and
 * where it holds an answer already: a session's first request is the
 * one that reads what another session wrote, and its later ones read
 * what it wrote itself.
 *
 * A later request with room is one that marks no last end: the first
 * after a start that kept none, as a session parked past the hour
 * wakes to. Cut, it is the one request of the session's that sends
 * two blocks where those around it send one, and it read the standing
 * text and nothing of the conversation, which was written again: on
 * 17 December 2026 a wake read 57,640 tokens and wrote 156,545 where
 * the request after it, sent as one block, read 215,503. Tried on a
 * session of three answers on 18 December: its first request after a
 * start that kept no last end read 29,468 and wrote 308 cut, and sent
 * as one block read 29,711 and wrote 88, with a marker at its last
 * end and without. Why is read from the counts and not said by
 * Anthropic: pi asks it to drop thinking that no longer binds to what
 * leads it rather than refuse the request, and each cut request was
 * shorter by about the thinking made under one block.
 *
 * So the cut is a session's first request's alone, and that costs two
 * things. A session begun on a conversation it was handed, which
 * holds answers at its first request, writes its standing text whole.
 * And by the same counts the first answer's thinking, made under two
 * blocks, is dropped from the second request on.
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

/** Whether `messages` holds an answer, so the request is not a session's first. */
function answered(messages: unknown): boolean {
	if (!Array.isArray(messages)) return false;
	return messages.some((one) => isRecord(one) && one.role === "assistant");
}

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
	if (answered(payload.messages)) return undefined;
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
