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
 * how many state another quest's purpose letter for letter, and how
 * many have no quest. Beside them it counts the lines he typed here in
 * the last day asking a cell what it is for (own-lines-asked.ts). The
 * aim is every cell and no such line.
 *
 * It counts and judges nothing: no cell is named, no purpose is said
 * and no word of his is given back. A presence whose process died is
 * counted until the mesh sweeps it, and a machine nobody types at
 * holds no line of his, which the section says rather than a nought.
 *
 * Node runs it as it stands, for a cell that wants the count now:
 *
 *   node scripts/purpose-count.ts [--json]
 */

import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { isSessionId } from "../lib/core/session/roster.ts";
import { thisMachine } from "../lib/internal/machine/machine.ts";
import { everyRealmsDir } from "../lib/internal/paths.ts";
import { missionHeld } from "../lib/internal/quest/fields/mission.ts";
import { readsCold } from "../lib/internal/quest/fields/mission-cold.ts";
import { isRecord } from "../lib/internal/record.ts";
import {
	type AskedCounted,
	countAsked,
} from "../lib/internal/session/own-lines-asked.ts";
import { isAddressShaped } from "../lib/mesh/address.ts";
import { isQuestId } from "../lib/mesh/hyphae.ts";
import { count, noun, verb } from "../lib/ui/count.ts";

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
	/** Those stating, letter for letter, the purpose of a cell on another quest. */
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
	/** The lines the person typed here in the last day that ask a cell what it is for. */
	readonly asked: AskedCounted;
}

const DAY_MS = 86_400_000;

/** What a machine's name may be, as a presence says one. */
const MACHINE_NAME = /^[A-Za-z0-9.][A-Za-z0-9.-]*$/u;

/** What is read of one presence. */
interface Cell {
	readonly machine: string;
	readonly quest?: string;
	readonly mission?: NonNullable<ReturnType<typeof missionHeld>>;
	readonly addresses: readonly string[];
}

/** A presence as far as the count reads it, on `here` where it names no machine. */
function cellOf(presence: unknown, here: string): Cell | undefined {
	if (!isRecord(presence)) return undefined;
	const { session, machine, quest, addresses } = presence;
	if (typeof session !== "string" || !isSessionId(session)) return undefined;
	const mission = missionHeld(presence.mission);
	return {
		machine:
			typeof machine === "string" && MACHINE_NAME.test(machine)
				? machine
				: here,
		...(typeof quest === "string" && isQuestId(quest) ? { quest } : {}),
		...(mission === undefined ? {} : { mission }),
		addresses: Array.isArray(addresses)
			? addresses.filter(
					(one): one is string =>
						typeof one === "string" && isAddressShaped(one),
				)
			: [],
	};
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
 * `here`, with `asked` the lines counted beside them, as read at `now`.
 */
export function purposeCount(
	presences: readonly unknown[],
	here: string,
	asked: AskedCounted,
	now: number,
): PurposeCount {
	const cells = presences.flatMap((one) => cellOf(one, here) ?? []);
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
		asked,
	};
}

/** The sum over `machines` of what `of` reads of each. */
const sum = (
	machines: readonly CellsOfMachine[],
	of: (machine: CellsOfMachine) => number,
) => machines.reduce((all, machine) => all + of(machine), 0);

/** What the section says of the lines he typed. */
function askedSaid(asked: AskedCounted): string {
	if (asked.said === 0) {
		return "This machine's record holds no line Joel typed in the last day, so none asking a cell what it is for is counted here.";
	}
	return `In the last day Joel typed ${count(asked.asked, "line")}, to ${count(asked.askedOf, "cell")}, asking a cell what it is for, what it is called or whether it still has a purpose, of the ${count(asked.said, "line")} he typed here. They are found by fixed shapes, which miss one put in other words.`;
}

/** The measure's section on what cells are for. */
export function formatPurposeCount(report: PurposeCount): string {
	const { machines } = report;
	const live = sum(machines, (one) => one.live);
	const lines = ["## What Cells Are For", ""];
	if (live === 0) {
		lines.push(
			"This machine's mesh holds no live cell.",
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
		`Of ${count(live, "live cell")} on ${count(machines.length, "machine")}, ${stated} ${verb(stated, "states", "state")} what ${noun(stated, "it is", "they are")} for and what ends it, and ${cold} of those in words that read cold: no id, address, path or code a session coined. ${shared} ${verb(shared, "shares", "share")} a quest with another live cell, ${same} ${verb(same, "states", "state")} another quest's purpose letter for letter, and ${unquested} ${verb(unquested, "has", "have")} no quest. The aim is every cell stating one that reads cold, and none sharing. Read from this machine's mesh at ${report.at}.`,
		"",
		askedSaid(report.asked),
		"",
		"| Machine | Live | State a purpose | Read cold | Share a quest | Same purpose | No quest |",
		"|---|---|---|---|---|---|---|",
		...machines.map(
			(one) =>
				`| ${one.machine} | ${one.live} | ${one.stated} | ${one.cold} | ${one.shared} | ${one.same} | ${one.unquested} |`,
		),
		"",
	);
	return lines.join("\n");
}

/** Each presence file in `folder` as its JSON gives it; none where it can't be listed. */
function presencesIn(folder: string): unknown[] {
	let files: string[];
	try {
		files = readdirSync(folder).filter((file) => file.endsWith(".json"));
	} catch {
		// No mesh has run in this realm here: no cell to count.
		return [];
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
			}),
			{ asked: 0, askedOf: 0, said: 0, files: 0 },
		);
}

/**
 * The count as this machine holds it at `now`: the presences of every
 * realm it keeps a mesh for, and the lines typed in the day before.
 */
export function purposeCountHere(now: number): PurposeCount {
	const presences = everyRealmsDir("state", "mesh-workflow").flatMap((mesh) =>
		presencesIn(join(mesh, "presence")),
	);
	const asked = askedIn(
		everyRealmsDir("state", "own-lines"),
		now - DAY_MS,
		now,
	);
	return purposeCount(presences, thisMachine(), asked, now);
}

function main(): void {
	const report = purposeCountHere(Date.now());
	process.stdout.write(
		process.argv.includes("--json")
			? `${JSON.stringify({ kind: "purpose-count", ...report })}\n`
			: formatPurposeCount(report),
	);
}

if (import.meta.main) {
	main();
}
