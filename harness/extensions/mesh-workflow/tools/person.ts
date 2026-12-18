/**
 * What waits on the person, read for a session: every cell's want of
 * him, as the map and the CLI read it, and his look list. It only reads.
 * What acts in his name (going to a cell, opening or clearing a look) is
 * the /needs command he types (needs-command.ts), never a tool the model
 * calls, so no agent answers or clears anything as him.
 *
 * What he said from outside his windows is kept by the node he spoke
 * through, on his own machine, and sent over no link. A machine that
 * names a worker socket runs sessions for him away from it, and its
 * node answers no ask for those words: there that part is said in one
 * line as what is so, never as a read that failed, and the rest of
 * what waits stands (KP0L6A, 16 December).
 *
 * The to-dos sessions say in their presences are read from the node
 * too, on every machine alike (lib/mesh/person-to-dos.ts), less those
 * the person's word stands on: one given in a pi window, kept in a
 * file here (lib/mesh/to-dos-put-off.ts), or one the desktop's to-do
 * daemon tells of, where this machine has one
 * (lib/mesh/to-do-desk.ts). A machine with no such daemon lists them
 * all the same.
 *
 * The same list of the node's sessions says which of them it holds
 * only a relayed record of: an ask of such a session is answered on
 * the machine it runs on, so it is read as answered there and holds
 * no answer to give here (lib/mesh/relayed-sessions.ts).
 */

import { stat } from "node:fs/promises";
import { join } from "node:path";
import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { stateDir } from "../../../lib/internal/paths.ts";
import { isRecord } from "../../../lib/internal/record.ts";
import { questAddress } from "../../../lib/mesh/address.ts";
import {
	type Look,
	standingLooksListed,
} from "../../../lib/mesh/looks/looks.ts";
import {
	NEEDS_COMMAND,
	type Need,
	needsFrom,
	unreadNeeds,
} from "../../../lib/mesh/needs.ts";
import { nodesMycelium } from "../../../lib/mesh/nodes-program.ts";
import { oneLine } from "../../../lib/mesh/one-line.ts";
import {
	type PersonToDo,
	toDosListed,
} from "../../../lib/mesh/person-to-dos.ts";
import {
	answeredElsewhere,
	relayedSessions,
} from "../../../lib/mesh/relayed-sessions.ts";
import {
	SAID_COMMAND,
	type SaidTo,
	saidFrom,
	unreadSaid,
} from "../../../lib/mesh/said-to.ts";
import { SESSIONS_COMMAND } from "../../../lib/mesh/sessions-listed.ts";
import {
	type AskDesk,
	type Desk,
	deskAt,
	deskRead,
	deskTells,
} from "../../../lib/mesh/to-do-desk.ts";
import { wordStands, wordsKept } from "../../../lib/mesh/to-dos-put-off.ts";
import {
	everyWaitingOff,
	verdictsFile,
	verdictsOff,
	type WaitingItem,
	withVerdicts,
} from "../../../lib/mesh/waiting.ts";
import { workerSocket } from "../../../lib/mesh/worker-socket.ts";
import { LOOK_SAID } from "../look-want.ts";
import { lastedText } from "./said.ts";

/** How long the node's listing of cells may take to answer. */
const NEEDS_TIMEOUT_MS = 20_000;

/** The most of a refusal's words said back. */
const MOST_REFUSAL = 200;

/** How far back what the person said is read, and the most of it shown. */
const SAID_WITHIN_MS = 24 * 60 * 60 * 1000;
const MOST_SAID = 10;

/**
 * The most of what the person said that a model is shown of each thing,
 * since every session's model may read it: enough to place it, never a
 * whole message he wrote for one session alone.
 */
const MOST_SAID_SHOWN = 80;

/** The cells needing the person, or why they couldn't be read. */
export type NeedsRead = Read<{ readonly needs: readonly Need[] }>;

/** What the node gave, or why it couldn't be read. */
export type Read<T> =
	| ({ readonly ok: true } & T)
	| { readonly ok: false; readonly reason: string };

