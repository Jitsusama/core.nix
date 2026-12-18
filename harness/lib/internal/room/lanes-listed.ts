/**
 * How the folder a start made a session under a room's trees is
 * judged, from what the machine's node and the harness's own records
 * say of the sessions that began in it, and its line in a list.
 *
 * A folder is an ended session's only where a record says of every
 * session that began in it that it ended, and no record says one of
 * them lives: the node's word that it ended here, or, where the node
 * says nothing of it, the records of the hyphae that name it each
 * saying the hypha is sealed, with the session's own record here not
 * open or parked. A hypha's end is one of the two ends for good
 * (`../session/ended-for-good.ts`), and a node says nothing for good
 * of a session that ended before it kept ends, so without the second
 * the folders of those sessions would stand for good.
 *
 * Nothing here reads a date or a size: a folder is never an ended
 * session's for being old, and one whose sessions can't be told, or
 * whose records couldn't be read whole, is not known. What a folder
 * is judged says nothing of who stands in it now, which whatever
 * takes one asks of the machine apart (`lane-goes.ts`).
 *
 * Of the folders not known, one is marked as a folder no record
 * speaks for: one no record names a session for at all, and one
 * every session of which either ended or is a session no record
 * speaks for, which the node says nothing for good of, no hypha's
 * record names and whose own record here is neither open nor
 * parked. No record will ever say more of such a folder, so it
 * would stand not known for good: three of the four folders on one
 * machine on 18 December 2026, 1.4 GB of them from 3 December. The
 * mark says only that the records are silent, and what is done on
 * it reads the folder's own writes and the machine apart
 * (`lane-unrecorded.ts`). A session a record does speak for and
 * doesn't settle, as one a hypha not sealed names or whose own
 * record was never closed, is not marked, and its folder waits on
 * that record.
 */

import type { Standing } from "../../core/work/node-stands.ts";

/** What the harness's own records on a machine say of a session. */
export interface HarnessSaid {
	/**
	 * How its own record here stands: never closed, closed by a park,
	 * or closed otherwise; left out where this machine keeps none.
	 */
	readonly record?: "open" | "parked" | "closed";
	/** Each hypha whose record names it, and whether that hypha is sealed. */
	readonly hyphae: readonly { readonly id: string; readonly sealed: boolean }[];
}

/** A session that began in a folder, as the records were read of it. */
export interface SessionRead {
	readonly id: string;
	/** How the node says it stands; left out where it wasn't asked. */
	readonly node?: Standing;
	readonly harness: HarnessSaid;
}

/** A session as judged, and the record that says so. */
export interface SessionJudged {
	readonly id: string;
	readonly is: "lives" | "ended" | "unknown";
	readonly by: string;
	/**
	 * That no record speaks for it: the node says nothing for good of
	 * it, no hypha's record names it, and its own record here is
	 * neither open nor parked.
	 */
	readonly unrecorded?: true;
}

/** What a folder is judged: an ended session's, a living one's, or not known. */
export type LaneIs = "ended" | "lives" | "not known";

/** A folder as judged, with why and each of its sessions. */
export interface LaneJudged {
	readonly folder: string;
	readonly is: LaneIs;
	readonly why: string;
	readonly sessions: readonly SessionJudged[];
	/**
	 * That it is not known and no record speaks for it: none names a
	 * session for it, or every session named for it ended or is one no
	 * record speaks for. Never set where the records or the node
	 * weren't read whole.
	 */
	readonly unrecorded?: true;
}

/** A judged folder with what a list says of it beside. */
export interface LaneRow extends LaneJudged {
	/** Who stands in it: `nobody`, `not read`, or what does, in words. */
	readonly stands: string;
	/** The bytes it holds, left out where they weren't counted. */
	readonly bytes?: number;
	/** Whether it holds more than was counted. */
	readonly more?: boolean;
	/** What came of it this pass, where something did. */
	readonly came?: string;
}

/** What the node's word of a living session reads as. */
const LIVES_BY: Partial<Record<Standing, string>> = {
	runs: "the node says it runs",
	parked: "the node says it is parked",
	carried: "the node says it was carried to another machine",
};

/** Names joined as a sentence lists them. */
function listOf(names: readonly string[]): string {
	return names.length < 2
		? names.join("")
		: `${names.slice(0, -1).join(", ")} and ${names.at(-1)}`;
}

/** Whether `read` ended, lives or can't be told, and the record that says so. */
export function sessionJudged(read: SessionRead): SessionJudged {
	const { id, node, harness } = read;
	const lives = node === undefined ? undefined : LIVES_BY[node];
	if (lives !== undefined) return { id, is: "lives", by: lives };
	if (node === "ended") {
		return { id, is: "ended", by: "the node says it ended here" };
	}
	const { hyphae, record } = harness;
	const sealed = hyphae.length > 0 && hyphae.every((one) => one.sealed);
	if (sealed && record !== "open" && record !== "parked") {
		const names = listOf(hyphae.map((one) => one.id));
		const each =
			hyphae.length === 1
				? `the record of ${names}, the hypha that names it, says it is sealed`
				: `the records of ${names}, the hyphae that name it, say each is sealed`;
		return { id, is: "ended", by: `the node says nothing of it, and ${each}` };
	}
	const unsaid =
		record === "open"
			? "its own record here was never closed"
			: record === "parked"
				? "its own record here says it is parked"
				: hyphae.length === 0
					? "no hypha's record here names it"
					: "a hypha that names it is not sealed";
	const silent =
		record !== "open" && record !== "parked" && hyphae.length === 0;
	return {
		id,
		is: "unknown",
		by: `the node says nothing of it, and ${unsaid}`,
		...(silent ? { unrecorded: true as const } : {}),
	};
}

/**
 * What `folder` is judged by the sessions its records name. `unread`
 * says why those records, or the node, couldn't be read whole, and
 * then the folder is not known whatever was read.
 */
export function laneJudged(
	folder: string,
	reads: readonly SessionRead[],
	unread?: string,
): LaneJudged {
	const sessions = reads.map(sessionJudged);
	const judged = (is: LaneIs, why: string, unrecorded = false): LaneJudged => ({
		folder,
		is,
		why,
		sessions,
		...(unrecorded ? { unrecorded: true as const } : {}),
	});
	if (unread !== undefined) return judged("not known", unread);
	if (sessions.length === 0) {
		return judged(
			"not known",
			"no record on this machine names a session that began in it",
			true,
		);
	}
	const living = sessions.find((one) => one.is === "lives");
	if (living !== undefined) {
		return judged("lives", `session ${living.id} lives: ${living.by}`);
	}
	const untold = sessions.find((one) => one.is === "unknown");
	if (untold !== undefined) {
		return judged(
			"not known",
			`whether session ${untold.id} ended can't be told: ${untold.by}`,
			sessions.every((one) => one.is === "ended" || one.unrecorded === true),
		);
	}
	return judged("ended", "every session that began in it ended");
}

/** A folder's line in a list, its parts apart by tabs. */
export function laneLine(row: LaneRow): string {
	const bytes =
		row.bytes === undefined
			? "bytes not counted"
			: `${row.more ? "over " : ""}${row.bytes} bytes`;
	const sessions =
		row.sessions.length === 0
			? "none told"
			: row.sessions.map((one) => `${one.id} ${one.is} (${one.by})`).join("; ");
	return [
		row.folder,
		row.is,
		bytes,
		`sessions: ${sessions}`,
		`stands in it: ${row.stands}`,
		row.why,
		...(row.came === undefined ? [] : [row.came]),
	].join("\t");
}
