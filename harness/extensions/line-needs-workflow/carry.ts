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
 * from the record and put on the need's road, once: the same
 * words that went already, from this session at any time or from any
 * session of the machine in the last day, are held back.
 *
 * A line that holds what reads as a secret goes to no other cell: a
 * need lands in a mesh message on other machines and in another
 * cell's log, where no credential of his may lie. It stays with its
 * session, which is told it is its own to pass on with the secret
 * left out.
 *
 * Before any model is asked, the machine's node is: a line the
 * session's own terminal gave it is said typed there, and the node's
 * answer to whether it holds the line's mark (`marks.ts`) is told to
 * the session beside where the line went and kept beside a line that
 * stays. A line is carried as before whatever the node says: its word
 * is for whoever weighs the line, and stops nothing.
 *
 * Whatever comes of a line is said three ways and waited on by nothing:
 * to the machine's count of mechanisms that stop without a word, as a
 * custom entry in the session's own log, and, where the line asks
 * beyond, to the session. A line the harness could not judge or carry
 * is still the session's to read, as it always was.
 *
 * The count and the log's entry name the line by its sum keyed under
 * the machine's own secret (`lib/internal/firings/line-ref.ts`),
 * since neither holds its words beside: the plain sum of a short line
 * is the line to whoever tries a few. The plain sum goes only where
 * the words are whole beside it, as in the need and the quest's
 * record, and to this machine's own node.
 */

import type { CompletionRegistry } from "../../lib/completion/index.ts";
import type { Held } from "../../lib/internal/firings/kept.ts";
import { LINE_JUDGE, LINE_NEED } from "../../lib/internal/firings/line-need.ts";
import { isRecord } from "../../lib/internal/record.ts";
import { scrubSecrets } from "../../lib/internal/secrets/secrets.ts";
import { ownLineOf } from "../../lib/internal/session/own-lines.ts";
import {
	type CarriedHow,
	holdsLineMark,
	lineNeedText,
	lineSha,
} from "../../lib/mesh/line-need.ts";
import type { NeedRoad } from "../../lib/mesh/need-road.ts";
import type { Vouch } from "../../lib/mesh/typed-mark.ts";
import {
	type Complete,
	type JudgeModel,
	judgeLine,
	lightModel,
} from "./judge.ts";
import { lastSaid, type Mission } from "./mission.ts";
import type { Carries, LineNeedsSettings } from "./settings.ts";
import {
	toldHeld,
	toldSecret,
	toldStayed,
	toldWent,
	withNode,
} from "./told.ts";

/** The custom type of the entry a session's log keeps of each line judged. */
export const LINE_JUDGED = "line-judged";

/**
 * The most lines one session sends as needs in an hour, so a session
 * whose lines all read as beyond, by a judge gone wrong or a paste of
 * many, sends a few and no more. Most needs reach a cell that lives;
 * how many may start one is the mesh's own, smaller bound
 * (lib/mesh/need-start.ts), and a need past it stays with its session.
 */
export const NEEDS_AN_HOUR = 8;

const HOUR_MS = 60 * 60_000;