/**
 * What the person said to sessions lately, or why it couldn't be read;
 * `elsewhere` where this machine's node keeps no such record at all.
 */
export type SaidRead =
	| { readonly ok: true; readonly said: readonly SaidTo[] }
	| {
			readonly ok: false;
			readonly reason: string;
			readonly elsewhere?: true;
	  };

/**
 * What a session is told on a machine whose node keeps no record of
 * what the person said from outside their windows.
 */
export const SAID_KEPT_ELSEWHERE =
	"This machine's node keeps no record of what the person said from outside their windows: that is kept and read on their own machine.";

/** The same, said to the person in the window they are in. */
export const YOU_SAID_ELSEWHERE =
	"This machine's node keeps no record of what you said from outside your windows: that is kept and read on your own machine.";

/** The looks standing on the person's list, or why they couldn't be read. */
export type LooksRead = Read<{ readonly looks: readonly Look[] }>;

/**
 * What the quests have waiting on the person, as Needs You shows it,
 * ready first, or why it couldn't be read.
 */
export type AsksRead = Read<{ readonly asks: readonly WaitingItem[] }>;

/**
 * The to-dos sessions have waiting on the person, ready first, or why
 * they couldn't be read.
 */
export type ToDosRead = Read<{
	readonly toDos: readonly PersonToDo[];
	/** How many more the person's word stands on, done or put off. */
	readonly answered: number;
	/** What this machine's to-do daemon tells of each, where one answers. */
	readonly desk?: Desk;
}>;

/** Where the person's word on a to-do is kept and given on this machine. */
export interface ToDosAt {
	/** The file their word given in a pi window is kept in. */
	readonly words?: string;
	/** What asks this machine's to-do daemon, where it may have one. */
	readonly desk?: AskDesk;
}

/**
 * Where this machine keeps the person's word on a to-do given in a pi
 * window, under the harness's own state, and what asks its to-do
 * daemon, which answers nothing on a machine with none.
 */
export function toDosHere(env: NodeJS.ProcessEnv = process.env): ToDosAt {
	return {
		words: join(stateDir("to-dos"), "words.json"),
		desk: deskAt(env),
	};
}

/**
 * What waits on the person: the cells' wants, his look list, what he
 * said, the to-dos sessions say, and, where it was asked for, what the
 * quests have waiting.
 */
export interface WhatWaits {
	readonly needs: NeedsRead;
	readonly looks: LooksRead;
	readonly said: SaidRead;
	readonly toDos?: ToDosRead;
	readonly asks?: AsksRead;
}

/** Where the quests keep what waits on the person, and which have ended. */
export interface AsksFrom {
	readonly folder: string;
	ended(quest: string): boolean;
}

/** Whether what the person said is kept on another machine than this. */
function saidElsewhere(said: SaidRead): boolean {
	return !said.ok && said.elsewhere === true;
}

/**
 * Whether every part of what waits was read: what the person said
 * counts as read where this machine's node keeps none of it.
 */
export function whollyRead(waits: WhatWaits): boolean {
	return (
		waits.needs.ok &&
		waits.looks.ok &&
		(waits.said.ok || saidElsewhere(waits.said)) &&
		(waits.toDos?.ok ?? true) &&
		(waits.asks?.ok ?? true)
	);
}

/**
 * Read what every quest has waiting on the person, as the launcher's
 * Needs You shows it once swept: what the daemon found done and what
 * an ended quest left are left out, ready first, then oldest first.
 */
export async function asksRead(from: AsksFrom): Promise<AsksRead> {
	try {
		const [every, verdicts] = await Promise.all([
			everyWaitingOff(from.folder),
			verdictsOff(verdictsFile(from.folder)),
		]);
		const asks = every
			.filter(({ quest }) => !from.ended(quest))
			.flatMap(({ quest, items }) => withVerdicts(quest, items, verdicts).items)
			.sort(
				(a, b) =>
					Number(b.ready) - Number(a.ready) ||
					(a.raisedAt ?? "").localeCompare(b.raisedAt ?? ""),
			);
		return { ok: true, asks };
	} catch (error) {
		return { ok: false, reason: oneLine(String(error)) };
	}
}

