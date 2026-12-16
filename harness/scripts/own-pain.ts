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
 * NAME is the program's, of letters, digits and `. _ -` alone. The
 * words are fixed words of the program's own, never output passed
 * through: their first six are kept, with what differs from one time
 * to the next made alike and no quote mark left in them, and a
 * session is told them. Five alike in a day are sore, and the next
 * session on the machine to end a call is told to put the pain to the
 * network, since a program can put nothing.
 *
 * It keeps the line where the account and realm it runs as keep
 * theirs, so it runs as the account whose sessions are to be told and
 * with their realm in its environment: as root, or where the folder
 * is another account's, it keeps nothing. It says where the line was
 * kept, or on standard error why it was not, and exits 0 either way,
 * 2 only where it was asked wrongly: a program's own work never fails
 * on its count. A node that can't load it exits otherwise, so a unit
 * calls it where its failure is ignored.
 *
 * A session told of a sore pain that was its own doing, as where a
 * clock of its own cut its calls short, says so in place of a need:
 *
 *   node scripts/own-pain.ts mine pain-0123456789 WHY…
 *
 * The signature is the one it was told, and WHY a few words, kept as
 * a pain's own are. The word is kept in the pain's mark, nothing more
 * is said of the pain while the mark lasts, and the day counts it
 * apart from a pain put and a pain left. It exits as `met` does.
 *
 * The daily measure takes the same count as a section, a row for each
 * of the whole UTC days before it is made ({@link painsSection}), so
 * the machine says each morning, with no cell asking, how many of the
 * pains that went sore on it a session put to the network and how
 * soon.
 */

import { stat } from "node:fs/promises";
import { type PainDay, painDay } from "../lib/internal/pain/day.ts";
import {
	PROGRAM,
	PROGRAM_NAMED,
	painsFolder,
} from "../lib/internal/pain/kept.ts";
import { SIGN, signatureWords, signOf } from "../lib/internal/pain/met.ts";
import {
	countProgramPain,
	markKept,
	type Owned,
	PROGRAM_LINES_AN_HOUR,
	PROGRAM_SORE_A_DAY,
	painOwn,
} from "../lib/internal/pain/sore.ts";
import { keepPainMove, soreWhy } from "../lib/internal/pain/strained.ts";
import { count } from "../lib/ui/count.ts";

/** A clock time of an ISO time, to the minute, in UTC. */
const clock = (at: string) => `${at.slice(11, 16)}Z`;

/** What became of one pain found sore, as its line says it. */
function becameOf(one: PainDay["found"][number]): string {
	if (one.putAt !== undefined) {
		return `put ${clock(one.putAt)} to ${one.to?.join(", ") || "a cell"}, ${one.minutes} min after its first call`;
	}
	if (one.ownAt !== undefined) {
		return `its own doing, said ${clock(one.ownAt)} by the session told: «${one.why}»`;
	}
	return `not put, ${count(one.told, "session")} told`;
}

