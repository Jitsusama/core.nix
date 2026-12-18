/**
 * The cells the mesh shows on a hypha whose sessions this machine
 * can't judge.
 *
 * `sessions` of a hypha reads the sessions its README lists and each
 * one's log, and both stay on the machine that keeps the hypha and
 * runs the session. So on any other machine it was refused for a
 * hypha kept elsewhere, with the call that reads its record: in the
 * day to 18 December a worker machine's sessions were refused so five
 * times in four sessions, each wanting the session that extends a
 * hypha, to pass a need on to it by its address (DS3FHB's need,
 * pain-84d3a21d57). For a hypha shared to the machine it answered
 * that no session was at work, whatever ran where the hypha is kept.
 *
 * The mesh on the asking machine holds what was wanted. Each cell's
 * presence says the hypha it extends, the address it answers to, what
 * it is doing and the machine it runs on, and the node carries the
 * presences of every machine its links reach. So once the node has
 * said the hypha stands and where it is kept, `sessions` says the
 * cells whose presence names it, each by the address a message
 * reaches it at: the one signing with the hypha's own address first,
 * then the one heard from last. A hypha this machine holds, with no
 * session at work here, is said the same cells after its own answer.
 *
 * That is the mesh's word and never the record's, and the answer says
 * so: which sessions a README lists, and which of them ended, is
 * still read only where the hypha is kept. A presence is another
 * machine's writing. Its addresses and its state are held to their
 * shapes where it is read (lib/mesh/presence.ts); here its machine is
 * said only where it has the shape a machine's name has, and the time
 * it was heard only where it is a time.
 */

import { tagOf } from "../../../../lib/core/quest/said.ts";
import { isName } from "../../../../lib/mesh/one-line.ts";
import type { Presence } from "../../../../lib/mesh/presence.ts";
import { count, verb } from "../../../../lib/ui/count.ts";
import { ok, type QuestResult } from "../shared.ts";

/** What is read of a cell the mesh shows: what it extends, and how it is reached. */
export type CellSeen = Pick<
	Presence,
	"addresses" | "machine" | "relayedFrom" | "quest" | "state" | "at"
>;

/** How many of a hypha's cells are said; the rest are counted. */
const CELLS_SAID = 8;

/** When a cell last said its presence, in milliseconds; nought where it says no time. */
function heardAt(one: CellSeen): number {
	const at = Date.parse(one.at);
	return Number.isNaN(at) ? 0 : at;
}

/**
 * The cells of `present` that say they extend the hypha `id` and
 * answer to an address: the one signing with the hypha's own address
 * first, then the one heard from last.
 */
export function extending(
	present: readonly CellSeen[],
	id: string,
): CellSeen[] {
	const own = tagOf(id);
	const signs = (one: CellSeen) => Number(one.addresses[0] === own);
	return present
		.filter((one) => one.quest === id && one.addresses[0] !== undefined)
		.sort((a, b) => signs(b) - signs(a) || heardAt(b) - heardAt(a));
}

/** One cell as a line: its address, what it is doing, where and when it was heard. */
function cellSaid(one: CellSeen, place: string): string {
	const machine = one.relayedFrom ?? one.machine;
	const at = heardAt(one);
	const said = [
		one.addresses[0],
		one.state,
		machine === undefined ? `on this ${place}` : undefined,
		machine !== undefined && isName(machine) ? `on ${machine}` : undefined,
		at > 0
			? `last heard ${new Date(at).toISOString().slice(0, 16).replace("T", " ")}Z`
			: undefined,
	];
	return `- ${said.filter((part) => part !== undefined).join(", ")}`;
}

/** What the mesh shows of `cells`, one or more: a sentence, then a line a cell. */
function shown(cells: readonly CellSeen[], place: string): string {
	const named = cells.slice(0, CELLS_SAID);
	const more = cells.length - named.length;
	return [
		`The mesh shows ${count(cells.length, "cell")} that ${verb(cells.length, "says", "say")} now that ${verb(cells.length, "it extends", "they extend")} it, each by the address a message reaches it at:`,
		...named.map((one) => cellSaid(one, place)),
		...(more > 0 ? [`- and ${more} more, not named here.`] : []),
		`\`mesh_send\` to ${cells.length === 1 ? "that address writes to that cell" : "an address writes to its cell"}.`,
	].join("\n");
}

/** What each cell said is kept as, for a caller that reads the answer's details. */
function cellsKept(cells: readonly CellSeen[]) {
	return cells.map((one) => ({
		address: one.addresses[0],
		...(one.state === undefined ? {} : { state: one.state }),
		...(one.machine === undefined ? {} : { machine: one.machine }),
		...(one.relayedFrom === undefined ? {} : { relayedFrom: one.relayedFrom }),
		at: one.at,
	}));
}

/** A hypha another machine keeps, as `sessions` speaks of it. */
interface FarHypha {
	readonly id: string;
	/** Its title as its record gives it, another machine's word. */
	readonly title: string | undefined;
	/** The machine its node says keeps it, where it named one. */
	readonly from: string | undefined;
	/** What this machine is called: a room, or a machine. */
	readonly place: string;
}

/**
 * What `sessions` comes to for a hypha another machine keeps and this
 * one holds no record of: `cells`, those the mesh shows extending it,
 * or that it shows none, with where the hypha is kept and the call
 * that reads its record.
 */
export function farSessions(
	hypha: FarHypha,
	cells: readonly CellSeen[],
): QuestResult {
	const { id, from, place } = hypha;
	// Its title is said inside marks, so its own marks are taken out.
	const title = hypha.title?.replace(/[«»]/gu, "").trim();
	const named = `${id}${title ? ` («${title}»)` : ""}`;
	const where = `kept on ${from ?? "another machine"}`;
	const reads = `\`hypha show ${id}\` reads its record and its README through this ${place}'s node`;
	const details = { sessions: [], cells: cellsKept(cells), far: id };
	if (cells.length === 0) {
		return ok(
			`No cell the mesh shows says it extends ${named} now. It is ${where}, and this ${place}'s files hold no record of it, so the sessions its README lists aren't read here. ${reads}, and \`mesh_send\` to \`need\`, with what it is about, puts a need about its work to the network.`,
			details,
		);
	}
	return ok(
		[
			`${named} is ${where}, and this ${place}'s files hold no record of it, so its sessions are said as the mesh shows them and not as its README lists them.`,
			shown(cells, place),
			`Which sessions its README lists, and which of them ended, is read only ${from === undefined ? "where it is kept" : `on ${from}`}; ${reads}.`,
		].join("\n"),
		details,
	);
}

/**
 * `here`, this machine's answer that no session is at work on a hypha
 * it holds, with `cells`, those the mesh shows extending it, said
 * after it. It answers `here` where the mesh shows none.
 */
export function heldSessions(
	here: Extract<QuestResult, { ok: true }>,
	cells: readonly CellSeen[],
	place: string,
): QuestResult {
	if (cells.length === 0) return here;
	return ok(
		[
			`${here.message} That is read from what this ${place} holds of the sessions its README lists, and a session on another machine keeps its log there.`,
			shown(cells, place),
		].join("\n"),
		{ ...here.details, cells: cellsKept(cells) },
	);
}