/** Run `mycelium` with `args`, answering its output or why it gave none. */
async function myceliumSays(
	exec: ExtensionAPI["exec"],
	args: readonly string[],
	signal: AbortSignal | undefined,
): Promise<Read<{ readonly stdout: string }>> {
	try {
		// Run from the root, as lib/mesh runs it, since a session's folder
		// may be a tree a sweep has taken.
		const ran = await exec(nodesMycelium(), [...args], {
			timeout: NEEDS_TIMEOUT_MS,
			cwd: "/",
			...(signal ? { signal } : {}),
		});
		// pi's exec answers a run its clock killed with code 0, its output
		// torn, so being killed is a failure whatever the code says.
		if (ran.killed) {
			return {
				ok: false,
				reason: `mycelium ${args[0]} was stopped before it answered, after at most ${NEEDS_TIMEOUT_MS / 1000} s`,
			};
		}
		if (ran.code !== 0) {
			const said = oneLine(ran.stderr).slice(0, MOST_REFUSAL);
			return {
				ok: false,
				reason: `mycelium ${args[0]} ended ${ran.code}${said ? `: ${said}` : ""}`,
			};
		}
		return { ok: true, stdout: ran.stdout };
	} catch (error) {
		return {
			ok: false,
			reason: `mycelium couldn't be run: ${oneLine(String(error))}`,
		};
	}
}

/** Why `command`'s answer couldn't be read, when none of its lines reads. */
function unreadReason(command: string, unread: string): string {
	return `mycelium ${command} answered nothing this harness reads: ${oneLine(unread).slice(0, MOST_REFUSAL)}`;
}

/** Read every cell needing the person from the machine's node. */
export async function needsRead(
	exec: ExtensionAPI["exec"],
	signal?: AbortSignal,
): Promise<NeedsRead> {
	const read = await myceliumSays(exec, NEEDS_COMMAND, signal);
	if (!read.ok) return read;
	const unread = unreadNeeds(read.stdout);
	if (unread !== undefined) {
		return { ok: false, reason: unreadReason("cells", unread) };
	}
	return { ok: true, needs: needsFrom(read.stdout) };
}

/**
 * Read what the person said to sessions in the last day, from the node.
 * Where the node gives none and `env` names a worker socket, the read
 * says the record is kept elsewhere: such a node answers no such ask,
 * so nothing there failed.
 */
export async function saidRead(
	exec: ExtensionAPI["exec"],
	now: number,
	signal?: AbortSignal,
	env: NodeJS.ProcessEnv = process.env,
): Promise<SaidRead> {
	const read = await myceliumSays(exec, SAID_COMMAND, signal);
	if (!read.ok) {
		return workerSocket(env) === undefined
			? read
			: { ...read, elsewhere: true };
	}
	const unread = unreadSaid(read.stdout);
	if (unread !== undefined) {
		return { ok: false, reason: unreadReason("said", unread) };
	}
	return {
		ok: true,
		said: saidFrom(read.stdout, now - SAID_WITHIN_MS, MOST_SAID),
	};
}

/** The node's list of its sessions as it printed it, or why it gave none. */
type SessionsRead = Read<{ readonly stdout: string }>;

/**
 * The to-dos every session says it has waiting on the person, in the
 * node's list of its sessions as `sessions` read it, less those their
 * word stands on: in the file `at` names, or as this machine's to-do daemon tells
 * it. No daemon, or one that answers nothing, takes none off the list
 * and fails nothing.
 */
