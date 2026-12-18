/**
 * The words a close held for the person's word says of why the hypha
 * is read as theirs.
 *
 * They sit beside the seal (`../verbs/seal-asked.ts`) and not in it:
 * that file reads who a hypha is whose and holds its close, and is
 * kept under the length a file may reach without saying why. What
 * a hypha that stays open with no row is told sits here too.
 */

import { saidSeal } from "../../../lib/core/quest/said.ts";
import type { AfterAsk } from "../../../lib/internal/quest/sessions/only-answered.ts";

/** Why a hypha is held as the person's: how its refusal opens, and its row's «since». */
export interface HeldAsTheirs {
	readonly opens: (named: string) => string;
	readonly since: string;
}

/**
 * When a line was written, to the second, as a row and a record say
 * it in place of the line's words, which neither shows.
 */
export function stampOf(at: number | undefined): string {
	return at === undefined
		? "at a time its log doesn't say"
		: `at ${new Date(at).toISOString().slice(0, 19)}Z`;
}

/**
 * Why a hypha is held as the person's by what its sessions' logs say
 * of them, `by`, or nothing where they say nothing. Where only words
 * said after a session asked them something hold it, the refusal and
 * the row say so and the second of the newest such line: a row for
 * words that only answered costs them one press, and is counted by
 * that sentence (VV0WMB's ruling, 17 December).
 */
export function heldByLine(
	by: "wrote" | "unread" | AfterAsk | undefined,
): HeldAsTheirs | undefined {
	if (by === undefined) return undefined;
	if (typeof by === "string") return HELD_AS_THEIRS[by];
	const when = stampOf(by.afterAsk);
	return {
		opens: (named) =>
			`${HELD_AS_THEIRS.wrote.opens(named)} after it asked them something, in a line written ${when}`,
		since: `${HELD_AS_THEIRS.wrote.since} after it asked you something, ${when}`,
	};
}

/**
 * Why a hypha a cell asked for is held as the person's by another of
 * its sessions than the one that closes it, `session` by its address:
 * the newest line they typed there has no finished reply. The refusal
 * and the row open as for the closing session's own line, and name
 * the session, so they know where the line is.
 */
export function unansweredIn(session: string): HeldAsTheirs {
	const own = HELD_AS_THEIRS.unanswered;
	return {
		opens: (named) =>
			`${own.opens(named)}; that session is ${session}, another than the one that closes it`,
		since: `${own.since}: the session ${session}`,
	};
}

/** Machines said as a choice of one. */
const SAID_EITHER = new Intl.ListFormat("en", { type: "disjunction" });

/**
 * How nobody's hypha is named to the session that would close it:
 * `named` stays open, with no row. With `onIt` false no node was asked.
 */
export function namesNobody(
	named: string,
	action: "conclude" | "retire",
	onIt: boolean,
): string {
	const node = onIt
		? "its node doesn't say they asked its start"
		: "no node was asked whether they asked its start, since this session is none of its own";
	return `Nothing shows who asked for ${named}: its record names nobody, the person wrote nothing in its sessions, and ${node}. So it stays open: no row is raised and nobody is rung. Where a cell asked for this work, write \`asker: ADDRESS\`, with that cell's address, in the front matter of its README with your edit tool, since no act of this tool writes it, and ${saidSeal(action)} again, which needs no word of theirs. Where you can't tell who asked, say what is open to the cell that started this session, or to need, and rest.`;
}

/**
 * What the session that would close `named` is told where the person
 * may have written in a session of it whose log this machine can't
 * read: it stays open, with no row. On 17 December such a row had
 * rung them for 1 of 85 open hyphae cells asked for on one worker
 * machine, over a log nobody there could read, and a maybe is no
 * reason to ask them (VV0WMB's ruling that day). The log's reader is
 * the machine that keeps it, so the close is asked there: on one of
 * `machines`, those that list such a session, where any is known. A
 * close there that lacks a log itself is refused too, but says
 * beside the record what its own logs hold
 * (lib/internal/quest/sessions/lines-said.ts), so the hypha of two
 * sessions on two machines closes at the second ask.
 */
export function maybeTheirs(
	named: string,
	action: "conclude" | "retire",
	machines: readonly string[] = [],
): string {
	const stays = `${HELD_AS_THEIRS.unread.opens(named)}. So it stays open: no row is raised and nobody is rung, since a maybe is no reason to ask them.`;
	const seal = saidSeal(action);
	if (machines.length === 0) {
		return `${stays} Ask a cell on the machine that keeps that session's log to ${seal} it there, where the log can be read; where no such machine can be asked, say what is open to the cell that asked for this work, and rest.`;
	}
	const on = SAID_EITHER.format(machines);
	return `${stays} Ask a cell on ${on}, which ${machines.length === 1 ? "lists" : "list"} that session, to ${seal} it there by its id; any cell there can, and mesh_groups says where each runs. Where every log is read there it closes. Where one is not, it is refused there too but says beside the record what its own logs hold, and the same call here then goes. Where no cell runs on such a machine, say what is open to the cell that asked for this work, and rest.`;
}

/**
 * Why a hypha is held as the person's: how the refusal that holds
 * `named` opens, and what its row says after its own «since».
 */
export const HELD_AS_THEIRS = {
	asked: {
		opens: (named: string) => `The person asked for ${named}`,
		since: "you asked for this hypha",
	},
	start: {
		opens: (named: string) =>
			`The person may have asked for ${named}: its record names no asker, and this session's node names no cell as the one that asked its start`,
		since: "you may have asked for it",
	},
	told: {
		opens: (named: string) =>
			`The person has their say on ${named} first: mesh_end told this session so as it meant to end, and a line written into its record since frees nothing alone`,
		since: "its session was told you have your say before it ends",
	},
	unanswered: {
		opens: (named: string) =>
			`The newest line the person typed in the session of ${named} has no finished reply: its run failed, was cut short or never began`,
		since: "the newest line you typed in its session got no finished reply",
	},
	unread: {
		opens: (named: string) =>
			`The person may have written in a session of ${named}: one of its sessions has no log this machine can read`,
		since: "you may have written in one of its sessions",
	},
	wrote: {
		opens: (named: string) => `The person wrote in the session of ${named}`,
		since: "you wrote in its session",
	},
} as const;
