/**
 * The checkout a session was begun in, as a tree `work` acts on when
 * the session names it by its path.
 *
 * A session is begun in a folder somebody chose for it, and where
 * that is a checkout it is where the session was put to work. A
 * session a need starts on a room is begun in a checkout its room cut
 * under the start's name, and the person begins one in a checkout of
 * their own. Neither is a tree this tool cut, so no record names it,
 * and no hypha lists it, so no claim does. Naming it answered that no
 * such tree was held, five times in five sessions on 17 December, and
 * each then committed, branched and pushed there by raw git, past the
 * subject's limit, the prose gate and the push's own checks.
 *
 * So the checkout the session's folder lies in is acted on when the
 * session names it, by its path or a folder inside it that stands. It
 * is never chosen for a call that names no tree: such a session often
 * cuts a worktree and works there, and a call that says nothing means
 * that one. A path whose nearest checkout is another, as a clone
 * inside the session's own, is not this one. It is never given back
 * from here, since whoever began the session there holds it.
 *
 * Read from the disk as a `.git` above the folder, as a claim's
 * checkout is (held.ts), and not asked of git: a `git init` a command
 * ran in the session's folder makes that folder the checkout, which
 * the session could act on by raw git all the same.
 */

import { existsSync, realpathSync } from "node:fs";
import { dirname, isAbsolute, join } from "node:path";
import type { HeldTree } from "../../../lib/core/work/broker.ts";
import { writtenOut } from "./held.ts";

/** Who the checkout a session was begun in is cut by, as far as this tool knows. */
export const BEGUN_IN_PROVIDER = "begun-in";

/**
 * The checkout the session begun in `cwd` runs in, as a tree to act
 * on, where `name` is a whole path that stands in that checkout and in
 * none nearer. Nothing for any other name, and for a session begun in
 * no checkout.
 */
export function begunIn(cwd: string, name: string): HeldTree | undefined {
	const own = isAbsolute(cwd) ? checkoutAbove(cwd) : undefined;
	if (own === undefined) return undefined;
	const asked = writtenOut(name);
	if (!isAbsolute(asked) || checkoutAbove(asked) !== own) return undefined;
	return {
		identity: { key: own, shareable: false },
		path: own,
		providerId: BEGUN_IN_PROVIDER,
	};
}

/** Why the checkout a session was begun in is not released from here. */
export function begunInStays(found: HeldTree): string {
	return `${found.path} is the checkout this session was begun in, which this tool didn't cut and gives back to nobody: whoever began the session there holds it.`;
}

/**
 * The nearest folder holding a `.git`, from where `path` really is
 * upward; nothing where `path` doesn't stand or no such folder is
 * above it.
 */
function checkoutAbove(path: string): string | undefined {
	let at: string;
	try {
		at = realpathSync(path);
	} catch {
		// Nothing stands there, so it names no checkout: a typo is
		// reported, never read as the folder above it.
		return undefined;
	}
	while (true) {
		if (existsSync(join(at, ".git"))) return at;
		const above = dirname(at);
		if (above === at) return undefined;
		at = above;
	}
}