async function toDosRead(
	sessions: Promise<SessionsRead>,
	at: ToDosAt = {},
): Promise<ToDosRead> {
	const [read, desk] = await Promise.all([
		sessions,
		at.desk ? deskRead(at.desk).catch(() => undefined) : undefined,
	]);
	if (!read.ok) return read;
	const listed = toDosListed(read.stdout);
	if (listed === undefined) {
		return {
			ok: false,
			reason: unreadReason("sessions", read.stdout.slice(0, MOST_REFUSAL)),
		};
	}
	// A file that can't be read hides nothing: every to-do is listed.
	const kept = at.words === undefined ? undefined : wordsKept(at.words);
	const toDos = listed.filter((one) => {
		const told = deskTells(desk, one);
		if (told?.done || told?.putOff) return false;
		return !(kept && wordStands(kept, one.key, one.toDo));
	});
	return {
		ok: true,
		toDos,
		answered: listed.length - toDos.length,
		...(desk ? { desk } : {}),
	};
}

/**
 * `needs`, each ask of a session the node holds only a relayed record
 * of said as answered on that session's machine. Where the node's
 * sessions can't be read, every ask stands as it was listed.
 */
function elsewhereSaid(needs: NeedsRead, sessions: SessionsRead): NeedsRead {
	if (!needs.ok || !sessions.ok) return needs;
	const relayed = relayedSessions(sessions.stdout);
	return relayed === undefined
		? needs
		: { ok: true, needs: answeredElsewhere(needs.needs, relayed) };
}

/**
 * `toDos` without those `asks` lists already: a to-do of a session on
 * this machine is in its quest's file here too, and is said once.
 */
function besideAsks(toDos: ToDosRead, asks: AsksRead | undefined): ToDosRead {
	if (!toDos.ok || !asks?.ok) return toDos;
	const filed = new Set(asks.asks.map((ask) => `${ask.quest}:${ask.id}`));
	return {
		...toDos,
		toDos: toDos.toDos.filter((one) => !filed.has(one.key)),
	};
}

/**
 * Read the looks standing in `folder`: none when there is no folder yet,
 * and a failure when this session keeps none or it can't be read, so an
 * unread list never reads as an empty one.
 */
export async function looksRead(
	folder: string | undefined,
): Promise<LooksRead> {
	if (folder === undefined) {
		return { ok: false, reason: "this session keeps no look list" };
	}
	try {
		await stat(folder);
	} catch (error) {
		if (isRecord(error) && error.code === "ENOENT") {
			return { ok: true, looks: [] };
		}
		return {
			ok: false,
			reason: oneLine(String(error)),
		};
	}
	return { ok: true, looks: await standingLooksListed(folder) };
}

/**
 * Read what waits on the person: the cells' wants, the looks in
 * `looks`, what he said, the to-dos sessions say, and, given `asks`,
 * what the quests have waiting. `env` says whether this machine names
 * a worker socket, and `toDos` where his word on a to-do is kept here.
 */
export async function whatWaits(
	exec: ExtensionAPI["exec"],
	looks: string | undefined,
	now: number = Date.now(),
	signal?: AbortSignal,
	asks?: AsksFrom,
	env: NodeJS.ProcessEnv = process.env,
	toDos: ToDosAt = {},
): Promise<WhatWaits> {
	// The node's sessions are read once, for the to-dos they say and for
	// which of them the node holds only a relayed record of.
	const cells = needsRead(exec, signal);
	const sessions = myceliumSays(exec, SESSIONS_COMMAND, signal);
	const [needs, said, standing, asked, toDo] = await Promise.all([
		cells,
		saidRead(exec, now, signal, env),
		looksRead(looks),
		asks ? asksRead(asks) : undefined,
		toDosRead(sessions, toDos),
	]);
	return {
		needs: elsewhereSaid(needs, await sessions),
		looks: standing,
		said,
		toDos: besideAsks(toDo, asked),
		...(asked ? { asks: asked } : {}),
	};
}

/**
 * What waits, as a model is shown it: each thing the person said held
 * to its start, since any session's model may read it.
 */
export function forAModel(waits: WhatWaits): WhatWaits {
	if (!waits.said.ok) return waits;
	return {
		...waits,
		said: {
			ok: true,
			said: waits.said.said.map((one) => {
				// By code point, so a cut never splits a surrogate pair.
				const points = [...one.text];
				return {
					...one,
					text:
						points.length > MOST_SAID_SHOWN
							? `${points.slice(0, MOST_SAID_SHOWN).join("")}...`
							: one.text,
				};
			}),
		},
	};
}

