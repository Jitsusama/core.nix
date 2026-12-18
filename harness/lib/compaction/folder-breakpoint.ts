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
 * where it holds an answer already, unless its session's first
 * request went cut: a session's first request is the one that reads
 * what another session wrote, and its later ones read what it wrote
 * itself.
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
 * So a request that holds an answer is cut only for a session whose
 * first request went cut, and that session's every turn is. Its first
 * answer was made under two blocks, and sent under one from its
 * second request on it lost that answer's thinking: on 18 December
 * 2026 Anthropic answered a new session's second and third requests
 * with `thinking_dropped` at the first answer for
 * `prefix_binding_mismatch`, and the second request, 28,447 tokens as
 * one block, was 28,506 cut, the thinking bound again. The binding
 * reads where the blocks end and not which are marked: cut with the
 * first part unmarked bound as well, and cut 1,000 characters earlier
 * did not. So a later request's first part goes unmarked. The request
 * reads what the session's own first wrote, at the second part's
 * marker, and a later request has pi's three markers and the last
 * end's already: a fifth is refused whole.
 *
 * A session says its first request went cut in its own log, once, as
 * it goes (`BORN_CUT_ENTRY`), which a restart, a park, a carry to
 * another machine, a compaction and a rolled log all keep. One with
 * no such word that holds answers made them under one block, as every
 * session begun before 18 December 2026 did from its second request
 * on, and is never cut: cutting it would drop all its thinking once.
 * That costs one thing still: a session begun on a conversation it
 * was handed, which holds answers at its first request, writes its
 * standing text whole.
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
import {
	type BranchReader,
	foldedBranch,
	type LinkedEntry,
} from "../internal/session/branch-walk.ts";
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

/** The custom entry a session writes in its log when its first request goes cut. */
export const BORN_CUT_ENTRY = "compaction-standing-text-cut";

/** A session entry, as far as the word that its first request went cut reads one. */
type CutEntry = LinkedEntry & {
	readonly type?: unknown;
	readonly customType?: unknown;
};

/**
 * Folded as the branch grows (`branch-walk.ts` says why): it is asked
 * before every turn's request, and the entry lies by the branch's root.
 */
const saidCut = foldedBranch<boolean, CutEntry>({
	start: () => false,
	step: (said, entry) =>
		said || (entry.type === "custom" && entry.customType === BORN_CUT_ENTRY),
});

/**
 * Whether `session`'s branch says, at its leaf now, that its first
 * request went cut. A branch that leads away from the entry holds no
 * answer made under the cut, and says no.
 */
export function bornCut(session: BranchReader<CutEntry>): boolean {
	return saidCut(session);
}

/**
 * `payload` with its standing text cut in two before the session's
 * folder and both parts marked, or nothing where the request is left
 * as it is: one that holds an answer, or has no room for the marker.
 */
export function withFolderBreakpoint(
	payload: unknown,
): Record<string, unknown> | undefined {
	return cutBeforeFolder(payload, false);
}

/**
 * `payload`, a turn's request of a session whose first went cut, with
 * its standing text cut in two as that one's was, or nothing where it
 * is left as it is. The first part is marked only on a request that
 * holds no answer and has room for the marker.
 */
export function withBornCut(
	payload: unknown,
): Record<string, unknown> | undefined {
	return cutBeforeFolder(payload, true);
}

/** `payload` cut before the folder, for a session whose first went cut (`born`) or any other. */
function cutBeforeFolder(
	payload: unknown,
	born: boolean,
): Record<string, unknown> | undefined {
	if (!isRecord(payload) || !Array.isArray(payload.system)) return undefined;
	const system: unknown[] = payload.system;
	const last = system.at(-1);
	if (!isRecord(last) || last.type !== "text") return undefined;
	if (typeof last.text !== "string" || last.cache_control === undefined) {
		return undefined;
	}
	const first = !answered(payload.messages);
	if (!first && !born) return undefined;
	const at = folderAt(last.text);
	if (at === undefined) return undefined;
	const room = markersIn(payload) < MOST_MARKERS;
	if (!room && !born) return undefined;
	const { cache_control: _marker, ...unmarked } = last;
	const before = first && room ? last : unmarked;
	return {
		...payload,
		system: [
			...system.slice(0, -1),
			{ ...before, text: last.text.slice(0, at) },
			{ ...last, text: last.text.slice(at) },
		],
	};
}
