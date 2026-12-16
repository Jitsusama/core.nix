/**
 * One line's road: from the words a session read as the person's to a
 * need on the mesh, or to a reason it stayed.
 *
 * A line is taken only where it was typed at the session's window or
 * said from outside it (`ownLineOf`), never a start's words, a skill's
 * name or an answer picked from a list, and never a text that holds a
 * carried line already: a need that comes back as a cell's first words
 * is not judged again, so one line makes one need. It is judged against
 * the session's mission, and where it asks beyond, its need is built
 * from the record and put through the mesh's door.
 *
 * Whatever comes of a line is said three ways and waited on by nothing:
 * to the machine's count of mechanisms that stop without a word, as a
 * custom entry in the session's own log, and, where the line asks
 * beyond, to the session. A line the harness could not judge or carry
 * is still the session's to read, as it always was.
 */

import type { CompletionRegistry } from "../../lib/completion/index.ts";
import type { Held } from "../../lib/internal/firings/kept.ts";
import { LINE_JUDGE, LINE_NEED } from "../../lib/internal/firings/line-need.ts";
import { isRecord } from "../../lib/internal/record.ts";
import { ownLineOf } from "../../lib/internal/session/own-lines.ts";
import {
	type CarriedHow,
	holdsLineNeed,
	lineNeedText,
	lineSha,
} from "../../lib/mesh/line-need.ts";
import type { NeedDoor } from "../../lib/mesh/need-door.ts";
import {
	type Complete,
	type JudgeModel,
	judgeLine,
	lightModel,
} from "./judge.ts";
import { lastSaid, type Mission } from "./mission.ts";
import type { Carries, LineNeedsSettings } from "./settings.ts";
import { toldStayed, toldWent } from "./told.ts";

/** The custom type of the entry a session's log keeps of each line judged. */
export const LINE_JUDGED = "line-judged";

/**
 * The most lines one session sends as needs in an hour. A need may
 * start a cell, so a session whose lines all read as beyond, by a
 * judge gone wrong or a paste of many, is held to what one asker may
 * start in an hour.
 */
export const NEEDS_AN_HOUR = 8;

const HOUR_MS = 60 * 60_000;

/** What a session's log keeps of a line judged. */
export interface LineJudged {
	/** When the line was read, as an ISO time. */
	readonly at: string;
	/** The sha256 of its words: the words are the line's own entry. */
	readonly sha: string;
	readonly how: CarriedHow;
	readonly verdict: "beyond" | "within" | "unjudged";
	/** The models that answered, in the order asked. */
	readonly by?: readonly string[];
	/** The words that routed the need, where it asks beyond. */
	readonly about?: string;
	/** Whether the need went. */
	readonly sent?: boolean;
	/** The id of the message that carries it, when it went. */
	readonly need?: string;
	/** The cells it reached, when it went. */
	readonly to?: readonly string[];
	/** Why it was not judged, or did not go. */
	readonly why?: string;
}

/** A line as the session read it. */
export interface Read {
	readonly words: string;
	/** When pi read it, in milliseconds since the epoch. */
	readonly at: number;
}

/** The session a line was typed to, as far as its road needs it. */
export interface Typed {
	readonly session: string;
	readonly address: string;
	readonly quest?: string;
	readonly machine: string;
	/** The session's model, which confirms what the light one would send. */
	readonly own?: JudgeModel;
	/** Every model the registry can ask now. */
	readonly available: readonly unknown[];
	readonly registry: CompletionRegistry;
	/** The session's log along its branch, oldest first. */
	branch(): readonly unknown[];
}

/** What a line's road reaches outside itself. */
export interface Ports {
	/** Whether this session's lines may be carried, and the settings. */
	readonly carries: Carries;
	readonly settings?: LineNeedsSettings;
	/** The session's mission, read as the line arrives. */
	mission(): Mission;
	readonly complete: Complete;
	/** The mesh's door now, or none while the session is off the mesh. */
	door(): NeedDoor | undefined;
	/** Say a holding to the machine's count. */
	count(row: Held): void;
	/** Keep what came of the line in the session's log. */
	keep(entry: LineJudged): void;
	/** Tell the session; `act` where it has something to do about it. */
	tell(words: string, act: boolean): void;
	now(): number;
}

