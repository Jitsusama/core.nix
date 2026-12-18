/**
 * What release says of a tree whose folder still stands once its
 * release has answered: left by a provider that answered as done, or
 * held by another removal, whose provider this release asked nothing.
 * Neither is said as «Released», which a session reads as disk given
 * back.
 */

import type { HeldTree } from "../../../lib/core/work/broker.ts";
import {
	type FolderStands,
	holdsAtTop,
} from "../../../lib/core/work/folder-stands.ts";
import { displayPath } from "../../../lib/ui/path.ts";
import { GLYPH } from "../render.ts";
import { type Answer, say } from "./shared.ts";

/**
 * The answer for a tree its provider answered as done and left
 * standing: a refusal, since the tree is held as it was, that carries
 * where the folder stands and which provider left it.
 */
export function leftStanding(found: HeldTree, left: FolderStands): Answer {
	const text = `${GLYPH.refused} ${found.identity.key} is not released: its provider, ${left.providerId}, answered the release as done, but its folder still stands at ${displayPath(left.path)}, ${holdsAtTop(left.path)}. Its record is kept, so it is still listed and still held here. Release it again; where its folder stands after that too, the fault is in that provider's release, so say this to whoever keeps the ${left.providerId} provider.`;
	return say(text, {
		error: text,
		ok: false,
		stands: left.path,
		provider: left.providerId,
		held: true,
	});
}

/**
 * The answer for a tree another removal held, so that only this
 * session's hold went and its folder stands until that removal ends.
 */
export function heldByAnotherRemoval(found: HeldTree): Answer {
	return say(
		`${GLYPH.named} ${found.identity.key} is no longer held here, but it is not gone: another removal holds its record, a sweep's or another session's release, so this release asked its provider nothing. Its folder still stands at ${displayPath(found.path)}, ${holdsAtTop(found.path)}, and its record stands until that removal ends. List the trees held to see whether it went; where it is still listed once that removal has ended, release it again.`,
		{
			ok: true,
			released: found.identity.key,
			stands: found.path,
			removal: "another's",
		},
	);
}
