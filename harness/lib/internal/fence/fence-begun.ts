/**
 * How a session an agent started on the person's own machine was begun,
 * as far as its fence goes: in the agent fence by default, or with none
 * by its starter's word, and why. On 18 December every live agent
 * session on the desktop ran its commands outside the fence as the
 * person's own account, and each new one started there started the
 * same way, so a fresh session an agent starts there is now fenced
 * unless its starter says none (fence-declaration.ts).
 *
 * A start is listed by a file under pi's state, which only pi writes,
 * from outside the fence: inside, pi's whole state folder is read-only,
 * so no command can say none for its own session. It is listed under
 * its hypha's id before it starts, when its session's id isn't known,
 * and under its session's id once it does (`settleBegun`), so each way
 * back into the session reads the same word: a holder's restart, a
 * wake, a reopen. The session's start settles it, by the hypha it was
 * handed to load (quest-workflow's lifecycle.ts): a host's conversation
 * is handed its hypha as a hint and never in its environment, so a
 * settle that read the environment left every hosted start listed
 * under its hypha, its none unsaid in the census and its refusals
 * ending on no way back (the proof on the desktop, 18 December).
 *
 * A session listed as begun with none has `PI_SANDBOX=fence` lifted as
 * it starts (fence-lifted.ts), so a session begun fenced by default is
 * begun again with none by listing it and starting it again, on its own
 * conversation. One listed as begun by default says, where the fence
 * refuses a command, who started it and how it is begun again
 * (`wayBack`). The census says each none beside its session
 * (fence-census.ts).
 *
 * The listing frees a session's commands and nothing more: its node
 * judges it by the strictest fence it ever saw it in. A spawn that
 * begins an ended session again asks the node to lower that fence
 * before it starts it (lib/mesh/fence-lowering.ts), and puts the
 * listing back as it was where the node says no.
 */

