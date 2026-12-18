/**
 * How many cells say what they are for, for the daily measure.
 *
 * Joel, 17 November 2026: «when every cell has a particular purpose
 * and that purpose is resistant to change then you can have something
 * with a very focused outlook». A cell states its purpose and what
 * ends it as its quest's mission (lib/internal/quest/fields/
 * mission.ts), and its presence says it to every machine. This counts,
 * from the presences this machine holds, the live cells of each
 * machine: how many state a mission, how many of those read cold
 * (mission-cold.ts), how many share a quest with another live cell,
 * how many state another quest's purpose in the same words, and how
 * many have no quest. Beside them it counts the lines he typed here in
 * the last day asking a cell what it is for (own-lines-asked.ts). The
 * aim is every cell and no such line.
 *
 * It counts and judges nothing: no cell is named, no purpose is said
 * and no word of his is given back. A presence is read as every
 * reader of a peer reads one (`presenceFrom`), and each session once.
 * One that says it ended is no live cell, though its file is kept a
 * day: counted, it shared its quest with whoever took the work up. A
 * cell known here only through another machine's link says its
 * address and nothing of its work, so it is counted apart as unread
 * rather than as a cell with no quest and no purpose, which it could
 * never mend. A presence outlasts its session until the mesh sweeps
 * it, so a session that is gone, by the one answer the mesh gives of
 * who is there (liveness.ts), is left out and said as left. One that
 * can't be judged, as a session elsewhere while no node answers, is
 * taken as there, as the mesh takes it. A parked cell is there by
 * that answer and is no live cell: it is put down until something
 * wakes it, and on Joel's laptop on 16 December 20 of the 38
 * sessions kept there were parked, where its node listed 17 not
 * ended. They are counted apart. So is a cell on a machine the node
 * lists as one it can't reach: nobody can type to it or wake it, and
 * on 18 December ten such cells on five machines, their presences
 * last written nine hours to eight days before, read as live cells
 * stating no purpose, so the aim could never read as met. A machine nobody
 * types at holds no line of his, which the section says rather than a
 * nought. What could not be read is said as that and never as none.
 *
 * Node runs it as it stands, for a cell that wants the count now:
 *
 *   node scripts/purpose-count.ts [--json]
 */

import { readdirSync, readFileSync } from "node:fs";
import { basename, dirname, join } from "node:path";
import { isSessionId } from "../lib/core/session/roster.ts";
import { isMachineName, thisMachine } from "../lib/internal/machine/machine.ts";
import { machinesIn } from "../lib/internal/machine/node.ts";
import { everyRealmsDir } from "../lib/internal/paths.ts";
import type { Mission } from "../lib/internal/quest/fields/mission.ts";
import { readsCold } from "../lib/internal/quest/fields/mission-cold.ts";
import { isRecord } from "../lib/internal/record.ts";
import {
	type AskedCounted,
	countAsked,
} from "../lib/internal/session/own-lines-asked.ts";
import { isQuestId } from "../lib/mesh/hyphae.ts";
import { census } from "../lib/mesh/liveness.ts";
import {
	type AskNode,
	homeNodeSocket,
	nodeSocket,
	sessionsAt,
} from "../lib/mesh/node.ts";
import { presenceFrom } from "../lib/mesh/presence.ts";
import { count, noun, verb } from "../lib/ui/count.ts";
import { machinesListed } from "./runs-refused-there.ts";

/** One machine's live cells, by what each says of its purpose. */
export interface CellsOfMachine {
	readonly machine: string;
	/** Cells with a presence, whatever they are doing. */
	readonly live: number;
	/** Those whose quest states a mission whole: a purpose and what ends it. */
	readonly stated: number;
	/** Those of the stated whose mission names nothing a session coined. */
	readonly cold: number;
	/** Those on a quest another live cell has loaded too. */
	readonly shared: number;
	/** Those stating, in the same words, the purpose of a cell on another quest. */
	readonly same: number;
	/** Those with no quest loaded. */
	readonly unquested: number;
}