/**
 * The records a stored answer cites, each saying what it is. A need's
 * record names when its session began `sessionSince`, so a model that
 * queries one never reads that time as how long the ask has waited.
 */
export function waitingRecords(waits: WhatWaits): readonly unknown[] {
	return [
		...(waits.needs.ok ? waits.needs.needs : []).map(({ since, ...need }) => ({
			type: "need",
			...need,
			...(since === undefined ? {} : { sessionSince: since }),
		})),
		...(waits.looks.ok ? waits.looks.looks : []).map((look) => ({
			type: "look",
			...look,
		})),
		...(waits.said.ok ? waits.said.said : []).map((said) => ({
			type: "said",
			...said,
		})),
		...(waits.toDos?.ok ? waits.toDos.toDos : []).map(
			({ toDo: { raisedAt: _since, ...toDo }, ...whose }) => ({
				type: "to-do",
				...toDo,
				...whose,
			}),
		),
		...(waits.asks?.ok ? waits.asks.asks : []).map((ask) => ({
			type: "ask",
			...ask,
		})),
	];
}

/**
 * One to-do a session has waiting on the person, on a line: what it
 * is, whose, and how long ago its session first raised it, which is
 * said only of one that says when. The minutes are how long the to-do
 * takes, and are said so, apart from how long it has stood.
 */
export function toDoLine(one: PersonToDo, now: number): string {
	const { toDo } = one;
	const where = one.saidOn ? ` on ${one.saidOn}` : "";
	const waited =
		one.since === undefined
			? ""
			: `, raised ${lastedText(now - Date.parse(one.since))} ago`;
	const later =
		toDo.when && toDo.when.trim().toLowerCase() !== "now" ? toDo.when : "later";
	const when = toDo.ready ? "now" : later;
	return `${toDo.title} for ${questAddress(toDo.quest)}, said by ${one.saidBy}${where}${waited} (${when}, takes ${toDo.minutes} min)`;
}

/** The to-dos sessions say, as a session reads them. */
function toDosText(toDos: ToDosRead, now: number): string[] {
	if (!toDos.ok) return [`The to-dos couldn't be read: ${toDos.reason}.`];
	const more =
		toDos.answered > 0
			? [
					`${toDos.answered} more left off: the person's word, done or put off, stands on ${toDos.answered === 1 ? "it" : "each"} until its session says it anew.`,
				]
			: [];
	if (toDos.toDos.length === 0) return ["None.", ...more];
	return [...toDos.toDos.map((one) => `- ${toDoLine(one, now)}`), ...more];
}

/** One thing a quest has waiting on the person, on a line. */
export function askLine(ask: WaitingItem): string {
	// One not ready reads later whatever its author wrote of when, and
	// one put off says why (council 000016, C).
	const when = ask.ready
		? "now"
		: ask.wasReady
			? "later, as no session runs on its hypha"
			: ask.when && ask.when.trim().toLowerCase() !== "now"
				? oneLine(ask.when)
				: "later";
	const ended = ask.owner?.state === "ended" ? ", its session ended" : "";
	return `${oneLine(ask.title)} for ${questAddress(ask.quest)} (${when}, ${ask.minutes} min${ended})`;
}

/** The line a cut view keeps last: who acts on these. */
export const ONLY_THE_PERSON_ACTS =
	"Only the person acts on these, with /needs in a pi window or in the launcher.";

/**
 * What a view of `waits` ends on, kept whole however many of its lines
 * are cut: who acts on these, under the line that says this machine's
 * node keeps nothing of what the person said, where that is so. The
 * line stands here since a long list of cells cut it from the view.
 */
export function waitsTrailer(waits: WhatWaits): string {
	return saidElsewhere(waits.said)
		? `${SAID_KEPT_ELSEWHERE}\n${ONLY_THE_PERSON_ACTS}`
		: ONLY_THE_PERSON_ACTS;
}