import {
	mkdirSync,
	readFileSync,
	renameSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { stateDir } from "../paths.ts";
import { startedSession } from "./fence-stage.ts";

/** The variable naming the hypha a fresh pi loads, which lists its start. */
const HYPHA_VARIABLE = "QUEST_WORKFLOW_AUTOLOAD_ID";

/** A session's or a hypha's id: a word that names one file and no folder. */
const KEY = /^[A-Za-z0-9][A-Za-z0-9-]{5,63}$/;

/**
 * How long a hypha's listing speaks for a pi started to load it: the
 * start it was written for stands within seconds, or within minutes
 * where it waits its turn to begin. Past that it is another start's,
 * left by a pi that never settled it, and says nothing of this one, so
 * a none said once lifts no fence declared for a later start.
 */
const HYPHA_LISTING_MS = 15 * 60 * 1000;

/**
 * How far ahead of now a listing's time may read and still be this
 * start's: what two clocks' drift comes to, and no more, since one dated
 * far ahead would otherwise speak until that day.
 */
const AHEAD_MS = 60 * 1000;

/** The most of a why that is kept, in characters. */
const WHY_MOST = 400;

/** How a start was begun: fenced by default, or with none and why. */
export type Begun =
	| {
			readonly fence: "default";
			/** The address of the cell that started it, where one is known. */
			readonly by?: string;
	  }
	| {
			readonly fence: "none";
			/** Why its starter said none, in its own words. */
			readonly why: string;
			readonly by?: string;
	  };

/** Where the starts are listed. */
export function begunFolder(): string {
	return stateDir("fence-begun");
}

/** `text` as one line of at most `most` characters. */
function oneLine(text: string, most: number): string {
	return text.replace(/\s+/g, " ").trim().slice(0, most);
}

/**
 * List the start `key` names, a session's id or a hypha's, as `begun`.
 * Written whole before it is seen.
 */
export function sayBegun(
	key: string,
	begun: Begun,
	folder: string = begunFolder(),
	now: Date = new Date(),
): void {
	if (!KEY.test(key)) {
		throw new Error(`not a session's or a hypha's id: ${key}`);
	}
	mkdirSync(folder, { recursive: true });
	const path = join(folder, `${key}.json`);
	const writing = `${path}.writing`;
	const said =
		begun.fence === "none"
			? { fence: begun.fence, why: oneLine(begun.why, WHY_MOST) }
			: { fence: begun.fence };
	const by = begun.by?.trim();
	writeFileSync(
		writing,
		`${JSON.stringify({ v: 1, ...said, ...(by ? { by } : {}), at: now.toISOString() })}\n`,
	);
	renameSync(writing, path);
}

/** Take the listing `key` names off, where there is one. */
export function unsayBegun(key: string, folder: string = begunFolder()): void {
	if (KEY.test(key)) rmSync(join(folder, `${key}.json`), { force: true });
}

/**
 * How the start `key` names was begun, or nothing where none is listed.
 * Given `fresh`, a hypha's listing is read only where it was said
 * within `HYPHA_LISTING_MS` before then.
 */
export function begunAs(
	key: string | undefined,
	folder: string = begunFolder(),
	fresh?: Date,
): Begun | undefined {
	if (!key || !KEY.test(key)) return undefined;
	let read: unknown;
	try {
		read = JSON.parse(readFileSync(join(folder, `${key}.json`), "utf8"));
	} catch {
		// No listing, or one that can't be read: nothing is said of it.
		return undefined;
	}
	if (typeof read !== "object" || read === null) return undefined;
	const said: Record<string, unknown> = { ...read };
	const { fence, why, by, at } = said;
	const since =
		fresh === undefined
			? 0
			: fresh.getTime() -
				(typeof at === "string" ? Date.parse(at) : Number.NaN);
	// One with no time it can be read by is as stale as an old one, and
	// so is one dated ahead of now.
	if (!(since <= HYPHA_LISTING_MS && since >= -AHEAD_MS)) return undefined;
	const from = typeof by === "string" && by.trim() ? { by: by.trim() } : {};
	if (fence === "default") return { fence, ...from };
	return fence === "none" && typeof why === "string" && why.trim()
		? { fence, why: why.trim(), ...from }
		: undefined;
}

/**
 * How this pi's session was begun, as it was started: under the session
 * its command line or its host names, else under the hypha it was
 * started to load, which lists a fresh one until it stands.
 */
export function begunHere(
	env: NodeJS.ProcessEnv = process.env,
	argv: readonly string[] = process.argv,
	folder: string = begunFolder(),
	now: Date = new Date(),
): Begun | undefined {
	return (
		begunAs(startedSession(env, argv), folder) ??
		begunAs(env[HYPHA_VARIABLE]?.trim(), folder, now)
	);
}

/**
 * List `session` as the start listed under `hypha`, the one it was
 * started to load, was, once it stands, and take that listing off, so
 * the next start on the hypha says its own. A session already listed
 * keeps its word, and a listing too old to be this start's is taken off
 * unread. Answers whether it listed it.
 */
export function settleBegun(
	handedHypha: string | undefined,
	session: string,
	folder: string = begunFolder(),
	now: Date = new Date(),
): boolean {
	const hypha = handedHypha?.trim();
	if (!hypha || !KEY.test(session)) return false;
	const begun = begunAs(hypha, folder, now);
	const listed = begunAs(session, folder) !== undefined;
	if (begun !== undefined && !listed) sayBegun(session, begun, folder, now);
	unsayBegun(hypha, folder);
	return begun !== undefined && !listed;
}

/**
 * What a cell fenced at home is refused, said to whoever starts one, so
 * a starter whose work needs one of them says none. The package names
 * no place's hosts, so the work's own services are said by their role.
 * Every session sends it on every turn, in two tools' words: keep it
 * to the list. The last is the node's refusal and not the fence's: a
 * machine's table of senses opens each unit to every cell, to a fenced
 * one too, or to unfenced cells alone, and it is the table's to say
 * which. So the words name two sources such a table keeps for
 * unfenced cells, and no change: they once said «senses on changes and
 * Slack», and the proof start on the desktop (18 December), fenced by
 * default, was taken a sense on a change of a repository its table
 * opens to every cell. The two tools' declarations are held to a
 * count of characters, which these words fill: a longer list here
 * takes its room from the rest. Home devices are refused only where
 * the machine's owner lays no door for their daemon
 * (`fence-machine-through.ts`): until 18 December 2026 no machine
 * could, and the words said them refused everywhere.
 */
export const FENCED_AT_HOME =
	"The agent fence on the person's own machine refuses: user units, gcloud as the person, work services past the change host, signed commits from bash (`work record` signs), node verbs by kept-out sockets, desktop, browser, home devices where no door is laid, secret asks, senses on Slack and mail.";

/**
 * What a node refuses a fenced session, by example, as a refusal's way
 * back and a none's answer say it: a sense its machine's table keeps
 * for unfenced cells. No change is among the examples, as above.
 */
export const KEPT_FOR_UNFENCED =
	"a sense of Slack or mail where its table keeps those for unfenced cells";

/**
 * What a refusal in `session` ends on, read as the refusal is said: by
 * the session's own listing, which its start settles after its shell
 * is drawn, else `started`, what its start read before it stood.
 */
export function wayBackOf(
	session: string,
	started?: string,
	folder: string = begunFolder(),
): string | undefined {
	return wayBack(begunAs(session, folder)) ?? started;
}

/**
 * What a refusal ends on in a session begun fenced by default: who
 * started it, and how that cell begins it again with none. It says
 * what that brings back only sometimes too: the node keeps the
 * strictest fence it ever saw a session in and judges a sense by it,
 * and lowers it only when asked for a session that has ended, which a
 * node older than the ask never does. So the words promise the
 * commands, say what brings the rest back, and name a fresh session
 * with none as the way where it didn't.
 */
export function wayBack(begun: Begun | undefined): string | undefined {
	if (begun?.fence !== "default") return undefined;
	const starter = begun.by
		? `its starter, ${begun.by}, by address (mesh_send, intent question)`
		: "the cell that started it, by address (mesh_send, intent question)";
	return `pi: this session was begun in the agent fence by default, as each fresh session an agent starts on the person's own machine is. Where its work can't be done inside the fence, ask ${starter} to begin it again with none: \`hypha inoculate\` with this hypha's id, fence none and the reason. That keeps this session and its log, and its commands run with no fence from its next start. What this machine's node refuses a session it has once seen fenced, as ${KEPT_FOR_UNFENCED}, comes back only where the node lowers the fence it kept: it is asked to where the session has ended before it is begun again, and the starter's answer says whether it did. Where it didn't, ask for a fresh session with none in its place.`;
}