/** What the measure says of the cells' purposes. */
export interface PurposeCount {
	/** When the presences were read, as an ISO time. */
	readonly at: string;
	/** Each machine with a live cell, the one with most first. */
	readonly machines: readonly CellsOfMachine[];
	/**
	 * The cells known here only through another machine's link: each
	 * says its address and nothing of its work, so none is in a row.
	 */
	readonly unread: number;
	/** The mesh folders that could not be listed, which may hold cells. */
	readonly unlisted: number;
	/** The sessions left out as gone, though a presence of theirs is kept. */
	readonly left: number;
	/** The cells that are parked: there, put down, and in no row. */
	readonly parked: number;
	/**
	 * The cells on machines the node lists as ones it can't reach, and
	 * how many such machines hold one: in no row. Missing where the
	 * node listed no machines, so such a cell is in a row as live.
	 */
	readonly unreachable?: { readonly cells: number; readonly machines: number };
	/** The lines the person typed here in the last day that ask a cell what it is for. */
	readonly asked: AskedCounted;
}

const DAY_MS = 86_400_000;

/** The row of a cell whose machine says a name that can't be printed. */
const ELSEWHERE = "elsewhere";

/** What is read of one presence. */
interface Cell {
	readonly session: string;
	/** When it was written, to keep the newest of one session's. */
	readonly at: number;
	readonly machine: string;
	/** Known only through another machine's link, its work unread. */
	readonly stub: boolean;
	/** Put down until something wakes it. */
	readonly parked: boolean;
	readonly quest?: string;
	readonly mission?: Mission;
	readonly addresses: readonly string[];
}

/**
 * A live session's presence as far as the count reads it, on `here`
 * where it names no machine; nothing for what is no presence of a
 * session, or says it ended.
 */
function cellOf(value: unknown, here: string): Cell | undefined {
	const presence = presenceFrom(value);
	if (presence === undefined || !isSessionId(presence.session)) {
		return undefined;
	}
	if (presence.ended !== undefined) return undefined;
	const { machine, relayedFrom, quest, mission } = presence;
	const at = isRecord(value) ? Date.parse(String(value.at)) : Number.NaN;
	return {
		session: presence.session,
		at: Number.isNaN(at) ? 0 : at,
		machine:
			machine === undefined
				? here
				: isMachineName(machine)
					? machine
					: ELSEWHERE,
		stub: relayedFrom !== undefined,
		parked: presence.state === "parked",
		...(quest !== undefined && isQuestId(quest) ? { quest } : {}),
		...(mission === undefined ? {} : { mission }),
		addresses: presence.addresses,
	};
}

/** Each session of `presences` once, by its newest presence. */
function cellsOf(presences: readonly unknown[], here: string): Cell[] {
	const newest = new Map<string, Cell>();
	for (const one of presences) {
		const cell = cellOf(one, here);
		if (cell === undefined) continue;
		const held = newest.get(cell.session);
		if (held === undefined || cell.at > held.at) {
			newest.set(cell.session, cell);
		}
	}
	return [...newest.values()];
}

/** A purpose as two cells state the same one: in whatever case. */
const purposeOf = (cell: Cell) => cell.mission?.purpose.toLowerCase();

/**
 * The quests stating each purpose `cells` state. Two cells of one
 * quest state that quest's purpose, said once, so they share a quest
 * and not a purpose.
 */
function questsStating(cells: readonly Cell[]): Map<string, Set<string>> {
	const stating = new Map<string, Set<string>>();
	for (const cell of cells) {
		const purpose = purposeOf(cell);
		if (purpose === undefined) continue;
		const quests = stating.get(purpose) ?? new Set<string>();
		quests.add(cell.quest ?? "");
		stating.set(purpose, quests);
	}
	return stating;
}

/**
 * Count `presences`, each as its file's JSON gives it, for the machine
 * `here`, with `asked` the lines counted beside them, as read at `now`
 * from mesh folders of which `unlisted` could not be listed. The
 * sessions of `gone` are left out, and counted as left; a parked cell
 * is counted apart from the live, and so is one on a machine of
 * `reach`, the machines the node can't reach, unless the node listed
 * none.
 */
