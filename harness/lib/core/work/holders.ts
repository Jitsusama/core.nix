/**
 * Who holds a tree, by the rows its records name: which rows are one
 * holder, who stands in a tree beside the session asking, and how that
 * session is told of them.
 *
 * A row names a process, and a session outlives its process. In a host
 * a row carries its conversation, so a session started again is named
 * anew on its records (`reownSession`, memory.ts). A plain pi's row
 * says which session it ran (`rowOf`), and by that a session started
 * anew knows the process it ran in before (`ownEarlier`). A record's
 * `sessions` say nothing of a row: a holder leaving takes its sessions
 * off, the session that ran it among them, and leaves that one's row.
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

/** A row as a plain pi writes it: its process, and the session it ran. */
export type HolderRow = Owner & { readonly ran?: string };

/**
 * `us` as written on a tree's record. A plain pi's row says the
 * session `own` it runs, since nothing else on the record says whose
 * a row is; a host's row names its conversation already.
 */
export function rowOf(us: Owner, own: string | undefined): HolderRow {
	if (own === undefined || us.session !== undefined) return us;
	return { ...us, ran: own };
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
	/** Told each row set aside as the asker's own earlier process. */
	readonly aside?: (row: Owner) => void;
}

/**
 * Whether `owner`'s pid was counted in a pid namespace a reader in
 * `here` can't see into: another than its own, which is not the
 * machine's, from where every process is seen.
 */
function unseenFrom(owner: SpacedOwner, here: string | undefined): boolean {
	const counted: unknown = owner.pidSpace;
	return (
		here !== undefined &&
		here !== MACHINES_OWN &&
		// As the standing reads it: a namespace that isn't a name is none.
		typeof counted === "string" &&
		counted.length > 0 &&
		counted !== here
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
 * Only a row that says it ran the asker's own session, started before
 * the asker and counted where the asker can't see; never one seen
 * running below it. A row an older harness wrote says no session and
 * still counts.
 *
 * Not known: that the earlier process ended. From a fence beside it
 * nothing tells, so this rests on a session's log being one pi's at a
 * time, which the starts of a session are held to (quest-workflow's
 * README, Held by default). Where two pis do run one session in two
 * fences, the later reads the earlier as ended and the earlier counts
 * the later.
 */
function ownEarlier(
	owner: SpacedOwner & HolderRow,
	stands: Standing,
	{ us, own }: Asking,
): boolean {
	return (
		stands === "unknown" &&
		own !== undefined &&
		owner.ran === own &&
		us !== undefined &&
		owner.startedAt < us.startedAt &&
		unseenFrom(owner, us.pidSpace)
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
		if (ownEarlier(owner, stands, asking)) asking.aside?.(owner);
		else others.push(owner);
	}
	return others;
}

/**
 * What a session asking for a worktree is told while `others` hold it,
 * read from the pid namespace `here`.
 *
 * A holder counted in another pid namespace is never said to run:
 * unless it runs below this one it can't be seen from here, and before
 * this a session was told its own earlier pi was «another running
 * session». It is said as not seen to have ended, true of it either
 * way.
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
			.map((owner) => `pid ${owner.pid} in ${owner.pidSpace}`)
			.join("; ");
		said.push(
			`its record names a session counted in another pid namespace (${pids}), not seen to have ended from here`,
		);
	}
	return `${path} is the worktree for this branch, and ${said.join(", and ")}. A worktree is one session's at a time, so name a different branch for this work.`;
}
