/**
 * Where this package keeps quests' workspaces: its cache directory,
 * since a workspace holds what a quest can make again or do without,
 * and the backup, Spotlight and the record audit all leave it alone.
 *
 * It lives here rather than in the quest workflow because more than
 * the quest workflow needs it: verification leaves a workspace's
 * scratch files alone, and extensions do not import one another.
 */

import { resolve } from "node:path";
import { cacheDir } from "../../paths.ts";

/**
 * Where quests' workspaces live: the folder `PI_QUEST_WORKSPACES`
 * names, as a cloud room names the store its node writes a given
 * quest's scratch in, or the cache folder's, honouring
 * `XDG_CACHE_HOME`.
 */
export function questWorkspacesRoot(): string {
	return process.env.PI_QUEST_WORKSPACES || cacheWorkspacesRoot();
}

/**
 * The cache folder's own workspaces, which a session is told its
 * scratch is under: another folder than {@link questWorkspacesRoot}
 * where `PI_QUEST_WORKSPACES` names one.
 */
export function cacheWorkspacesRoot(): string {
	return cacheDir("quest-workspace");
}

/**
 * Where quests' temporary folders live where they lie apart from their
 * scratches, a folder of the cache's own beside the workspaces, or
 * nothing where each is its scratch's own `tmp/`.
 *
 * They lie apart wherever `PI_QUEST_WORKSPACES` names another store for
 * the scratches, as a cloud room names the one its node writes. That
 * store is its node's group's to write, and passes the group on to all
 * made in it, so the node can pack a scratch at a carry; a temporary
 * folder is never shared, and a program that asks who else may write
 * its temporary folder, or any folder above it, refuses one there. On
 * 16 December 1,593 of one crate's tests failed so in a room's session
 * and passed on the desktop, where the scratches are the cache's own
 * and nothing moves.
 */
export function questTempsRoot(): string | undefined {
	const named = process.env.PI_QUEST_WORKSPACES;
	if (!named || resolve(named) === resolve(cacheWorkspacesRoot())) return;
	return questTempsApart();
}

/**
 * The folder temporary folders lie apart under on a machine that
 * keeps them so, named whether or not this process is told the
 * machine does: the machine's sweep of them (temps-swept.ts) runs
 * outside every session, in a run that may name no store for the
 * scratches, and says what stands there whether or not it may take
 * any.
 */
export function questTempsApart(): string {
	return cacheDir("quest-temp");
}

/**
 * Where quests' shared folders live, honouring `XDG_CACHE_HOME`: beside
 * the workspaces, never in them, so a share holds only what is put in
 * it, never a `TMPDIR` or a clone, and lies outside the folders a
 * fenced direnv trusts, since a cell on another machine writes in it.
 */
export function questSharesRoot(): string {
	return cacheDir("quest-shares");
}
