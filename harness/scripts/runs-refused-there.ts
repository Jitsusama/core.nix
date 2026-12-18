/**
 * The runs a machine's own node refused, for the daily count of
 * runs across machines.
 *
 * A session on a worker machine asks a run of its own node, and that
 * node refuses some before any link carries them, so the record of
 * runs on the person's machine never holds them; and a machine's end
 * of a link refuses some a worker machine asks of it. Each node
 * counts those refusals by UTC day, each under a name that says why
 * ({@link RUN_KINDS}), and says the counts with its machine's
 * record, as `unlike`: the day it counts, that day's kinds, and the
 * day before with its kinds. This machine's node hears every record,
 * so the counts are read from what `mycelium machines -o json`
 * prints here.
 *
 * A node from before the count says no `unlike`, and one that kept
 * no count for the day says another day: both are told apart from a
 * node that counted and refused none, since absence is not counted,
 * never none refused. Why is the name a refusal was counted under
 * and no more: a node says no word of what a session asked.
 *
 * A made machine that has left is listed no more, and its count went
 * with it. A node says, as `left` in its own machine's `unlike`, what
 * each of the machines that left last had counted, by its name, in
 * the shape a listed machine's `unlike` has: those are counted with
 * the rest, a machine once, and as listed where it is listed too.
 */

import { execFileSync } from "node:child_process";
import { isRecord } from "../lib/internal/record.ts";
import { nodesMycelium } from "../lib/mesh/nodes-program.ts";

/**
 * Each name a node counts a refused run under
 * (`mycelium/src/unlike/kinds.rs`), with why as the word the day's
 * count says and as the measure's section says it after the name of
 * the machine that counted it: one table, so a name is never counted
 * with another's sentence. A name a node adds for a run is counted
 * here once it is listed.
 */
export const RUN_KINDS: readonly (readonly [
	string,
	string,
	(machine: string) => string,
])[] = [
	[
		"socket:run-there",
		"names-no-machine",
		(machine) =>
			`where a session asked for a run on another machine that ${machine}'s node may ask none of`,
	],
	[
		"socket:run-fence",
		"asker-strict",
		(machine) =>
			`where a session asked from inside a fence that ${machine}'s node takes no run from`,
	],
	[
		"link:run",
		"worker-not-given-it",
		() => "which wouldn't run what a worker machine asked of it",
	],
];

/** How long this machine's node is given to list its machines. */
const LIST_MS = 30_000;

/** The runs one machine's node refused for one reason. */
interface RefusedFor {
	/** The machine whose node counted them. */
	readonly machine: string;
	/** Why, as the word the day's count says. */
	readonly why: string;
	/** Why, as the measure's section says it after the machine's name. */
	readonly says: string;
	readonly count: number;
}

/** What the machines' nodes said they refused on one day. */
export interface RefusedThere {
	/** The runs refused, by each machine that refused one and why. */
	readonly by: readonly RefusedFor[];
	/** How many machines' nodes counted that day. */
	readonly counted: number;
	/** How many said no count for it. */
	readonly uncounted: number;
	/**
	 * How many machines that have left a node still said that day's
	 * count of, each counted in `by` and in neither number above.
	 */
	readonly left: number;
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

/** How many runs `kinds` says were refused as `name`: a whole number, or none. */
function runsIn(kinds: Record<string, unknown>, name: string): number {
	const kind = kinds[name];
	const count = isRecord(kind) ? kind.count : undefined;
	return typeof count === "number" && Number.isInteger(count) && count > 0
		? count
		: 0;
}

/**
 * The machines a node's `unlike` says have left, each by its name
 * with what it had counted; none where it says none.
 */
function leftIn(unlike: unknown): [string, unknown][] {
	const left = isRecord(unlike) ? unlike.left : undefined;
	return isRecord(left) ? Object.entries(left) : [];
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
 * prints them, say they refused on `day` and why, each machine under
 * the name `named` gives it, the most first; or undefined where
 * `printed` lists no machines.
 */
export function refusedThere(
	printed: string | undefined,
	day: string,
	named: (machine: string) => string,
): RefusedThere | undefined {
	const machines = machinesIn(printed);
	if (machines === undefined) return undefined;
	const by = new Map<string, RefusedFor>();
	/** Counts what `unlike` says for the day, where it says that day. */
	const tally = (machine: string, unlike: unknown): boolean => {
		const kinds = kindsOn(unlike, day);
		if (kinds === undefined) return false;
		const name = named(machine);
		for (const [kind, why, says] of RUN_KINDS) {
			const runs = runsIn(kinds, kind);
			if (runs === 0) continue;
			const key = `${name}\n${why}`;
			const count = (by.get(key)?.count ?? 0) + runs;
			by.set(key, { machine: name, why, says: says(name), count });
		}
		return true;
	};
	let counted = 0;
	let uncounted = 0;
	const gone = new Map<string, unknown>();
	for (const machine of machines) {
		if (tally(machine.name, machine.unlike)) counted += 1;
		else uncounted += 1;
		for (const [name, said] of leftIn(machine.unlike)) {
			if (!gone.has(name)) gone.set(name, said);
		}
	}
	for (const machine of machines) gone.delete(machine.name);
	let left = 0;
	for (const [name, said] of gone) {
		if (tally(name, said)) left += 1;
	}
	const most = [...by.values()].sort(
		(a, b) =>
			b.count - a.count ||
			a.machine.localeCompare(b.machine) ||
			a.why.localeCompare(b.why),
	);
	return { by: most, counted, uncounted, left };
}

/** What this machine's node lists of its machines, or undefined where it lists none. */
export function machinesListed(): string | undefined {
	try {
		return execFileSync(nodesMycelium(), ["machines", "-o", "json"], {
			encoding: "utf8",
			maxBuffer: 64 * 1024 * 1024,
			stdio: ["ignore", "pipe", "ignore"],
			timeout: LIST_MS,
		});
	} catch {
		return undefined;
	}
}
