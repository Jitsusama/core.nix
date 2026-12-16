/**
 * A hypha's long id as a new one is minted, and a text's mentions of
 * the ids that came before it moved to that.
 *
 * A record made before the tool was named hypha is `QEST-` and a day
 * and a tag; one made since is `HYPH-` and the same two. So the new id
 * of an old record is its old one with the prefix changed, which any
 * reader works out with no table, and its tag, the name a session
 * types, stays as it was. Joel, 16 December 2026: "we will want to
 * re-id our quests into the new vernacular, same with associated
 * documents as part of this".
 */

/** An id as it was minted before, wherever it stands in a text. */
const BEFORE = /\bQEST-(\d{8}-[0-9A-Z]{6})\b/gu;

/** A whole id as it was minted before. */
const WHOLE = /^QEST-(\d{8}-[0-9A-Z]{6})$/u;

/**
 * The id `id` is given: its own day and tag under the prefix a new
 * hypha is minted with, or nothing where `id` is no id minted before.
 */
export function newIdOf(id: string): string | undefined {
	const match = WHOLE.exec(id);
	return match ? `HYPH-${match[1]}` : undefined;
}

/** A text with its mentions moved, and how many there were. */
export interface Moved {
	text: string;
	mentions: number;
}

/**
 * `text` with each mention of an id in `moving` said as its new id.
 * An id not in `moving` is left as written, since its record keeps
 * its name and the mention must go on finding it.
 */
export function withMentionsMoved(
	text: string,
	moving: ReadonlySet<string>,
): Moved {
	let mentions = 0;
	const moved = text.replace(BEFORE, (old) => {
		if (!moving.has(old)) return old;
		mentions += 1;
		return newIdOf(old) ?? old;
	});
	return { text: moved, mentions };
}
