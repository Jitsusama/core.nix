/**
 * How many of a realm's idle cells hold no process, as its sessions
 * stand at the moment of asking: the one number of the idle-cell count
 * that can be read for every machine from any one of them, since a
 * machine's node lists the realm's sessions with how each stands. What
 * wakes cost is in each machine's logs and is counted there alone
 * (`idle-cells.ts`).
 *
 * Whether a session lives is its node's word (`state`), never its
 * presence's: a session that closed or crashed at rest leaves a
 * presence saying `listening` for a day, and its node says it ended.
 * So a cell is idle and holds its process where its node says `idle`;
 * it is parked, holding none, where its node says `ended` and its
 * presence last said `parked`; and any other ended one is no cell. A
 * session on a machine that doesn't answer is left out and counted
 * apart, since what it last said may be days old.
 *
 * A machine may serve more than one realm, and a timer's unit is told
 * of none, so each realm a node serves here is asked by name.
 */

import { spawnSync } from "node:child_process";
import { messageOf } from "../lib/internal/carry/message.ts";
import { isRecord } from "../lib/internal/record.ts";
import type { Ran, Runs } from "../lib/internal/reload/begins-asked.ts";
import { nodesMycelium } from "../lib/mesh/nodes-program.ts";
import { realmsHere } from "./receptors-fed.ts";

/** One machine's cells at rest, and how many of them hold no process. */
export interface MachineIdle {
	readonly machine: string;
	readonly idle: number;
	readonly parked: number;
}

/** A realm's cells at rest as they stand, by machine, the one holding most processes first. */
export interface RealmIdle {
	readonly idle: number;
	readonly parked: number;
	/** Cells on machines that don't answer, left out of the rest. */
	readonly unreachable: number;
	readonly machines: readonly MachineIdle[];
}

/** One realm's reading: its cells at rest, or why they weren't read. */
export interface RealmRead {
	/** The realm's name, or "" where this machine names none. */
	readonly realm: string;
	readonly read: RealmIdle | string;
}

/** How a session at rest says it stands; `parked` alone holds no process. */
const AT_REST: ReadonlySet<unknown> = new Set([
	"listening",
	"waiting",
	"paused",
	"parked",
]);

/** A machine's name as a node takes one; any other is a stranger's text. */
const MACHINE = /^[\w.-]{1,64}$/;

/** How many machines the line names: those holding most, since a realm has dozens. */
const NAMED = 4;

/** How long the node gets to list the realm's sessions. */
const REALM_ANSWERS_MS = 20_000;

/** The most the node's list may weigh: a realm of 260 sessions says a megabyte. */
const LIST_BYTES_MOST = 64 * 2 ** 20;

/** The most of a node's own words kept in a reason. */
const REASON_MOST = 140;

/** Asks the node as this process would, taking a list far past a megabyte. */
const asked: Runs = (program, words): Ran => {
	const ran = spawnSync(program, [...words], {
		encoding: "utf8",
		stdio: ["ignore", "pipe", "pipe"],
		timeout: REALM_ANSWERS_MS,
		maxBuffer: LIST_BYTES_MOST,
	});
	const code = (ran.error as NodeJS.ErrnoException | undefined)?.code;
	return {
		status: ran.status,
		stdout: ran.stdout ?? "",
		stderr: ran.stderr ?? "",
		...(ran.error === undefined ? {} : { failed: code ?? "no code" }),
	};
};

/** The first line of what a program said, cut short, for a reason. */
function firstLine(said: string | undefined): string {
	const line = (said ?? "").trim().split("\n")[0]?.trim() ?? "";
	return line.length > REASON_MOST
		? `${line.slice(0, REASON_MOST - 1)}…`
		: line;
}

/** How a listed session counts: at rest holding, parked, out of reach, or not. */
function standingOf(
	session: Record<string, unknown>,
): "held" | "parked" | "unreachable" | undefined {
	const said = isRecord(session.presence) ? session.presence.state : undefined;
	if (session.state === "unreachable")
		return AT_REST.has(said) ? "unreachable" : undefined;
	if (session.state === "idle") return "held";
	return session.state === "ended" && said === "parked" ? "parked" : undefined;
}

