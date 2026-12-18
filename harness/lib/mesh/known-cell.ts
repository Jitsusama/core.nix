/**
 * What the records know of an address no presence holds, and how a
 * sender is told it.
 *
 * A cell goes by its hypha's tag, so an address with no presence may
 * still be a cell's: its hypha's record lies in the hyphae's folder,
 * or a node names it. On 17 December 2026 a send to such a cell, its
 * machine stopped, was refused as to an address nobody goes by, «a
 * mistyped address reaches nobody», five times in four sessions in a
 * day, and its sender learnt nothing of where the cell went. So what
 * stands is read here: the hypha and its status, the machine the cell
 * was last on and how that machine stands, and the live cells on the
 * hypha to send to in its place.
 *
 * A record proves a cell was, never that it will read: the sentence
 * says where it stands and ends on a way the sender can take.
 *
 * A session being carried between two machines stands on neither's
 * list until it lands, and the machine it left is often stopped once
 * it is emptied. On the same day two questions to sessions in a carry
 * were refused in the words of an end, so a node's record that the
 * session was let go while its work was being carried is said as
 * that: from where, to where and since when.
 *
 * Until 18 December 2026 a send to any such cell stayed refused, since
 * nothing then showed that a line written to an address no machine
 * tells of is read where its session lands. A node now holds such a
 * line an hour and sends it on where a session comes to answer to the
 * address, and on that day five sends from one session were refused
 * to five live cells, which its machine's node had let go as its link
 * changed hands. So only a record of an end, one the session said or
 * a sealed hypha, refuses, and the rest are written and said as kept
 * ({@link keptSaid}).
 *
 * A node's record of a session's going keeps the last presence its
 * machine wrote, and that says which of three things became of it
 * ({@link becameOf}). By 18 December 2026 an answer to a cell a node
 * had let go was refused five times in four sessions in a day, once
 * minutes after the cell had sealed its hypha and ended, and no sender
 * could tell an end from a machine gone quiet. So an end the session
 * said is told with its time, a link that dropped with no end said is
 * told as that, and the cell its record names as asking for it is
 * named as a way.
 */

import { constants } from "node:fs";
import { lstat, open, readdir } from "node:fs/promises";
import { join } from "node:path";
import { saidStatus } from "../core/quest/said.ts";
import { isMachineName } from "../internal/machine/machine.ts";
import { parseQuestFrontMatter } from "../internal/quest/documents/frontmatter.ts";
import { ASKER } from "../internal/quest/fields/asker.ts";
import {
	SPLIT_FROM,
	splitFromOf,
} from "../internal/quest/fields/split-from.ts";
import { isSealedStatus } from "../internal/quest/status.ts";
import { isRecord } from "../internal/record.ts";
import { isAddress } from "./address.ts";
import { clock } from "./message.ts";
import { askAt } from "./node.ts";
import { cutWhole, oneLine, plainQuotes } from "./one-line.ts";

/** The most of a hypha's README read for its front matter and title. */
const README_BYTES = 1024 * 1024;

/** How much of a hypha's title is said. */
const TITLE_CHARS = 160;

/** The folder a hypha's record is kept in, by its name. */
const HYPHA_FOLDER = /^(?:QEST|HYPH)-\d{8}-([A-Z0-9]{6})$/;

/** The file a machine keeps its sessions of a hypha in, beside its README. */
const SEAT_SESSIONS = /^sessions-from-(.+)\.json$/;

/**
 * How long after a carry began it is said as under way: the hour a
 * node keeps the turn of a carry's two machines for, past which it
 * has landed, failed or been given up (presence-carry.ts).
 */
const CARRY_FOR_MS = 60 * 60 * 1000;

/** How far ahead of this machine's clock a carry's start is still read as now. */
const CARRY_AHEAD_MS = 60 * 1000;

/** How a machine stands, as a node says it of one it knows. */
export type MachineStands = "ready" | "unreachable" | "stopped";

const STANDS: readonly MachineStands[] = ["ready", "unreachable", "stopped"];

/** A hypha's record, as much of it as a sender is told. */
export interface CellHypha {
	readonly id: string;
	readonly title?: string;
	/** Its status as its record keeps it; none where it wouldn't read. */
	readonly status?: string;
	/** The machine its newest session ran on, where its record names one. */
	readonly machine?: string;
	/** When that session started, in milliseconds. */
	readonly ranAt?: number;
	/**
	 * The cell its record names as asking for it: its `asker` line, or
	 * else the cell it says its work split from. None where it names the
	 * person or nobody.
	 */
	readonly asker?: string;
}