/** One thing the person said, and how it stands, on a line. */
export function saidLine(said: SaidTo, now: number): string {
	const where = said.machine ? ` on ${said.machine}` : "";
	return `to ${said.address}${where}, ${lastedText(now - Date.parse(said.at))} ago: ${said.text || "(an act)"} (${said.standing})`;
}

/**
 * One cell's want of the person, on a line. It says how long the ask
 * has waited only where the node's line says when the ask began: a
 * line that doesn't says no wait at all, never the age of its session,
 * which would tell the person they kept it waiting for days. An ask
 * of a session the node holds only a relayed record of says the
 * machine it is answered on, and, `unopened`, that this machine goes
 * to no window of it.
 */
export function needLine(need: Need, now: number, unopened = false): string {
	const elsewhere =
		need.answeredOn === undefined
			? ""
			: ` needs your answer · on ${need.answeredOn}${unopened ? ", not opened from here" : ""}:`;
	const where =
		need.machine && need.answeredOn === undefined ? ` on ${need.machine}` : "";
	const waited =
		need.askedSince === undefined
			? ""
			: `, waiting ${lastedText(now - Date.parse(need.askedSince))}`;
	const about = need.title ? ` (${need.title})` : "";
	// A room's look comes as a want, said as the look it is (WCJQSG, 2
	// December); the cells listing carries only its line.
	const asks = need.asks.startsWith(LOOK_SAID)
		? `shows you a look, ${need.asks.slice(LOOK_SAID.length)}`
		: need.asks || "needs you";
	return `${need.name}${where}${waited}:${elsewhere} ${asks}${about}`;
}

/** One look on the person's list, on a line. */
export function lookLine(look: Look): string {
	const why = oneLine(look.happened || look.why);
	const asks = look.asks === false ? "" : ", asks a word back";
	const from = look.address ? ` from ${look.address}` : "";
	return `${oneLine(look.title)}${from} (${look.kind}${asks}${look.state === "opened" ? ", opened" : ""})${why ? `: ${why}` : ""}`;
}

/**
 * What waits on the person, as a session reads it. Where this machine's
 * node keeps nothing of what they said, that part has no heading here:
 * the view's trailer says it ({@link waitsTrailer}).
 */
export function whatWaitsText(waits: WhatWaits, now: number): string {
	const needs = waits.needs.ok
		? waits.needs.needs.length === 0
			? ["No cell needs the person now."]
			: waits.needs.needs.map((need) => `- ${needLine(need, now)}`)
		: [`The cells couldn't be read: ${waits.needs.reason}.`];
	const looks = waits.looks.ok
		? waits.looks.looks.length === 0
			? ["Nothing is on the person's look list."]
			: waits.looks.looks.map((look) => `- [${look.id}] ${lookLine(look)}`)
		: [`The look list couldn't be read: ${waits.looks.reason}.`];
	const said = saidElsewhere(waits.said)
		? []
		: [
				"",
				"What the person said to sessions from outside their windows, newest first, and how each stands:",
				...(waits.said.ok
					? waits.said.said.length === 0
						? ["Nothing in the last day."]
						: waits.said.said.map((one) => `- ${saidLine(one, now)}`)
					: [`What the person said couldn't be read: ${waits.said.reason}.`]),
			];
	const toDos =
		waits.toDos === undefined
			? []
			: [
					"",
					"To-dos sessions have waiting on the person, ready first (each says its session, how long ago that session first raised it, and how long it takes):",
					...toDosText(waits.toDos, now),
				];
	const asks =
		waits.asks === undefined
			? []
			: [
					"",
					"What the hyphae have waiting on the person (Needs You), ready first:",
					...(waits.asks.ok
						? waits.asks.asks.length === 0
							? ["Nothing."]
							: waits.asks.asks.map((one) => `- ${askLine(one)}`)
						: [
								`What the hyphae have waiting couldn't be read: ${waits.asks.reason}.`,
							]),
				];
	return [
		"Cells needing the person, oldest session first (a wait is said only of an ask whose start the node gives):",
		...needs,
		"",
		"The person's look list, newest first:",
		...looks,
		...said,
		...toDos,
		...asks,
	].join("\n");
}
