/**
 * The harness code the living sessions on each machine run, read out
 * of their presences, and the machines the person works at with that
 * code beside what each is built from.
 *
 * A machine's node says the commit its system was built from
 * (built-from.ts) and nothing of the harness, which is laid apart: a
 * session runs the harness it loaded until it reloads. Every presence
 * says what its session runs and when that code was loaded
 * (presence-code.ts), and a presence is read on every machine of the
 * realm, so which code lives on a machine is counted from them here
 * with nothing asked of anyone.
 *
 * Only a living session counts: a parked one runs nothing until it is
 * woken, and then loads what its install holds by then. Only a whole
 * commit counts, as a build that says what it was made from gives:
 * the name of a folder is no commit a host can be asked of. A
 * presence left by a session that died without ending counts until
 * it is swept, which nothing here can tell from a living one's.
 *
 * What a count of a hypha's landings is held against is said here
 * too ({@link reachKept}), for the two that ask a node at the moment
 * they count: a session's own end and its flow reading.
 */

import { join } from "node:path";
import { thisMachine } from "../internal/machine/machine.ts";
import { stateDir } from "../internal/paths.ts";
import {
	type BuiltFrom,
	builtFromAt,
	type CodeRun,
	machinesSocket,
} from "./built-from.ts";
import { trunkHeldDir } from "./looks/trunk-held.ts";
import type { ReachKept } from "./own-record.ts";
import { createPresences, type Presence } from "./presence.ts";

/** A commit as a session says the one it runs, whole. */
const COMMIT = /^[0-9a-f]{40}$/;

/** What of a presence says which code its session runs, and where. */
export type RunSaid = Pick<
	Presence,
	"state" | "code" | "machine" | "relayedFrom"
>;

/** The machine a presence's session runs on, where `here` is this one. */
function machineOf(presence: RunSaid, here: string): string {
	return presence.relayedFrom ?? presence.machine ?? here;
}

/**
 * The commits of the harness that the living sessions among
 * `presences` run, by the machine each runs on, with when the first
 * session on it loaded each. A session with no machine named runs on
 * `here`.
 */
export function codeRunOn(
	presences: readonly RunSaid[],
	here: string,
): Map<string, CodeRun[]> {
	const run = new Map<string, Map<string, number>>();
	for (const presence of presences) {
		const code = presence.code;
		if (presence.state === "parked" || code === undefined) continue;
		if (!COMMIT.test(code.runs)) continue;
		const loaded = Date.parse(code.loaded ?? code.since);
		if (!Number.isFinite(loaded)) continue;
		const machine = machineOf(presence, here);
		const commits = run.get(machine) ?? new Map<string, number>();
		const first = commits.get(code.runs);
		commits.set(
			code.runs,
			first === undefined ? loaded : Math.min(first, loaded),
		);
		run.set(machine, commits);
	}
	return new Map(
		[...run].map(([machine, commits]) => [
			machine,
			[...commits].map(([commit, loaded]) => ({ commit, loaded })),
		]),
	);
}

/**
 * Each of `built` with the code its living sessions run, as
 * `presences` say it: none beside a machine where no living session
 * says a whole commit.
 */
export function withCodeRun(
	built: readonly BuiltFrom[],
	presences: readonly RunSaid[],
	here: string,
): BuiltFrom[] {
	const run = codeRunOn(presences, here);
	return built.map((one) => {
		const code = run.get(one.machine);
		return code === undefined ? one : { ...one, code };
	});
}

/**
 * The machines of the realm that say what they are built from, as the
 * node at `socket` tells them, each with the code its living sessions
 * run as this machine's presences say it; nothing when no node
 * answers.
 */
export async function machinesRunAt(
	socket: string | undefined = machinesSocket(),
	patience?: number,
): Promise<BuiltFrom[] | undefined> {
	const built = await builtFromAt(socket, patience);
	if (built === undefined || built.length === 0) return built;
	const presences = await createPresences(
		join(stateDir("mesh-workflow"), "presence"),
	)
		.listed()
		.catch(() => []);
	return withCodeRun(built, presences, thisMachine());
}

/**
 * What a count of a hypha's landings is held against: the builds
 * `built` says the realm's machines run, each with the code its living
 * sessions run as the seal reads it, with the folder `trunkHeld` keeps
 * what each holds of a trunk in. Nothing where no node answers or the
 * ask fails, so that what was merged and reached no machine goes
 * unsaid rather than counted as none.
 */
export async function reachKept(
	built: () => Promise<readonly BuiltFrom[] | undefined> = () =>
		machinesRunAt(),
	trunkHeld: string = trunkHeldDir(),
): Promise<ReachKept | undefined> {
	const said = await built().catch(() => undefined);
	return said === undefined ? undefined : { trunkHeld, built: said };
}