/** The cell a record names for what an ended cell left, and which record. */
export interface CellAsker {
	readonly address: string;
	/** Its hypha's record, or the node's record of who started its session. */
	readonly by: "record" | "node";
}

/** What stands of an address no presence holds. */
export interface KnownCell {
	/** The address, bare. */
	readonly address: string;
	readonly hypha?: CellHypha;
	/** The machine whose node names the record, where none is kept here. */
	readonly keptOn?: string;
	/**
	 * The machine a node's record says its session went from, or else the
	 * one its hypha's newest session ran on, which may be another cell's.
	 */
	readonly machine?: string;
	/** Whether a node's record of its going names that machine. */
	readonly went?: boolean;
	/** How that machine stands; nothing where no node says. */
	readonly stands?: MachineStands;
	/**
	 * The carry a node's record says its session was let go in: the
	 * machine it was going to and since when, as an ISO string. Only
	 * beside `went`, of the machine that record names.
	 */
	readonly carried?: { readonly to: string; readonly since: string };
	/**
	 * When its session said it ended, as an ISO string, where the node's
	 * record of its going keeps that. Only beside `went`.
	 */
	readonly endedAt?: string;
	/**
	 * Since when the node had marked its machine out of reach as it let
	 * the session go with no end said, in milliseconds. Only beside `went`.
	 */
	readonly quietSince?: number;
	/** The cell a record names as asking for it or starting it, the sender apart. */
	readonly asker?: CellAsker;
	/** The other cells showing a presence on its hypha, each by its address. */
	readonly on: readonly string[];
}

/**
 * What became of a cell no presence holds, as the records say it:
 * `ended`, `carried` while its carry is under way, `quiet` where a
 * node's record says its machine went out of reach or stopped with no
 * end said of its session, and `untold` where no record says which.
 */
export type Became = "ended" | "carried" | "quiet" | "untold";

/** A file's text up to `most` bytes, or nothing for a link, a pipe or one unread. */
async function textOf(path: string, most: number): Promise<string | undefined> {
	try {
		const found = await lstat(path);
		if (!found.isFile()) return undefined;
		const length = Math.min(found.size, most);
		const file = await open(path, constants.O_RDONLY | constants.O_NOFOLLOW);
		try {
			const { bytesRead, buffer } = await file.read(
				Buffer.alloc(length),
				0,
				length,
				0,
			);
			return buffer.subarray(0, bytesRead).toString("utf8");
		} finally {
			await file.close();
		}
	} catch {
		// Gone, or not this account's to read: the record then says less,
		// and the folder's name still says a hypha goes by the tag.
		return undefined;
	}
}

/** A session's start and machine, as a record names them. */
interface Ran {
	readonly started: number;
	readonly machine: string;
}

/**
 * The sessions `said` lists that name when they started and a machine:
 * `machine`, the name a node knows the machine that kept the list by,
 * or else the first label of the host a session says it ran on, which
 * is what a machine with no name of its own goes by.
 */
function ranIn(said: unknown, machine?: string): Ran[] {
	if (!Array.isArray(said)) return [];
	return said.flatMap((one: unknown) => {
		if (!isRecord(one) || typeof one.started !== "string") return [];
		const started = Date.parse(one.started);
		const ranOn = isRecord(one.process) ? one.process.hostId : undefined;
		const host =
			machine ?? (typeof ranOn === "string" ? ranOn.split(".")[0] : undefined);
		return Number.isNaN(started) || !isMachineName(host)
			? []
			: [{ started, machine: host }];
	});
}

/** The sessions each machine keeps of a hypha beside its README. */
async function seatsRan(folder: string): Promise<Ran[]> {
	const attachments = join(folder, "attachments");
	const names = await readdir(attachments).catch(() => []);
	const ran: Ran[] = [];
	for (const name of names) {
		const machine = SEAT_SESSIONS.exec(name)?.[1];
		if (machine === undefined) continue;
		const text = await textOf(join(attachments, name), README_BYTES);
		try {
			const kept: unknown = JSON.parse(text ?? "");
			if (isRecord(kept)) ran.push(...ranIn(kept.sessions, machine));
		} catch {
			// Cut short or another's file: that machine's sessions are unread.
		}
	}
	return ran;
}

/**
 * The hypha under `hyphae` whose tag is `tag`, as its record says it:
 * its newest by the day in its name where more than one goes by the
 * tag. Nothing where
 * no folder is named for it; a record that won't read still names the
 * hypha, by its folder.
 */
