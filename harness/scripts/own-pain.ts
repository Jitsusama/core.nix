/**
 * One UTC day of this machine's own pains: the calls its sessions had
 * refused or failed, which of them went sore, and how many of those
 * the session that met them put to the network, in how many minutes
 * from the first call. It reads the file and the marks every session
 * keeps (`lib/internal/pain/`), changing nothing, and asks no model.
 * Node runs it as it stands, stripping the types:
 *
 *   node scripts/own-pain.ts [YYYY-MM-DD] [--json]
 *
 * Without a day it reads today's, in UTC. With `--json` it prints the
 * count as one line of JSON, for a program. Exits 2 on a day that
 * names none, 0 otherwise: a machine that met nothing is a count too.
 */

import { pathToFileURL } from "node:url";
import { type PainDay, painDay } from "../lib/internal/pain/day.ts";
import { painsFolder } from "../lib/internal/pain/kept.ts";
import { count } from "../lib/ui/count.ts";

/** A clock time of an ISO time, to the minute, in UTC. */
const clock = (at: string) => `${at.slice(11, 16)}Z`;

/** What a day comes to, as lines a person reads. */
export function describeDay(day: PainDay): string[] {
	if (day.met === 0 && day.found.length === 0) {
		return [`${day.day}: no call refused or failed on this machine.`];
	}
	const lines = [
		`${day.day}: ${count(day.met, "call")} in ${count(day.sessions, "session")} met a pain: ${day.refused} refused, ${day.failed} failed, in ${count(day.signatures, "way")}.`,
	];
	const unput = day.found.length - day.put;
	lines.push(
		day.found.length === 0
			? "None went sore."
			: `${day.found.length} went sore; ${day.put} put to the network by the session that met ${day.put === 1 ? "it" : "them"}${
					day.medianMinutes === undefined
						? ""
						: `, a median ${Math.round(day.medianMinutes)} min after the first call`
				}; ${unput} not put.`,
	);
	for (const one of day.found) {
		const became =
			one.putAt === undefined
				? `not put, ${count(one.told, "session")} told`
				: `put ${clock(one.putAt)} to ${one.to?.join(", ") || "a cell"}, ${one.minutes} min after its first call`;
		lines.push(
			`  sore ${clock(one.soreAt)}  ${one.tool}  «${one.words}»  ${became}  ${one.sign}`,
		);
	}
	if (day.kinds.length > 0) lines.push("Most met:");
	for (const kind of day.kinds) {
		lines.push(
			`  ${String(kind.met).padStart(4)}  in ${count(kind.sessions, "session")}  ${kind.kind}  ${kind.tool}  «${kind.words}»`,
		);
	}
	return lines;
}

/** Read the day `argv` names, print it, and answer the exit code. */
export async function main(
	argv: readonly string[],
	say: (line: string) => void = (line) => console.log(line),
	now: Date = new Date(),
): Promise<number> {
	const json = argv.includes("--json");
	const named = argv.find((arg) => !arg.startsWith("--"));
	const day = await painDay(
		painsFolder(),
		named ?? now.toISOString().slice(0, 10),
	);
	if (day === undefined) {
		console.error(
			`own-pain: ${named} names no day. Say it as YYYY-MM-DD, in UTC.`,
		);
		return 2;
	}
	if (json) say(JSON.stringify(day));
	else for (const line of describeDay(day)) say(line);
	return 0;
}

if (import.meta.url === pathToFileURL(process.argv[1] ?? "").href) {
	process.exitCode = await main(process.argv.slice(2));
}