export function purposeCount(
	presences: readonly unknown[],
	here: string,
	asked: AskedCounted,
	now: number,
	unlisted = 0,
	gone: ReadonlySet<string> = new Set(),
	reach: Unreachable = new Set(),
): PurposeCount {
	const kept = cellsOf(presences, here);
	const there = kept.filter((cell) => !gone.has(cell.session));
	const away = reach === "unlisted" ? new Set<string>() : reach;
	const near = there.filter((cell) => !away.has(cell.machine));
	const far = there.filter((cell) => away.has(cell.machine));
	const every = near.filter((cell) => !cell.parked);
	const cells = every.filter((cell) => !cell.stub);
	const known = new Set(
		cells.flatMap((cell) => cell.addresses.map((one) => one.toUpperCase())),
	);
	const loaded = new Map<string, number>();
	for (const { quest } of cells) {
		if (quest !== undefined) loaded.set(quest, (loaded.get(quest) ?? 0) + 1);
	}
	const stating = questsStating(cells);
	const machines = new Map<string, CellsOfMachine>();
	for (const cell of cells) {
		const before = machines.get(cell.machine) ?? {
			machine: cell.machine,
			live: 0,
			stated: 0,
			cold: 0,
			shared: 0,
			same: 0,
			unquested: 0,
		};
		const { mission, quest } = cell;
		const purpose = purposeOf(cell);
		machines.set(cell.machine, {
			machine: cell.machine,
			live: before.live + 1,
			stated: before.stated + (mission ? 1 : 0),
			cold: before.cold + (mission && readsCold(mission, known) ? 1 : 0),
			shared:
				before.shared +
				(quest !== undefined && (loaded.get(quest) ?? 0) > 1 ? 1 : 0),
			same:
				before.same +
				(purpose !== undefined && (stating.get(purpose)?.size ?? 0) > 1
					? 1
					: 0),
			unquested: before.unquested + (quest === undefined ? 1 : 0),
		});
	}
	return {
		at: new Date(now).toISOString(),
		machines: [...machines.values()].sort(
			(a, b) => b.live - a.live || (a.machine < b.machine ? -1 : 1),
		),
		unread: every.length - cells.length,
		unlisted,
		left: kept.length - there.length,
		parked: near.length - every.length,
		...(reach === "unlisted"
			? {}
			: {
					unreachable: {
						cells: far.length,
						machines: new Set(far.map((cell) => cell.machine)).size,
					},
				}),
		asked,
	};
}

/**
 * The machines a node can't reach, or that it listed none: a cell on
 * one is counted apart only where the node said which they are.
 */
export type Unreachable = ReadonlySet<string> | "unlisted";

/** Whether `listing` is a node's answer that holds a list of machines. */
function listsMachines(listing: string): boolean {
	try {
		const answer: unknown = JSON.parse(listing);
		return (
			isRecord(answer) &&
			isRecord(answer.Ok) &&
			Array.isArray(answer.Ok.Machines)
		);
	} catch {
		// No answer that reads: the node listed nothing.
		return false;
	}
}

/**
 * The machines `listing` says the node can't reach, `listing` being
 * what `mycelium machines -o json` printed, or that it lists none
 * where the node gave no listing that reads.
 */
export function unreachableIn(listing: string | undefined): Unreachable {
	if (listing === undefined || !listsMachines(listing)) return "unlisted";
	return new Set(
		machinesIn(listing).flatMap((one) =>
			typeof one.name === "string" && one.state === "unreachable"
				? [one.name]
				: [],
		),
	);
}

/** The sum over `machines` of what `of` reads of each. */
const sum = (
	machines: readonly CellsOfMachine[],
	of: (machine: CellsOfMachine) => number,
) => machines.reduce((all, machine) => all + of(machine), 0);

