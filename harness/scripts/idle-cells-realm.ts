/**
 * How many of the realm's idle cells hold no process, as its sessions
 * stand at the moment of asking: the one number of the idle-cell count
 * that can be read for every machine from any one of them, since a
 * machine's node lists the realm's sessions with how each says it
 * stands. What wakes cost is in each machine's logs and is counted
 * there alone (`idle-cells.ts`).
 *
 * A session at rest says `listening`, `waiting` or `paused` and holds
 * its process; one that says `parked` holds none. A session on a
 * machine that doesn't answer is left out and counted apart, since
 * what it last said may be days old.
 */

import { spawnSync } from "node:child_process";
import { messageOf } from "../lib/internal/carry/message.ts";
import { isRecord } from "../lib/internal/record.ts";
import type { Ran, Runs } from "../lib/internal/reload/begins-asked.ts";

/** One machine's cells at rest, and how many of them hold no process. */
export interface MachineIdle {
	readonly machine: string;
	readonly idle: number;
	readonly parked: number;
}

/** The realm's cells at rest as they stand, by machine, the one holding most processes first. */
export interface RealmIdle {
	readonly idle: number;
	readonly parked: number;
	/** Cells on machines that don't answer, left out of the rest. */
	readonly unreachable: number;
	readonly machines: readonly MachineIdle[];
}

/** How a session at rest says it stands; `parked` alone holds no process. */
const AT_REST: ReadonlySet<unknown> = new Set([
	"listening",
	"waiting",
	"paused",
	"parked",
]);

/** How many machines the line names: those holding most, since a realm has dozens. */
const NAMED = 4;

/** How long the node gets to list the realm's sessions. */
const REALM_ANSWERS_MS = 20_000;

/** The most the node's list may weigh: a realm of 260 sessions says a megabyte. */
const LIST_BYTES_MOST = 64 * 2 ** 20;

/** Asks the node as this process would, taking a list far past a megabyte. */
const asked: Runs = (program, words): Ran => {
	const ran = spawnSync(program, [...words], {
		encoding: "utf8",
		stdio: ["ignore", "pipe", "ignore"],
		timeout: REALM_ANSWERS_MS,
		maxBuffer: LIST_BYTES_MOST,
	});
	const code = (ran.error as NodeJS.ErrnoException | undefined)?.code;
	return {
		status: ran.status,
		stdout: ran.stdout ?? "",
		...(ran.error === undefined ? {} : { failed: code ?? "no code" }),
	};
};

/**
 * The realm's cells at rest from what `mycelium sessions -o json`
 * answered, or undefined where that lists no sessions.
 */
export function realmIdle(said: unknown): RealmIdle | undefined {
	const answer = isRecord(said) && isRecord(said.Ok) ? said.Ok : said;
	const sessions = isRecord(answer) ? answer.Sessions : undefined;
	if (!Array.isArray(sessions)) return undefined;
	const by = new Map<string, { idle: number; parked: number }>();
	let unreachable = 0;
	for (const session of sessions.filter(isRecord)) {
		const standing = isRecord(session.presence)
			? session.presence.state
			: undefined;
		if (!AT_REST.has(standing)) continue;
		if (session.state === "unreachable") {
			unreachable += 1;
			continue;
		}
		const machine = String(session.machine ?? "unnamed");
		const one = by.get(machine) ?? { idle: 0, parked: 0 };
		one.idle += 1;
		if (standing === "parked") one.parked += 1;
		by.set(machine, one);
	}
	const machines = [...by]
		.map(([machine, one]) => ({ machine, ...one }))
		.sort(
			(a, b) =>
				b.idle - b.parked - (a.idle - a.parked) ||
				a.machine.localeCompare(b.machine),
		);
	return {
		idle: machines.reduce((sum, one) => sum + one.idle, 0),
		parked: machines.reduce((sum, one) => sum + one.parked, 0),
		unreachable,
		machines,
	};
}

/**
 * Ask this machine's node for the realm's sessions and count those at
 * rest, or say why it couldn't be read. It never throws: the count of
 * this machine's own day stands without it.
 */
export function readRealm(runs: Runs = asked): RealmIdle | string {
	try {
		const ran = runs("mycelium", ["sessions", "-o", "json"]);
		if (ran.failed !== undefined || ran.status !== 0) {
			const how = ran.failed ?? `exit ${ran.status ?? "none"}`;
			return `the node didn't list the realm's sessions (${how})`;
		}
		const said: unknown = JSON.parse(ran.stdout);
		return realmIdle(said) ?? "the node's answer lists no sessions";
	} catch (error) {
		return `the node's list of sessions couldn't be read (${messageOf(error)})`;
	}
}

/** The realm's idle cells as one line of the count, or why they weren't read. */
export function realmLine(realm: RealmIdle | string | undefined): string {
	const head = "- **Across the realm now:**";
	if (realm === undefined || typeof realm === "string") {
		return `${head} not read: ${realm ?? "nothing asked"}.`;
	}
	const share =
		realm.idle > 0
			? `${Math.round((realm.parked / realm.idle) * 100)}%`
			: "none";
	const named = realm.machines
		.slice(0, NAMED)
		.map((one) => `${one.machine} ${one.idle - one.parked} of ${one.idle}`);
	const more = realm.machines.length - NAMED;
	if (more > 0) named.push(`and ${more} more machines`);
	const left =
		realm.unreachable === 0
			? ""
			: realm.unreachable === 1
				? " 1 cell on a machine that doesn't answer is left out."
				: ` ${realm.unreachable} cells on machines that don't answer are left out.`;
	return `${head} ${realm.parked} of ${realm.idle} idle cells on ${realm.machines.length} machines hold no process (${share}). Holding a process, by machine: ${named.join(", ")}.${left}`;
}
