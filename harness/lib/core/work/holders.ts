/**
 * Who holds a tree, by the rows its records name: which rows are one
 * holder, who stands in a tree beside the session asking, and how that
 * session is told of them.
 *
 * A row names a process, and a session outlives its process. In a host
 * a row carries its conversation, so a session started again is named
 * anew on its records (`reownSession`, memory.ts). A plain pi's row
 * carries none: the session is named only in the record's `sessions`,
 * and a row is read as the session's own earlier process from those
 * (`ownEarlier`).
 */

import {
	MACHINES_OWN,
	pidNamespaceHere,
} from "../../internal/process/pid-namespace.ts";
import type { SpacedOwner, Standing } from "../../internal/process-ticks.ts";
import { isOwner, type Owner, sameProcess } from "../process/index.ts";
import type { HeldTree } from "./broker.ts";

/**
 * The holders a record names, ignoring anything malformed.
 *
 * Checks that it is an array before filtering it. A record is a file
 * anybody can edit, and `owners: {}` on one of them would otherwise
 * throw out of here and take tidy and reclaim down with it: one bad
 * file, and the whole cleanup path stops for every repo.
 */
export function named(tree: HeldTree): readonly Owner[] {
	const owners: unknown = tree.owners;
	if (!Array.isArray(owners)) return [];
	return owners.filter(isOwner);
}

/** Whether two records name the same conversation or plain pi process. */
export function sameOwner(one: SpacedOwner, two: SpacedOwner): boolean {
	return (
		one.pid === two.pid &&
		sameProcess(one.startedAt, two.startedAt) &&
		// Two seats started in one second are each pid 2 at that start.
		(one.pidSpace === undefined ||
			two.pidSpace === undefined ||
			one.pidSpace === two.pidSpace) &&
		one.host === two.host &&
		one.session === two.session
	);
}

/** Who asks after a tree's other holders. */
export interface Asking {
	/** The process or conversation asking, where the machine can say. */
	readonly us: SpacedOwner | undefined;
	/**
	 * The asking conversation's own session, where it has one: never
	 * the session that ran it, which a subagent's trees name too.
	 */
	readonly own: string | undefined;
}

/**
 * Whether every session the records of one tree name is `own`, and one
 * is: each row on them was then written by a process `own` ran in.
 * Never so for a record that names no session, another's beside it, or
 * only the session that ran the asker.
 */
function namesOnly(trees: readonly HeldTree[], own: string | undefined) {
	if (own === undefined) return false;
	const sessions = trees.flatMap((tree): unknown[] =>
		Array.isArray(tree.sessions) ? tree.sessions : [],
	);
	return sessions.length > 0 && sessions.every((one) => one === own);
}

/**
 * Whether `owner`'s pid was counted in a pid namespace a reader in
 * `here` can't see into: another than its own, which is not the
 * machine's, from where every process is seen.
 */
function unseenFrom(owner: SpacedOwner, here: string | undefined): boolean {
	return (
		here !== undefined &&
		here !== MACHINES_OWN &&
		owner.pidSpace !== undefined &&
		owner.pidSpace !== here
	);
}

/**
 * Whether a row that isn't the asker's process is the process its own
 * session ran in before, ended since.
 *
 * A fence's pi counts its pids in a namespace of its own, so a session
 * started again there can't see the pi it ran in before and reads it
 * «unknown», never gone. Counted as a holder, that row kept a session
 * from releasing its own worktree, whose folder, git's entry and record
 * all stood behind a «Released», and from taking it up again, refused
 * as another running session's (DATLCL, 16 December).
 *
 * Only a plain pi's row, which names no conversation, that the asker
 * can't see; only where the records name the asker's own session and
 * no other; and never a row seen running, since a session running
 * twice is two holders.
 */
function ownEarlier(
	owner: SpacedOwner,
	stands: Standing,
	{ us, own }: Asking,
	trees: readonly HeldTree[],
): boolean {
	return (
		stands === "unknown" &&
		owner.session === undefined &&
		unseenFrom(owner, us?.pidSpace) &&
		namesOnly(trees, own)
	);
}

/**
 * The holders the records of one tree name beside whoever asks, each
 * once: every row but the asker's own whose process `standing` doesn't
 * say has gone, and but the process the asker's session ran in before
 * (`ownEarlier`).
 */
export async function holdersBeside(
	trees: readonly HeldTree[],
	asking: Asking,
	standing: (owner: Owner) => Promise<Standing>,
): Promise<Owner[]> {
	const { us } = asking;
	const others: Owner[] = [];
	for (const owner of trees.flatMap(named)) {
		if (us !== undefined && sameOwner(owner, us)) continue;
		if (others.some((one) => sameOwner(one, owner))) continue;
		const stands = await standing(owner);
		if (stands === "gone") continue;
		if (!ownEarlier(owner, stands, asking, trees)) others.push(owner);
	}
	return others;
}

/**
 * What a session asking for a worktree is told while `others` hold it,
 * read from the pid namespace `here`.
 *
 * A holder counted in another pid namespace can't be seen from this
 * one, so it is never said to run: it may have ended, and before this
 * a session was told its own earlier pi was «another running session».
 */
export function heldByOthers(
	path: string,
	others: readonly SpacedOwner[],
	here: string | undefined = pidNamespaceHere(),
): string {
	const unseen = others.filter((owner) => unseenFrom(owner, here));
	const seen = others.filter((owner) => !unseen.includes(owner));
	const said: string[] = [];
	if (seen.length > 0) {
		const pids = seen.map((owner) => `pid ${owner.pid}`).join(", ");
		said.push(`another running session (${pids}) is working in it`);
	}
	if (unseen.length > 0) {
		const pids = unseen
			.map((owner) => `pid ${owner.pid}, counted in ${owner.pidSpace}`)
			.join("; ");
		said.push(
			`its record names a session this one can't see (${pids}), so whether it still works in it can't be told from here`,
		);
	}
	return `${path} is the worktree for this branch, and ${said.join(", and ")}. A worktree is one session's at a time, so name a different branch for this work.`;
}