/** What the section says of the lines he typed. */
function askedSaid(asked: AskedCounted): string {
	const unreadable =
		asked.passedOver === 0
			? ""
			: ` ${count(asked.passedOver, "file")} of the record could not be read, so there may be more.`;
	if (asked.said === 0) {
		return asked.passedOver === 0
			? "This machine's record holds no line Joel typed in the last day, so none asking a cell what it is for is counted here."
			: `No line Joel typed in the last day could be read from this machine's record.${unreadable}`;
	}
	return `In the last day Joel typed ${count(asked.asked, "line")}, to ${count(asked.askedOf, "cell")}, asking a cell what it is for, what it is called or whether it still has a purpose, of the ${count(asked.said, "line")} he typed here. They are found by fixed shapes, which miss one put in other words.${unreadable}`;
}

/** What the section says of the cells it could not count, or nothing. */
function uncountedSaid(report: PurposeCount): string {
	const said: string[] = [];
	if (report.parked > 0) {
		said.push(
			`${count(report.parked, "more cell")} ${verb(report.parked, "is", "are")} parked, put down to be woken, and counted apart.`,
		);
	}
	if (report.unreachable === undefined) {
		said.push(
			"This machine's node listed no machines, so a cell on one it can't reach is counted among the live.",
		);
	} else if (report.unreachable.cells > 0) {
		const { cells, machines } = report.unreachable;
		said.push(
			`${count(cells, "more cell")} ${verb(cells, "is", "are")} on ${count(machines, "machine")} this machine's node can't reach, and ${verb(cells, "is", "are")} counted apart.`,
		);
	}
	if (report.left > 0) {
		said.push(
			`${count(report.left, "presence")} of ${noun(report.left, "a session", "sessions")} that ${verb(report.left, "is", "are")} gone ${verb(report.left, "is", "are")} left out.`,
		);
	}
	if (report.unread > 0) {
		said.push(
			`${count(report.unread, "more cell")} ${verb(report.unread, "is", "are")} known here only by address, through another machine's link, with nothing of ${noun(report.unread, "its", "their")} work to read.`,
		);
	}
	if (report.unlisted > 0) {
		said.push(
			`${count(report.unlisted, "mesh folder")} could not be listed, so there may be more cells than these.`,
		);
	}
	return said.join(" ");
}

/** The measure's section on what cells are for. */
export function formatPurposeCount(report: PurposeCount): string {
	const { machines } = report;
	const live = sum(machines, (one) => one.live);
	const lines = ["## What Cells Are For", ""];
	const uncounted = uncountedSaid(report);
	if (live === 0) {
		lines.push(
			["This machine's mesh holds no live cell it can read.", uncounted]
				.filter(Boolean)
				.join(" "),
			"",
			askedSaid(report.asked),
			"",
		);
		return lines.join("\n");
	}
	const stated = sum(machines, (one) => one.stated);
	const cold = sum(machines, (one) => one.cold);
	const shared = sum(machines, (one) => one.shared);
	const same = sum(machines, (one) => one.same);
	const unquested = sum(machines, (one) => one.unquested);
	lines.push(
		`Of ${count(live, "live cell")} on ${count(machines.length, "machine")}, ${stated} ${verb(stated, "states", "state")} what ${noun(stated, "it is", "they are")} for and what ends it, and ${cold} of those in words that read cold: no id, address, path or code a session coined, as far as a rule over the text can tell. ${shared} ${verb(shared, "shares", "share")} a hypha with another live cell, ${same} ${verb(same, "states", "state")} another hypha's purpose in the same words, and ${unquested} ${verb(unquested, "has", "have")} no hypha. The aim is every cell stating one that reads cold, and none sharing. Read from this machine's mesh at ${report.at}.${uncounted === "" ? "" : ` ${uncounted}`}`,
		"",
		askedSaid(report.asked),
		"",
		"| Machine | Live | State a purpose | Read cold | Share a hypha | Same purpose | No hypha |",
		"|---|---|---|---|---|---|---|",
		...machines.map(
			(one) =>
				`| ${one.machine} | ${one.live} | ${one.stated} | ${one.cold} | ${one.shared} | ${one.same} | ${one.unquested} |`,
		),
		"",
	);
	return lines.join("\n");
}

