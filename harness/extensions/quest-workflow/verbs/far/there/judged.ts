/**
 * Whether the machine that keeps a hypha closes it for a cell that
 * asks from another machine, and the words of each no.
 *
 * A close asked on the keeping machine is judged by the session that
 * asks it (../../seal-asked.ts, ../../../sessions/held-by-id.ts). One
 * asked from another machine has no session there, so a program
 * judges, from what that machine alone holds, and by a narrower
 * rule: it closes only what a session there would close with no word
 * of the person's, and only for the cell the record names as its
 * asker. Everything else stays open and lays no row: a row needs a
 * session to hear its answer, and there is none.
 *
 * The order is the order of whose say comes first: the person's, the
 * steward's, the asker's, a row that already asks the person, a
 * session at work on it, what waits on the person, and last what the
 * sessions' logs say of them.
 *
 * Each refusal names its machine first, says the cause, and ends on
 * what the asking session can do now. Each is under 240 letters with
 * a machine's name of 34.
 */

import { FROM_PERSON } from "../../../../../lib/mesh/address.ts";
import type { CloseVerb } from "./wire.ts";

/** What the keeping machine read of the hypha and of who asks. */
export interface Facts {
	/** This machine, as it names itself. */
	readonly machine: string;
	readonly id: string;
	/** The address its node proved of the session that asks. */
	readonly address: string;
	readonly verb: Exclude<CloseVerb, "undo">;
	/** Whether its record marks it the person's steward. */
	readonly steward: boolean;
	/** Who its record names as its asker, or nothing where it names none. */
	readonly asker: string | undefined;
	/**
	 * Whether it names that asker only as the cell its work split from,
	 * a line a session wrote of itself and no node vouched for.
	 */
	readonly split: boolean;
	/** A row a session here keeps over its close: waiting, or left open. */
	readonly row: "left" | "waits" | undefined;
	/** The sessions here that extend it, each by its address. */
	readonly extending: readonly string[];
	/** How many things wait on the person for it; nothing where unread. */
	readonly waiting: number | undefined;
	/**
	 * What its sessions' logs hold it by: the session whose newest
	 * line of the person's has no finished reply, or the machines that
	 * list a session whose log this one can't read.
	 */
	readonly held:
		| { readonly unanswered: string }
		| { readonly unread: readonly string[] }
		| undefined;
	/** How many faults its record has, which hold an autolyse. */
	readonly faults: number;
}

/** What refuses an ask this machine holds no such hypha for. */
export function noRecord(machine: string, id: string): string {
	return `${machine} holds no record of ${id}, so it closes nothing there: ask \`hypha locate ${id}\` which machine keeps it, and ask the close again.`;
}

/** What refuses an ask in no shape the program reads. */
export function noShape(machine: string): string {
	return `${machine}'s hypha-close read no ask it knows: feed it one JSON line with "id", a hypha's long id, "act" (autolyse, regress or undo) and, for a regress, "reason".`;
}

/** What refuses an ask its node handed no asker's address with. */
export function noAsker(machine: string): string {
	return `${machine}'s hypha-close was handed no address of who asks, so it closes nothing: ask it from a session that goes by an address, with \`hypha autolyse\` or \`hypha regress\`.`;
}

/** What refuses an undo where no close this cell asked for stands to undo. */
export function noUndo(machine: string, id: string, address: string): string {
	return `${machine} holds no close of ${id} that ${address} asked for and nothing changed since, so nothing is undone: ask a session on ${machine} to set what you want.`;
}

/**
 * Why this machine closes nothing for `facts`, or nothing where it
 * closes the hypha.
 */
export function refusal(facts: Facts): string | undefined {
	const { machine, id, address, asker, held } = facts;
	const record = `${machine}'s record of ${id}`;
	if (asker === FROM_PERSON) {
		return `${record} names the person as its asker, so no cell closes it from another machine: tell its own session what is done, which closes it on their word.`;
	}
	if (facts.steward) {
		return `${machine} keeps ${id} as a steward of the person's, which no cell closes from another machine: tell its own session what you want of it, and leave it open.`;
	}
	if (asker === undefined) {
		return `${record} names no asker, so no cell closes it from another machine: ask a session on ${machine} to close it by its id.`;
	}
	if (asker.toUpperCase() !== address.toUpperCase()) {
		return `${record} names ${asker} as its asker, not ${address}, so it closes for ${asker} alone: tell ${asker} by mesh_send why it should close, and leave it open.`;
	}
	if (facts.split) {
		return `${record} names ${asker} only as the cell its work split from, a line no node vouched for, so it stays open: ask a session on ${machine} to close it by its id.`;
	}
	if (facts.row === "left") {
		return `${machine} was told by the person to keep ${id} open, on a row a session there raised, so nothing closes it: leave it open and ask them nothing.`;
	}
	if (facts.row === "waits") {
		return `${machine} holds a close of ${id} for the person's word, on a row a session there raised, so nothing else closes it: leave it open and ask them nothing, since their answer there settles it.`;
	}
	const [first] = facts.extending;
	if (first !== undefined) {
		return `${machine} has a session that still extends ${id}, ${first}, so it closes nothing under it: end that session first, by mesh_send to ${first}, and ask the close again.`;
	}
	if (facts.waiting === undefined) {
		return `${machine} can't read what waits on the person for ${id}, so it closes nothing: ask a session on ${machine} to close it by its id.`;
	}
	if (facts.waiting > 0) {
		return `${machine} holds ${facts.waiting} waiting on the person for ${id}, which a close would take from their list: have its session settle each with mesh_wait, and ask the close again.`;
	}
	if (held !== undefined && "unanswered" in held) {
		return `${machine} holds a line the person typed to a session of ${id}, ${held.unanswered}, with no finished reply, so it is theirs first: leave it open, lay no row, and tell ${held.unanswered} the line waits.`;
	}
	if (held !== undefined) {
		const [lists] = held.unread;
		const way =
			lists === undefined
				? "tell the cell that asked for this work what is open, and rest."
				: `ask a cell on ${lists}, which lists that session, to close it by its id.`;
		return `${machine} lacks the log of a session of ${id}, which may hold the person's line, so it stays open: ${way}`;
	}
	if (facts.verb === "autolyse" && facts.faults > 0) {
		return `${record} is not whole (${facts.faults} to put right), so it is not autolysed: regress it with a reason, or have its own session put the record right first.`;
	}
	return undefined;
}