export async function hyphaOfTag(
	hyphae: string,
	tag: string,
): Promise<CellHypha | undefined> {
	const names = await readdir(hyphae).catch(() => []);
	const id = names
		.filter((name) => HYPHA_FOLDER.exec(name)?.[1] === tag)
		.sort((a, b) => a.slice(5).localeCompare(b.slice(5)))
		.pop();
	if (id === undefined) return undefined;
	const folder = join(hyphae, id);
	const text = await textOf(join(folder, "README.md"), README_BYTES);
	const read = text === undefined ? undefined : parseQuestFrontMatter(text);
	if (read === undefined) return { id };
	const heading = /^# +(.+)$/m.exec(read.body)?.[1]?.trim();
	const extra = read.frontMatter._extra;
	const named = extra?.[ASKER];
	const asker =
		typeof named === "string" && named !== ""
			? named
			: splitFromOf(extra?.[SPLIT_FROM])?.toUpperCase();
	const newest = [
		...ranIn(read.frontMatter.sessions),
		...(await seatsRan(folder)),
	].sort((a, b) => b.started - a.started)[0];
	return {
		id,
		...(heading ? { title: heading } : {}),
		status: read.frontMatter.status,
		...(newest === undefined
			? {}
			: { machine: newest.machine, ranAt: newest.started }),
		...(asker !== undefined && isAddress(asker) ? { asker } : {}),
	};
}

/**
 * How each machine a node's `Machines` answer names stands, by name;
 * none for an answer that is no list, and a machine in a state unknown
 * here is left out, so it reads as one no node spoke of.
 */
export function machinesStandIn(line: string): Map<string, MachineStands> {
	const stand = new Map<string, MachineStands>();
	let reply: unknown;
	try {
		reply = JSON.parse(line);
	} catch {
		// Not an answer this reader knows: no machine is said to stand.
		return stand;
	}
	const machines =
		isRecord(reply) && isRecord(reply.Ok) ? reply.Ok.Machines : undefined;
	for (const one of Array.isArray(machines) ? machines : []) {
		if (!isRecord(one) || !isMachineName(one.name)) continue;
		const state = STANDS.find((each) => each === one.state);
		if (state !== undefined) stand.set(one.name, state);
	}
	return stand;
}

/**
 * How `machine` stands as the node serving `socket` says it inside
 * `withinMs`, or nothing where no node answers or it names no such
 * machine.
 */
export async function machineStandsAt(
	socket: string | undefined,
	machine: string,
	withinMs: number,
): Promise<MachineStands | undefined> {
	const line = await askAt(socket, "Machines", withinMs);
	return line === undefined ? undefined : machinesStandIn(line).get(machine);
}

/**
 * Whether `carried` began inside the hour before `now`, so its carry
 * is said as under way: one whose start no clock here places, as one
 * well ahead of this machine's, is said only as begun.
 */
function underWay(carried: { readonly since: string }, now: Date): boolean {
	const since = now.getTime() - Date.parse(carried.since);
	return since >= -CARRY_AHEAD_MS && since < CARRY_FOR_MS;
}

/**
 * The carry of a cell whose hypha isn't sealed, where a node's record
 * of its going names one and the machine it left.
 */
function carryOf(
	known: KnownCell,
): { from: string; to: string; since: string } | undefined {
	const { machine, carried } = known;
	if (machine === undefined || carried === undefined) return undefined;
	if (known.went !== true || isSealedStatus(known.hypha?.status)) {
		return undefined;
	}
	return { from: machine, ...carried };
}

/**
 * Whether the cell's carry is under way at `now`: said as one, and a
 * line for it is written and kept, so nothing goes on in its place.
 */
export function carriedNow(known: KnownCell, now: Date): boolean {
	const carry = carryOf(known);
	return carry !== undefined && underWay(carry, now);
}

/**
 * What became of the cell, as its records say it at `now`. A carry
 * under way is said before an end, as it was before this; an end is
 * one the session said or a sealed hypha, and nothing less: a machine
 * that stands ready and tells of no such session says only what that
 * machine was told, and on 18 December 2026 five live cells were
 * refused their lines on it in a day.
 */
export function becameOf(known: KnownCell, now: Date): Became {
	if (carriedNow(known, now)) return "carried";
	const went = known.went === true;
	if (isSealedStatus(known.hypha?.status)) return "ended";
	if (went && known.endedAt !== undefined) return "ended";
	const quiet =
		known.stands === "unreachable" ||
		known.stands === "stopped" ||
		known.quietSince !== undefined;
	return went && quiet ? "quiet" : "untold";
}