/**
 * Each presence file in `folder` as its JSON gives it, or nothing
 * where the folder is there and can't be listed; none where no mesh
 * has run in its realm here.
 */
function presencesIn(folder: string): unknown[] | undefined {
	let files: string[];
	try {
		files = readdirSync(folder).filter((file) => file.endsWith(".json"));
	} catch (error) {
		return (error as NodeJS.ErrnoException).code === "ENOENT" ? [] : undefined;
	}
	return files.flatMap((file) => {
		try {
			return [JSON.parse(readFileSync(join(folder, file), "utf8"))];
		} catch {
			// Gone or torn since it was listed: no presence to read.
			return [];
		}
	});
}

/** The lines counted in each of `folders`, as one count. */
function askedIn(
	folders: readonly string[],
	from: number,
	to: number,
): AskedCounted {
	return folders
		.map((folder) => countAsked(folder, from, to))
		.reduce(
			(all, one) => ({
				asked: all.asked + one.asked,
				askedOf: all.askedOf + one.askedOf,
				said: all.said + one.said,
				files: all.files + one.files,
				passedOver: all.passedOver + one.passedOver,
			}),
			{ asked: 0, askedOf: 0, said: 0, files: 0, passedOver: 0 },
		);
}

/**
 * The sessions of `presences`, each as its file's JSON gives it, that
 * are gone: every presence of theirs that doesn't say it ended is
 * judged so by `judge`, which asks `node` of a session elsewhere. One
 * that says it ended is the count's own to leave out.
 */
export async function sessionsGone(
	presences: readonly unknown[],
	node: AskNode,
	judge: typeof census = census,
): Promise<Set<string>> {
	const asked = presences.flatMap((value) => {
		const presence = presenceFrom(value);
		return presence === undefined || presence.ended !== undefined
			? []
			: [presence];
	});
	const { present, gone } = await judge(asked, undefined, node);
	const there = new Set(present.map((one) => one.session));
	return new Set(
		gone.map((one) => one.session).filter((session) => !there.has(session)),
	);
}

/**
 * The node that holds the sessions of the mesh kept in `mesh`: the
 * home realm's for the machine's own folder, which is the first
 * listed, and for another realm's the node named as its folder is.
 */
function nodeOf(mesh: string, home: boolean): AskNode {
	const socket = home
		? homeNodeSocket()
		: nodeSocket({
				...process.env,
				MYCELIUM_REALM: basename(dirname(mesh)),
			});
	return () => sessionsAt(socket);
}

/**
 * The count as this machine holds it: the presences of every realm it
 * keeps a mesh for, read now and held against who is still there, and
 * the lines typed in the day before `until`.
 */
export async function purposeCountHere(until: number): Promise<PurposeCount> {
	const meshes = everyRealmsDir("state", "mesh-workflow");
	const listed = meshes.map((mesh) => presencesIn(join(mesh, "presence")));
	const gone = await Promise.all(
		listed.map((presences, at) =>
			sessionsGone(presences ?? [], nodeOf(meshes[at] ?? "", at === 0)),
		),
	);
	const asked = askedIn(
		everyRealmsDir("state", "own-lines"),
		until - DAY_MS,
		until,
	);
	return purposeCount(
		listed.flatMap((one) => one ?? []),
		thisMachine(),
		asked,
		Date.now(),
		listed.filter((one) => one === undefined).length,
		new Set(gone.flatMap((sessions) => [...sessions])),
		unreachableIn(machinesListed()),
	);
}

async function main(): Promise<void> {
	const report = await purposeCountHere(Date.now());
	process.stdout.write(
		process.argv.includes("--json")
			? `${JSON.stringify({ kind: "purpose-count", ...report })}\n`
			: formatPurposeCount(report),
	);
}

if (import.meta.main) {
	await main();
}