/** What a day comes to, as lines a person reads. */
export function describeDay(day: PainDay): string[] {
	if (day.met === 0 && day.found.length === 0) {
		return [`${day.day}: no call refused or failed on this machine.`];
	}
	const lines = [
		`${day.day}: ${count(day.met - day.programs, "call")} in ${count(day.sessions, "session")} met a pain${
			day.programs === 0
				? ""
				: ` and programs said ${day.programs} of their own`
		}: ${day.refused} refused, ${day.failed} failed, in ${count(day.signatures, "way")}.`,
	];
	const unput = day.found.length - day.put - day.own;
	lines.push(
		day.found.length === 0
			? "None went sore."
			: `${day.found.length} went sore; ${day.put} put to the network by a session${
					day.medianMinutes === undefined
						? ""
						: `, a median ${Math.round(day.medianMinutes)} min after the first call`
				}${
					day.own === 0
						? ""
						: `; ${day.own} said its own doing by the session told`
				}; ${unput} not put.`,
	);
	for (const one of day.found) {
		lines.push(
			`  sore ${clock(one.soreAt)}  ${one.tool}  «${one.words}»  ${becameOf(one)}  ${one.sign}`,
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
	return `| ${day.day} | ${day.met - day.programs} | ${day.sessions} | ${day.programs} | ${day.signatures} | ${day.found.length} | ${day.put} | ${day.found.length - day.put - day.own} | ${median} | ${day.own} |`;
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
	const own = counted.reduce((sum, day) => sum + day.own, 0);
	const met = counted.reduce((sum, day) => sum + day.met, 0);
	const owned =
		own === 0
			? ""
			: `, and ${own} the session told said ${own === 1 ? "was" : "were"} its own doing`;
	const summed =
		met === 0 && sore === 0
			? "Nothing was kept as refused or failed in these days: no session or program here met a pain, or none ran a harness that reads them."
			: `Of ${count(sore, "pain")} that went sore, ${put} ${put === 1 ? "was" : "were"} put to the network by a session, with nobody watching${owned}; the aim is each of them, in minutes.`;
	return [
		"## Pains This Machine Read on Itself",
		"",
		"The calls this machine's sessions had refused or failed and the pains its programs said of themselves, by UTC day, each kept as it happened. A pain is sore at five alike in a day. The session whose call made it so, or for a program's pain the next session to end a call, is told to put it to the network as a need, or to say it was its own doing where no cell has a cause to mend.",
		"",
		summed,
		"",
		"| Day | Calls | Sessions | Said by programs | Ways | Went sore | Put | Not put | Median minutes to put | Its own doing |",
		"| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |",
		...counted.map(row),
		"",
	].join("\n");
}

/** What a program's own name reads as at its door. */
const NAME = /^[A-Za-z0-9_.-]{1,60}$/u;

/**
 * What is taken out of a program's words: a quote mark left with no
 * pair, which would end the quoting a session is told them in, and
 * the marks that are no width or turn a line about, which hide what
 * a line says.
 */
const NO_WORD = /[«»`"\u200b-\u200f\u2028-\u202f\u2060-\u2069\ufeff]/gu;

/**
 * The six words kept of what a program said of its pain, or a session
 * of why a pain was its own: made alike again once the marks are out,
 * as a line read back is held to.
 */
function plainWords(said: string): string {
	return signatureWords(signatureWords(said).replace(NO_WORD, ""));
}

/**
 * Why this account can keep no line in `folder` that its sessions
 * would read, or nothing where it can: root's files there are ones
 * the sessions can't use, and a folder another account owns is not
 * this one's.
 */
async function notOurs(
	folder: string,
	uid: number | undefined,
): Promise<string | undefined> {
	if (uid === 0) {
		return "run as root it would leave files the sessions can't use";
	}
	const owner = await stat(folder).then(
		(found) => found.uid,
		() => undefined,
	);
	return uid === undefined || owner === undefined || owner === uid
		? undefined
		: `${folder} is another account's`;
}

/** Keep the pain a program says of itself, and answer the exit code. */
async function said(
	argv: readonly string[],
	say: (line: string) => void,
	now: Date,
	uid: number | undefined,
): Promise<number> {
	const [kind, name, ...rest] = argv;
	const words = plainWords(rest.join(" "));
	if (
		(kind !== "refused" && kind !== "failed") ||
		name === undefined ||
		!NAME.test(name) ||
		words === ""
	) {
		console.error(
			"own-pain: say a program's pain as `met refused|failed NAME WORDS…`, NAME of letters, digits and . _ - alone.",
		);
		return 2;
	}
	const folder = painsFolder();
	const tool = `${PROGRAM_NAMED}${name}`;
	const sign = signOf(kind, tool, words);
	const lost = (why: string) => {
		console.error(`own-pain: ${sign} not kept: ${why}.`);
		return 0;
	};
	const barred = await notOurs(folder, uid);
	if (barred !== undefined) {
		return lost(
			`${barred}; run it as the account whose sessions are to be told`,
		);
	}
	const became = await countProgramPain(folder, {
		kind,
		tool,
		words,
		sign,
		at: now.toISOString(),
		session: PROGRAM,
	});
	if (became.paced) {
		return lost(
			`the programs here said ${PROGRAM_LINES_AN_HOUR} pains in the hour, the most the count takes`,
		);
	}
	if (!became.kept) return lost(`${folder} would not take the line`);
	const kept = `${sign} said, kept in ${folder}`;
	if (became.unmarked) {
		say(
			`${kept}; sore, and marked for no session: ${PROGRAM_SORE_A_DAY} programs' pains went sore here in the day already.`,
		);
	} else if (became.sore === undefined) {
		say(`${kept}.`);
	} else {
		await keepPainMove(
			became.sore,
			{ moved: "stands", why: soreWhy(became.sore) },
			now.getTime(),
		);
		say(
			`${kept}, and sore at ${became.sore.met} in a day: the next session here to end a call is told to put it to the network.`,
		);
	}
	return 0;
}

/** Why a word that a pain was a session's own doing was not kept. */
const NOT_OWN: Record<Exclude<Owned, "own">, string> = {
	unmarked: "no pain of that signature is marked sore here",
	untold: "no session here was told of it",
	put: "a session put it to the network already",
};

/** Keep a told session's word that a pain was its own doing. */
async function owned(
	argv: readonly string[],
	say: (line: string) => void,
	now: Date,
): Promise<number> {
	const [sign, ...rest] = argv;
	const why = plainWords(rest.join(" "));
	if (sign === undefined || !SIGN.test(sign) || why === "") {
		console.error(
			"own-pain: say a pain you were told of was your own doing as `mine pain-0123456789 WHY…`, the signature as you were told it and why in a few words.",
		);
		return 2;
	}
	const folder = painsFolder();
	const before = await markKept(folder, sign);
	const became = await painOwn(folder, sign, { at: now.toISOString(), why });
	if (became !== "own") {
		console.error(
			`own-pain: ${sign} not kept as a session's own doing: ${NOT_OWN[became]}.`,
		);
		return 0;
	}
	// The first word is the one kept; one after it says nothing new.
	if (before !== undefined && before.own === undefined) {
		await keepPainMove(
			before,
			{
				moved: "unneeded",
				why: "the session told of it said it was its own doing",
			},
			now.getTime(),
		);
	}
	say(
		`${sign} kept as the told session's own doing: nothing more is said of it while its mark lasts.`,
	);
	return 0;
}

/**
 * Read the day `argv` names, print it, and answer the exit code; or,
 * after `met`, keep the pain a program says of itself, and after
 * `mine`, a told session's word that a pain was its own doing.
 */
export async function main(
	argv: readonly string[],
	say: (line: string) => void = (line) => console.log(line),
	now: Date = new Date(),
	uid: number | undefined = process.getuid?.(),
): Promise<number> {
	if (argv[0] === "met") return said(argv.slice(1), say, now, uid);
	if (argv[0] === "mine") return owned(argv.slice(1), say, now);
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

// Node's own word for having been started on this file, as the scripts
// beside this one ask it. The path node was given is never compared:
// every program is given it through the link to the harness in use, and
// compared with where the file really is, a program's pain said through
// that link was kept nowhere while the command still exited 0.
if (import.meta.main) process.exitCode = await main(process.argv.slice(2));