/** What a session's log keeps of a line judged. */
export interface LineJudged {
	/** When the line was read, as an ISO time. */
	readonly at: string;
	/**
	 * The line's name as the machine's count keeps it, its keyed sum:
	 * an entry read apart from the line's own tells nothing of it.
	 */
	readonly ref: string;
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

/** A line that stays with the session it was typed to, whole. */
export interface Stayed {
	readonly at: string;
	readonly sha: string;
	readonly how: CarriedHow;
	readonly words: string;
	/** What the machine's node said of it. */
	readonly node: Vouch;
}

/** A line as the session read it. */
export interface Read {
	readonly words: string;
	/** When pi read it, in milliseconds since the epoch. */
	readonly at: number;
	/**
	 * Whether pi's own terminal's input gave it: never a script's, a
	 * command line's, a host's prompt, a steer or an extension's.
	 */
	readonly terminal?: boolean;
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
	/**
	 * The session's whole log, every branch: what it sent is counted
	 * here, so stepping back along the tree forgets no need.
	 */
	log(): readonly unknown[];
}

/** What a line's road reaches outside itself. */
export interface Ports {
	/** Whether this session's lines may be carried, and the settings. */
	readonly carries: Carries;
	readonly settings?: LineNeedsSettings;
	/** The session's mission, read as the line arrives. */
	mission(): Mission;
	readonly complete: Complete;
	/** The need's road now, or none while the session is off the mesh. */
	road(): NeedRoad | undefined;
	/** The name `words` go by in the machine's count: their keyed sum. */
	keyed(words: string): string;
	/**
	 * The names of this session's lines on the need's road
	 * now, one set for the session's life. A line is in the session's log
	 * as sent only once the mesh has answered, so lines judged at once
	 * would each read the log as it was and pass the cap together; these
	 * are counted with it.
	 */
	readonly sending: Set<string>;
	/** Whether the machine's count holds a need sent for this name lately. */
	wentBefore(ref: string): Promise<boolean>;
	/** Say a holding to the machine's count. */
	count(row: Held): void;
	/** Keep what came of the line in the session's log. */
	keep(entry: LineJudged): void;
	/**
	 * Keep a line that stays with this session's quest whole in the
	 * quest's record, with how it came to stay. A line that went as a
	 * need is kept by the quest it reaches, and one whose need went
	 * before is held there already.
	 */
	hold(line: Stayed, came: "within" | "stayed" | "unjudged"): void;
	/**
	 * The machine's node's word of the line, asked once and before any
	 * model is; a line the terminal gave is said typed there first.
	 */
	vouched(line: {
		readonly sha: string;
		/** The line's name in the machine's count. */
		readonly ref: string;
		readonly at: number;
		readonly terminal: boolean;
	}): Promise<Vouch>;
	/** Tell the session; `act` where it has something to do about it. */
	tell(words: string, act: boolean): void;
	now(): number;
}

/**
 * What `log` keeps of each line that went as a need. An entry from
 * before lines were named by a keyed sum has no name here: it counts
 * toward the hour's cap and matches no line.
 */
function sentIn(log: readonly unknown[]): { at: number; ref: unknown }[] {
	const sent: { at: number; ref: unknown }[] = [];
	for (const entry of log) {
		if (!isRecord(entry) || entry.type !== "custom") continue;
		if (entry.customType !== LINE_JUDGED || !isRecord(entry.data)) continue;
		const { at, sent: went, ref } = entry.data;
		if (went === true && typeof at === "string") {
			sent.push({ at: Date.parse(at), ref });
		}
	}
	return sent;
}

/** The first line of what the mesh said, as a reason. */
function reasonOf(said: string): string {
	return said.split("\n")[0]?.trim() || "the mesh gave no reason";
}

/** A character a regular expression reads as more than itself. */
const SPECIAL = /[.*+?^${}()|[\]\\]/g;

/**
 * `why` as the machine's count keeps it: a refusal names what the need
 * is about, which are words drawn from the person's line, and the
 * count holds none of those. The mesh says them as one phrase and
 * apart («No cell works on december»), so the phrase is taken out and
 * then each of its words, in any case, where it stands as a word.
 */
function counted(why: string, about: string): string {
	let kept = why.replaceAll(about, "what it is about");
	for (const word of about.split(/\s+/).filter((one) => one !== "")) {
		const whole = new RegExp(
			`(?<![\\p{L}\\p{N}])${word.replace(SPECIAL, "\\$&")}(?![\\p{L}\\p{N}])`,
			"giu",
		);
		kept = kept.replace(whole, "(a word of it)");
	}
	return kept;
}

/** What the count says of a line that holds what reads as a secret. */
const HOLDS_SECRET = "the line holds what reads as a secret";

/** Whether `words` hold what the secret scrub would take out. */
export function holdsSecret(words: string): boolean {
	return scrubSecrets(words).text !== words;
}

/** Put a need on `road`, a throw read as a refusal. */
async function put(
	road: NeedRoad,
	about: string,
	text: string,
): ReturnType<NeedRoad> {
	try {
		return await road({ about, text });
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
	if (holdsLineMark(line.words)) return;
	const how = line.how;
	const words = line.words;
	const at = new Date(read.at).toISOString();
	const sha = lineSha(words);
	const ref = ports.keyed(words);
	const row = (mechanism: string, fired: number, why?: string): Held => ({
		at: new Date(ports.now()).toISOString(),
		mechanism,
		fired,
		session: typed.session,
		ref,
		...(why !== undefined && { why }),
	});
	// Only a line typed at the window can be the terminal's: one said
	// from outside it came in the harness's frame, whatever handed it on.
	const node = await ports.vouched({
		sha,
		ref,
		at: read.at,
		terminal: read.terminal === true && how === "typed",
	});
	const tell = (note: string, act: boolean) =>
		ports.tell(withNode(note, node), act);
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
	const whole = { at, sha, how, words, node };
	if (typed.own === undefined) {
		ports.count(row(LINE_JUDGE, 0, "the session has no model"));
		ports.hold(whole, "unjudged");
		return;
	}
	const said = lastSaid(typed.branch());
	const judgement = await judgeLine(
		{
			title: mission.title,
			...(mission.summary !== undefined && { summary: mission.summary }),
			...(said !== undefined && { before: said }),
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
		ports.keep({ at, ref, how, verdict: "unjudged", why: judgement.why });
		ports.hold(whole, "unjudged");
		return;
	}
	ports.count(row(LINE_JUDGE, 1));
	const { verdict, by } = judgement;
	if (!verdict.beyond) {
		ports.keep({ at, ref, how, verdict: "within", by });
		ports.hold(whole, "within");
		return;
	}
	const about = verdict.about;
	const beyond = { at, ref, how, verdict: "beyond" as const, by, about };
	// Held back on purpose: the session is asked for nothing, since
	// telling it to act would have it send what was just held back.
	const held = (why: string, more: string, stopped: boolean) => {
		if (stopped) {
			ports.count(row(LINE_NEED, 0, why));
			ports.hold(whole, "stayed");
		}
		ports.keep({ ...beyond, sent: false, why });
		tell(toldHeld(at, `${why}${more}`), false);
	};
	const stays = (why: string) => {
		ports.count(row(LINE_NEED, 0, counted(why, about)));
		ports.keep({ ...beyond, sent: false, why });
		ports.hold(whole, "stayed");
		tell(toldStayed(at, about, why), true);
	};
	if (holdsSecret(words)) {
		// Kept in no quest's record either: a record travels as a need does.
		ports.count(row(LINE_NEED, 0, HOLDS_SECRET));
		ports.keep({ ...beyond, sent: false, why: HOLDS_SECRET });
		tell(toldSecret(at, about), true);
		return;
	}
	const before = await ports.wentBefore(ref);
	// Nothing waits from here to the send, so lines judged at once each
	// see the ones before them on their way.
	const under = ports.sending;
	const sent = sentIn(typed.log());
	if (before || under.has(ref) || sent.some((one) => one.ref === ref)) {
		// No stop of the mechanism: the need this line makes has gone.
		held(
			"the same words went as a need already",
			", and a line goes once",
			false,
		);
		return;
	}
	const since = ports.now() - HOUR_MS;
	const lately = sent.filter((one) => one.at >= since).length;
	if (lately + under.size >= NEEDS_AN_HOUR) {
		held(
			`this session sent ${NEEDS_AN_HOUR} lines as needs this hour`,
			", the most one may, so this one went nowhere: say so to the person",
			true,
		);
		return;
	}
	const road = ports.road();
	if (road === undefined) {
		stays("this session is not on the mesh");
		return;
	}
	under.add(ref);
	try {
		const went = await put(
			road,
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
			stays(reasonOf(went.said));
			return;
		}
		ports.count(row(LINE_NEED, 1));
		ports.keep({
			...beyond,
			sent: true,
			...(went.message !== undefined && { need: went.message }),
			to: went.reached,
		});
		tell(toldWent(at, about, went.reached, went.message), false);
	} finally {
		under.delete(ref);
	}
}
