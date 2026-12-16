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
 *
 * A program with no session in it says its own pain into the same
 * count, as it happens, by its kind, its own name and what it would
 * tell a person:
 *
 *   node scripts/own-pain.ts met failed NAME WORDS…
 *
 * NAME is the program's, of letters, digits and `. _ : -` alone. The
 * words are kept as a session's are, their first six with what
 * differs from one time to the next made alike. Five alike in a day
 * are sore, and the next session on the machine to end a call is told
 * to put the pain to the network, since a program can put nothing. It
 * runs as the account whose sessions are to read it, and exits 0
 * whatever became of the line, 2 only where it was asked wrongly: a
 * program's own work never fails on its count.
 *
 * The daily measure takes the same count as a section, a row for each
 * of the whole UTC days before it is made ({@link painsSection}), so
 * the machine says each morning, with no cell asking, how many of the
 * pains that went sore on it a session put to the network and how
 * soon.
 */

import { pathToFileURL } from "node:url";
import { type PainDay, painDay } from "../lib/internal/pain/day.ts";
import { PROGRAM, painsFolder } from "../lib/internal/pain/kept.ts";
import { signatureWords, signOf, TOOL } from "../lib/internal/pain/met.ts";
import { countProgramPain } from "../lib/internal/pain/sore.ts";
import { keepPainMove, soreWhy } from "../lib/internal/pain/strained.ts";
import { count } from "../lib/ui/count.ts";

/** A clock time of an ISO time, to the minute, in UTC. */
const clock = (at: string) => `${at.slice(11, 16)}Z`;

/** What a day comes to, as lines a person reads. */
export function describeDay(day: PainDay): string[] {
	if (day.met === 0 && day.found.length === 0) {
		return [`${day.day}: no call refused or failed on this machine.`];
	}
	const lines = [
		`${day.day}: ${count(day.met, "call")} in ${count(day.sessions, "session")} met a pain: ${day.refused} refused, ${day.failed} failed, in ${count(day.signatures, "way")}.${
			day.programs === 0
				? ""
				: ` ${day.programs} of them a program said of itself.`
		}`,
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
			`  ${String(kind.met).padStart(4)}  ${kind.sessions === 0 ? "by a program" : `in ${count(kind.sessions, "session")}`}  ${kind.kind}  ${kind.tool}  «${kind.words}»`,
		);
	}
	return lines;
}

const DAY_MS = 24 * 60 * 60_000;

/** One day's row of the measure's table. */
function row(day: PainDay): string {
	const median =
		day.medianMinutes === undefined
			? "none"
			: String(Math.round(day.medianMinutes));
	return `| ${day.day} | ${day.met} | ${day.sessions} | ${day.signatures} | ${day.found.length} | ${day.put} | ${day.found.length - day.put} | ${median} |`;
}

/**
 * The count as one section of the daily measure: a row for each of
 * the `days` whole UTC days before `now`, oldest first, read from the
 * `folder` this machine's sessions keep their pains in. Reading it
 * throws nothing: a folder that isn't there is days of none.
 */
export async function painsSection(
	now: number,
	days: number,
	folder: string = painsFolder(),
): Promise<string> {
	const counted: PainDay[] = [];
	for (let back = days; back >= 1; back -= 1) {
		const named = new Date(now - back * DAY_MS).toISOString().slice(0, 10);
		const day = await painDay(folder, named);
		if (day !== undefined) counted.push(day);
	}
	const sore = counted.reduce((sum, day) => sum + day.found.length, 0);
	const put = counted.reduce((sum, day) => sum + day.put, 0);
	const met = counted.reduce((sum, day) => sum + day.met, 0);
	const said =
		met === 0 && sore === 0
			? "No call was kept as refused or failed in these days: no session here met one, or none ran a harness that reads them."
			: `Of ${count(sore, "pain")} that went sore, ${put} ${put === 1 ? "was" : "were"} put to the network by a session that met ${put === 1 ? "it" : "them"}, with nobody watching; the aim is each of them, in minutes.`;
	return [
		"## Pains This Machine Read on Itself",
		"",
		"The calls this machine's sessions had refused or failed, by UTC day, as each session kept them when the call ended. A pain is sore at five calls refused or failed the same way in a day, and the session whose call made it so is told to put it to the network as a need.",
		"",
		said,
		"",
		"| Day | Calls | Sessions | Ways | Went sore | Put | Not put | Median minutes to put |",
		"| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |",
		...counted.map(row),
		"",
	].join("\n");
}

/** Keep the pain a program says of itself, and answer the exit code. */
async function said(
	argv: readonly string[],
	say: (line: string) => void,
	now: Date,
): Promise<number> {
	const [kind, name, ...rest] = argv;
	const words = signatureWords(rest.join(" "));
	if (
		(kind !== "refused" && kind !== "failed") ||
		name === undefined ||
		!TOOL.test(name) ||
		words === ""
	) {
		console.error(
			"own-pain: say a program's pain as `met refused|failed NAME WORDS…`, NAME of letters, digits and . _ : - alone.",
		);
		return 2;
	}
	const sign = signOf(kind, name, words);
	const sore = await countProgramPain(painsFolder(), {
		kind,
		tool: name,
		words,
		sign,
		at: now.toISOString(),
		session: PROGRAM,
	});
	if (sore === undefined) {
		say(`${sign} said.`);
		return 0;
	}
	await keepPainMove(
		sore,
		{ moved: "stands", why: soreWhy(sore) },
		now.getTime(),
	);
	say(
		`${sign} said, and sore at ${sore.met} in a day: the next session here to end a call is told to put it to the network.`,
	);
	return 0;
}

/**
 * Read the day `argv` names, print it, and answer the exit code; or,
 * after `met`, keep the pain a program says of itself.
 */
export async function main(
	argv: readonly string[],
	say: (line: string) => void = (line) => console.log(line),
	now: Date = new Date(),
): Promise<number> {
	if (argv[0] === "met") return said(argv.slice(1), say, now);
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