/** A hypha by its id and, where its record gives one, its title. */
export function hyphaNamed(hypha: CellHypha): string {
	return hypha.title === undefined
		? hypha.id
		: `${hypha.id} «${cutWhole(plainQuotes(oneLine(hypha.title)), TITLE_CHARS)}»`;
}

/** Where the cell was and why no session answers, as a sentence. */
export function whereSaid(known: KnownCell, now: Date): string {
	const { address, machine, stands } = known;
	const ended = isSealedStatus(known.hypha?.status);
	const carry = carryOf(known);
	if (carry !== undefined) {
		const { from, to } = carry;
		const since = clock({ at: carry.since }, now);
		return underWay(carry, now)
			? `${address} is being carried from ${from} to ${to}, since ${since}: ${from} tells of its session no more, and ${to} tells of it once it lands there.`
			: `${address} left ${from} in a carry to ${to} at ${since}, and no machine here has told of its session since.`;
	}
	if (machine === undefined) {
		return ended
			? `no session goes by ${address}: its cell ended.`
			: `no session goes by ${address}, and no record here names the machine it was on.`;
	}
	// A record's newest session may be another cell's on the same hypha,
	// so only a node's record of the going says the address was there.
	const went = known.went === true;
	const was = went
		? `${machine}, the machine ${address} was last on,`
		: `${machine}, the machine the newest session on its hypha ran on,`;
	const none = `tells of no session by ${went ? "that address" : address}`;
	if (went && known.endedAt !== undefined) {
		const at = clock({ at: known.endedAt }, now);
		return `${was} said at ${at} that its session ended: its cell ended.`;
	}
	if (ended) return `${was} ${none}: its cell ended.`;
	if (stands === "unreachable" || stands === "stopped") {
		const how = stands === "stopped" ? "stopped" : "out of reach";
		return `${was} is ${how}, and no session here goes by ${address}.`;
	}
	if (went && known.quietSince !== undefined) {
		const at = clock({ at: new Date(known.quietSince).toISOString() }, now);
		return `${was} went out of reach at ${at}, and no session here goes by ${address}.`;
	}
	return `${was} ${none}${went ? " here" : ""}.`;
}

/** The way to a live cell that no record names. */
const BY_NEED =
	"mesh_send to need, with about saying what the send is about, finds the live cell that works on it";

/**
 * The cell a record names for what the cell left, as one more way:
 * said where no live cell on its hypha is the way already.
 */
function askerWay(known: KnownCell): string {
	const { asker } = known;
	if (asker === undefined) return "";
	const named =
		asker.by === "record"
			? `Its hypha's record names ${asker.address} as the cell that asked for it`
			: `Its machine's node names ${asker.address} as the cell that started it`;
	return ` ${named}: send it there where it is that cell's to have.`;
}

/** The hypha, how it stands and the way the sender can take, as a sentence. */
function hyphaWay(known: KnownCell): string {
	const { hypha, on } = known;
	if (hypha === undefined) {
		return `No hypha's record here is its own: ${BY_NEED}.${askerWay(known)}`;
	}
	const stands =
		known.keptOn !== undefined
			? `is kept on ${known.keptOn}`
			: hypha.status === undefined
				? "has a record here"
				: `is ${saidStatus(hypha.status)}`;
	const its = `Its hypha ${hyphaNamed(hypha)} ${stands}`;
	const [first] = on;
	if (first === undefined) {
		return `${its} with no other live cell on it: hypha show with ${hypha.id} reads how it stands, and ${BY_NEED}.${askerWay(known)}`;
	}
	return on.length === 1
		? `${its} and ${first} shows a presence on it: send it to ${first}.`
		: `${its} and ${on.join(", ")} show a presence on it: send it to one of them.`;
}

/**
 * What a sender is told of an address the records know as a cell's:
 * the machine first, then why no session answers, then the hypha and
 * the way to take; of one let go in a carry, the carry first, said as
 * under way while it began inside the hour before `now`.
 */
export function knownCellSaid(known: KnownCell, now = new Date()): string {
	return `${whereSaid(known, now)} ${hyphaWay(known)}`;
}

/**
 * What a sender is told of a line written to a cell no record says
 * ended: where the cell was, that the line is kept and for how long a
 * node holds one for an address no session answers to (an hour, by
 * the node's protocol), and the hypha and the way for what can't wait
 * on that.
 */
export function keptSaid(known: KnownCell, now = new Date()): string {
	return `${whereSaid(known, now)} No record says its cell ended, so this is written and kept rather than refused: a node holds a line an hour for an address no session answers to, and sends it on where one comes to answer to it. mesh_read says when ${known.address} has it, and what can't wait has another way. ${hyphaWay(known)}`;
}