/** The needs `branch` says the session sent since `since`. */
function sentSince(branch: readonly unknown[], since: number): number {
	let sent = 0;
	for (const entry of branch) {
		if (!isRecord(entry) || entry.type !== "custom") continue;
		if (entry.customType !== LINE_JUDGED || !isRecord(entry.data)) continue;
		const { at, sent: went } = entry.data;
		if (went === true && typeof at === "string" && Date.parse(at) >= since) {
			sent += 1;
		}
	}
	return sent;
}

/** The first line of what the mesh said, as a reason. */
function reasonOf(said: string): string {
	return said.split("\n")[0]?.trim() || "the mesh gave no reason";
}

/** Put a need through `door`, a throw read as a refusal. */
async function put(
	door: NeedDoor,
	about: string,
	text: string,
): ReturnType<NeedDoor> {
	try {
		return await door({ about, text });
	} catch (error) {
		return {
			sent: false,
			reached: [],
			said: error instanceof Error ? error.message : String(error),
		};
	}
}

/**
 * Take `read` down its road: see the module comment. Resolves once
 * everything that comes of it has been said. It rejects only where a
 * port throws, as a session's replaced context does, which its caller
 * drops.
 */
export async function carryLine(
	read: Read,
	typed: Typed,
	ports: Ports,
): Promise<void> {
	const line = ownLineOf(read.words);
	if (line.how !== "typed" && line.how !== "outside") return;
	if (holdsLineNeed(line.words)) return;
	const how = line.how;
	const words = line.words;
	const at = new Date(read.at).toISOString();
	const sha = lineSha(words);
	const row = (mechanism: string, fired: number, why?: string): Held => ({
		at: new Date(ports.now()).toISOString(),
		mechanism,
		fired,
		session: typed.session,
		ref: sha,
		...(why !== undefined && { why }),
	});
	if (!ports.carries.carried) {
		if (ports.carries.counted) {
			ports.count(row(LINE_JUDGE, 0, ports.carries.why));
		}
		return;
	}
	const mission = ports.mission();
	// A quest kept home says none of its words elsewhere, the person's
	// to its session included, so its lines are not read for a need.
	if (mission.home) return;
	if (typed.own === undefined) {
		ports.count(row(LINE_JUDGE, 0, "the session has no model"));
		return;
	}
	const before = lastSaid(typed.branch());
	const judgement = await judgeLine(
		{
			title: mission.title,
			...(mission.summary !== undefined && { summary: mission.summary }),
			...(before !== undefined && { before }),
			at,
			words,
		},
		{
			own: typed.own,
			light: lightModel(typed.available, typed.own, ports.settings?.judge),
		},
		typed.registry,
		ports.complete,
	);
	if (!judgement.judged) {
		ports.count(row(LINE_JUDGE, 0, judgement.why));
		ports.keep({ at, sha, how, verdict: "unjudged", why: judgement.why });
		return;
	}
	ports.count(row(LINE_JUDGE, 1));
	const { verdict, by } = judgement;
	if (!verdict.beyond) {
		ports.keep({ at, sha, how, verdict: "within", by });
		return;
	}
	const about = verdict.about;
	const stays = (why: string, act: boolean) => {
		ports.count(row(LINE_NEED, 0, why));
		ports.keep({
			at,
			sha,
			how,
			verdict: "beyond",
			by,
			about,
			sent: false,
			why,
		});
		ports.tell(toldStayed(at, about, why), act);
	};
	if (sentSince(typed.branch(), ports.now() - HOUR_MS) >= NEEDS_AN_HOUR) {
		// Nothing to do about it this hour: telling it to act would have
		// the session send what the cap just held back.
		stays(`this session sent ${NEEDS_AN_HOUR} lines as needs this hour`, false);
		return;
	}
	const door = ports.door();
	if (door === undefined) {
		stays("this session is not on the mesh", true);
		return;
	}
	const went = await put(
		door,
		about,
		lineNeedText({
			at,
			session: typed.session,
			address: typed.address,
			...(typed.quest !== undefined && { quest: typed.quest }),
			machine: typed.machine,
			how,
			words,
		}),
	);
	if (!went.sent) {
		stays(reasonOf(went.said), true);
		return;
	}
	ports.count(row(LINE_NEED, 1));
	ports.keep({
		at,
		sha,
		how,
		verdict: "beyond",
		by,
		about,
		sent: true,
		...(went.message !== undefined && { need: went.message }),
		to: went.reached,
	});
	ports.tell(toldWent(at, about, went.reached, went.message), false);
}
