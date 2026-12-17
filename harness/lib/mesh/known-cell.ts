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
 */

import { constants } from "node:fs";
import { lstat, open, readdir } from "node:fs/promises";
import { join } from "node:path";
import { saidStatus } from "../core/quest/said.ts";
import { isMachineName } from "../internal/machine/machine.ts";
import { parseQuestFrontMatter } from "../internal/quest/documents/frontmatter.ts";
import { isSealedStatus } from "../internal/quest/status.ts";
import { isRecord } from "../internal/record.ts";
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
	/** The other cells showing a presence on its hypha, each by its address. */
	readonly on: readonly string[];
}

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

/** Where the cell was and why no session answers, as a sentence. */
function whereSaid(known: KnownCell): string {
	const { address, machine, stands } = known;
	const ended = isSealedStatus(known.hypha?.status);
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
	if (ended || (went && stands === "ready")) {
		return `${was} ${none}: its cell ended.`;
	}
	if (stands === "unreachable" || stands === "stopped") {
		const how = stands === "stopped" ? "stopped" : "out of reach";
		return `${was} is ${how}, and no session here goes by ${address}.`;
	}
	return went
		? `${was} ${none} here: its cell ended, or ${machine} is stopped or out of reach.`
		: `${was} ${none}: its cell ended, or the machine it was on is stopped or out of reach.`;
}

/** The way to a live cell that no record names. */
const BY_NEED =
	"mesh_send to need, with about saying what the send is about, finds the live cell that works on it";

/** The hypha, how it stands and the way the sender can take, as a sentence. */
function waySaid(known: KnownCell): string {
	const { hypha, on } = known;
	if (hypha === undefined) {
		return `No hypha's record here is its own: ${BY_NEED}.`;
	}
	const title =
		hypha.title === undefined
			? ""
			: ` «${cutWhole(plainQuotes(oneLine(hypha.title)), TITLE_CHARS)}»`;
	const stands =
		known.keptOn !== undefined
			? `is kept on ${known.keptOn}`
			: hypha.status === undefined
				? "has a record here"
				: `is ${saidStatus(hypha.status)}`;
	const its = `Its hypha ${hypha.id}${title} ${stands}`;
	const [first] = on;
	if (first === undefined) {
		return `${its} with no other live cell on it: hypha show with ${hypha.id} reads how it stands, and ${BY_NEED}.`;
	}
	return on.length === 1
		? `${its} and ${first} shows a presence on it: send it to ${first}.`
		: `${its} and ${on.join(", ")} show a presence on it: send it to one of them.`;
}

/**
 * What a sender is told of an address the records know as a cell's:
 * the machine first, then why no session answers, then the hypha and
 * the way to take.
 */
export function knownCellSaid(known: KnownCell): string {
	return `${whereSaid(known)} ${waySaid(known)}`;
}