/**
 * A realm's cells at rest from what `mycelium sessions -o json`
 * answered, or why that is no reading: a refusal, no list, or a list
 * with no cell at rest in it, as a node just started answers.
 */
export function realmIdle(said: unknown): RealmIdle | string {
	if (isRecord(said) && said.Err !== undefined) {
		const why = firstLine(
			typeof said.Err === "string" ? said.Err : JSON.stringify(said.Err),
		);
		return `the node refused to list its sessions (${why})`;
	}
	const answer = isRecord(said) && isRecord(said.Ok) ? said.Ok : said;
	const sessions = isRecord(answer) ? answer.Sessions : undefined;
	if (!Array.isArray(sessions)) return "the node's answer lists no sessions";
	const by = new Map<string, { idle: number; parked: number }>();
	let unreachable = 0;
	for (const session of sessions.filter(isRecord)) {
		const standing = standingOf(session);
		if (standing === undefined) continue;
		if (standing === "unreachable") {
			unreachable += 1;
			continue;
		}
		const name = String(session.machine ?? "");
		const machine = MACHINE.test(name) ? name : "unnamed";
		const one = by.get(machine) ?? { idle: 0, parked: 0 };
		one.idle += 1;
		if (standing === "parked") one.parked += 1;
		by.set(machine, one);
	}
	if (by.size === 0 && unreachable === 0)
		return `the node lists no cell at rest among ${sessions.length} sessions`;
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
 * Ask this machine's node for one realm's sessions and count those at
 * rest, or say why it couldn't be read. It never throws: the count of
 * this machine's own day stands without it.
 */
export function readRealm(
	realm: string,
	runs: Runs = asked,
): RealmIdle | string {
	try {
		const named = realm === "" ? [] : ["--realm", realm];
		const ran = runs(nodesMycelium(), ["sessions", "-o", "json", ...named]);
		if (ran.failed !== undefined || ran.status !== 0) {
			const how = ran.failed ?? `exit ${ran.status ?? "none"}`;
			const aside = firstLine(ran.stderr);
			return `the node didn't list the realm's sessions (${how}${aside === "" ? "" : `: ${aside}`})`;
		}
		const said: unknown = JSON.parse(ran.stdout);
		return realmIdle(said);
	} catch (error) {
		return `the node's list of sessions couldn't be read (${firstLine(messageOf(error))})`;
	}
}

/**
 * Each realm a node serves on this machine, read: one reading under no
 * name where the machine names none, which says so.
 */
export function readRealms(
	runs: Runs = asked,
	realms: readonly string[] = realmsHere(),
): RealmRead[] {
	if (realms.length === 0)
		return [{ realm: "", read: "no realm's node is served or named here" }];
	return realms.map((realm) => ({ realm, read: readRealm(realm, runs) }));
}

/** A realm's idle cells as one line of the count, or why they weren't read. */
export function realmLine({ realm, read }: RealmRead): string {
	const head = `- **Across the realm${realm === "" ? "" : ` ${realm}`} now:**`;
	if (typeof read === "string") return `${head} not read: ${read}.`;
	const share =
		read.idle > 0 ? `${Math.round((read.parked / read.idle) * 100)}%` : "none";
	const named = read.machines
		.slice(0, NAMED)
		.map((one) => `${one.machine} ${one.idle - one.parked} of ${one.idle}`);
	const more = read.machines.length - NAMED;
	if (more > 0) named.push(`and ${more} more machines`);
	const held =
		named.length === 0
			? ""
			: ` Holding a process, by machine: ${named.join(", ")}.`;
	const left =
		read.unreachable === 0
			? ""
			: read.unreachable === 1
				? " 1 cell on a machine that doesn't answer is left out."
				: ` ${read.unreachable} cells on machines that don't answer are left out.`;
	return `${head} ${read.parked} of ${read.idle} idle cells on ${read.machines.length} machines hold no process (${share}).${held}${left}`;
}
