/**
 * The runs a machine's own socket refused, for the daily count of
 * runs across machines.
 *
 * A session on a worker machine asks a run of its own node, and that
 * node refuses one naming a machine it runs nothing on for such a
 * session before any link carries it, so the record of runs on the
 * person's machine never holds it. Each node counts those refusals
 * by UTC day under the name `socket:run-there` and says the count
 * with its machine's record, as `unlike`: the day it counts, that
 * day's kinds, and the day before with its kinds. This machine's
 * node hears every record, so the count is read from what
 * `mycelium machines -o json` prints here.
 *
 * A node from before the count says no `unlike`, and one that kept
 * no count for the day says another day: both are told apart from a
 * node that counted and refused none, since absence is not counted,
 * never none refused. Only the number is kept: a node says no reason
 * and no word of what a session asked.
 */

import { execFileSync } from "node:child_process";
import { isRecord } from "../lib/internal/record.ts";

/** The name a node counts a run refused at its own socket under. */
const RUN_THERE = "socket:run-there";

/** How long this machine's node is given to list its machines. */
const LIST_MS = 30_000;

/** What the machines' nodes said they refused on one day. */
export interface RefusedThere {
	/** The runs refused, by each machine that refused one. */
	readonly by: ReadonlyMap<string, number>;
	/** How many machines' nodes counted that day. */
	readonly counted: number;
	/** How many said no count for it. */
	readonly uncounted: number;
}

/**
 * The kinds a node's `unlike` says for `day`: those of the day it
 * counts, or of the day before it, whichever `day` is; an empty
 * record where it counted that day and refused nothing; undefined
 * where it says no count for that day.
 */
function kindsOn(
	unlike: unknown,
	day: string,
): Record<string, unknown> | undefined {
	if (!isRecord(unlike)) return undefined;
	const days = [unlike, unlike.before].filter(isRecord);
	const said = days.find((one) => one.day === day);
	if (said === undefined) return undefined;
	return isRecord(said.kinds) ? said.kinds : {};
}

/** How many runs `kinds` says were refused: a whole number, or none. */
function runsIn(kinds: Record<string, unknown>): number {
	const kind = kinds[RUN_THERE];
	const count = isRecord(kind) ? kind.count : undefined;
	return typeof count === "number" && Number.isInteger(count) && count > 0
		? count
		: 0;
}

/** A machine as a node lists it: its name, and what it says it refused. */
interface Listed {
	readonly name: string;
	readonly unlike: unknown;
}

/**
 * The machines in `printed`, as `mycelium machines -o json` prints
 * them, or undefined where it lists none.
 */
function machinesIn(printed: string | undefined): Listed[] | undefined {
	let answer: unknown;
	try {
		answer = JSON.parse(printed ?? "");
	} catch {
		return undefined;
	}
	const ok = isRecord(answer) ? answer.Ok : undefined;
	const machines = isRecord(ok) ? ok.Machines : undefined;
	if (!Array.isArray(machines)) return undefined;
	return machines.flatMap((machine) =>
		isRecord(machine) && typeof machine.name === "string"
			? [{ name: machine.name, unlike: machine.unlike }]
			: [],
	);
}

/**
 * The names of the machines in `printed`, as `mycelium machines -o
 * json` prints them, or undefined where it lists none.
 */
export function machineNames(
	printed: string | undefined,
): ReadonlySet<string> | undefined {
	const machines = machinesIn(printed);
	return machines && new Set(machines.map((machine) => machine.name));
}

/**
 * What the machines in `printed`, as `mycelium machines -o json`
 * prints them, say they refused on `day`, each machine under the
 * name `named` gives it; or undefined where `printed` lists no
 * machines.
 */
export function refusedThere(
	printed: string | undefined,
	day: string,
	named: (machine: string) => string,
): RefusedThere | undefined {
	const machines = machinesIn(printed);
	if (machines === undefined) return undefined;
	const by = new Map<string, number>();
	let counted = 0;
	let uncounted = 0;
	for (const machine of machines) {
		const kinds = kindsOn(machine.unlike, day);
		if (kinds === undefined) {
			uncounted += 1;
			continue;
		}
		counted += 1;
		const runs = runsIn(kinds);
		if (runs === 0) continue;
		const name = named(machine.name);
		by.set(name, (by.get(name) ?? 0) + runs);
	}
	return { by, counted, uncounted };
}

/** What this machine's node lists of its machines, or undefined where it lists none. */
export function machinesListed(): string | undefined {
	try {
		return execFileSync("mycelium", ["machines", "-o", "json"], {
			encoding: "utf8",
			maxBuffer: 64 * 1024 * 1024,
			stdio: ["ignore", "pipe", "ignore"],
			timeout: LIST_MS,
		});
	} catch {
		return undefined;
	}
}
