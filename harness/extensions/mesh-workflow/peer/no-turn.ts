/**
 * Words a steer brings that ask no turn (`"no_turn": true`,
 * lib/mesh/steer-no-turn.ts): handed to the session with no turn of
 * their own, read by its next model call as a mesh fyi is, and said
 * heard once one has read them.
 *
 * Handed over, they are a message of the harness's in the session's
 * log, so they are kept there across its restart until a call reads
 * them: written at once where no run is under way, and by pi once the
 * turn's results are in where one is. Until then pi holds them in
 * memory alone, and a process that ends inside that turn, as one
 * begun again from outside while it stands in a panel, takes them
 * with it. So the log keeps each as its steer comes, in an entry of
 * its own (`mesh-word-kept`), and a start that finds one kept that no
 * message in the log holds hands it over again, before its inboxes
 * are first read: the run its cut-off notice begins then reads the
 * words beside the notice. A reload hands none again, since the pi
 * that holds them is still there. They are the machine's, under
 * the harness's header, so nothing reads them as a line the person
 * typed: nothing is said on the bus as their talk, no pause of theirs
 * is lifted, no move is called off and no absence of theirs ends.
 *
 * Heard is read from the log, never from memory, as each turn ends
 * (lib/internal/session/turn-end.ts): an answer that ended without
 * error or stop read every such word written before it, and each of
 * those the log doesn't yet say heard gets one
 * `mesh-word-heard` entry, naming the steer's file and the talk it
 * opened, so what a session was told can be counted from its own side
 * and is counted once whichever start of it read the words. Where the
 * steer opened a talk, its record says `heard` after `delivered`; no
 * reply is owed, so none is said.
 *
 * Known and kept: a log that can't be written as the steer comes
 * keeps nothing, so a process killed inside that turn still loses
 * those words, as it does another's words handed to a paused session;
 * and off a worker machine the cut-off notice is said as the session
 * starts, so words handed over again there may be read a round after
 * the notice, as they may on a worker machine whose start takes
 * longer than that notice waits. A start a reload replaces before its
 * inboxes are steered hands none over, and the next process does.
 * Words kept say nothing of how long they were kept.
 */

import { basename } from "node:path";
import type { ExtensionContext } from "@earendil-works/pi-coding-agent";
import { automatedHeader } from "../../../lib/internal/automated.ts";
import { isRecord } from "../../../lib/internal/record.ts";
import type { TurnOver } from "../../../lib/internal/session/turn-end.ts";
import { turnedAway } from "../../../lib/internal/session/turned-away.ts";
import { isAddressShaped } from "../../../lib/mesh/address.ts";
import {
	inboxOf,
	NOT_THE_PERSONS_STEER,
	type Steer,
} from "../../../lib/mesh/steer.ts";
import { FROM_MACHINE } from "../../../lib/mesh/steer-who.ts";
import { isTalkId, sayTalk, type TalkEvent } from "../../../lib/mesh/talk.ts";
import type { MeshState } from "./mesh.ts";
import { counts } from "./steer-counts.ts";

/** What words that ask no turn are handed over as. */
export const WORD = "mesh-word";

/** The log entry that says a model call read such words. */
export const WORD_HEARD = "mesh-word-heard";

/**
 * The log entry that keeps such words as their steer comes, for the
 * start after a process that ended before pi wrote them.
 */
export const WORD_KEPT = "mesh-word-kept";

/** What a handed word keeps of its steer, for the call that reads it. */
interface Kept {
	/** The steer's file, which names it once among its inbox's. */
	readonly file: string;
	/** The address whose inbox it came in. */
	readonly address: string;
	/** The talk it opened, where its writer gave one. */
	readonly id?: string;
}

/**
 * What a log entry keeps of the word it handed over, where it is one.
 * Its address and id name a talk's file, so each is held to its shape
 * here as it was when the steer was read.
 */
function keptIn(entry: Record<string, unknown>): Kept | undefined {
	if (entry.type !== "custom_message" || entry.customType !== WORD) {
		return undefined;
	}
	return keptOf(entry.details);
}

/** What `details` keeps of a word's steer, where it keeps one whole. */
function keptOf(details: unknown): Kept | undefined {
	const { file, address, id } = isRecord(details) ? details : {};
	if (typeof file !== "string" || typeof address !== "string") return undefined;
	if (!isAddressShaped(address)) return undefined;
	return { file, address, ...(isTalkId(id) ? { id } : {}) };
}

/** A word as the log keeps it: what it keeps of its steer, and the words as said. */
interface KeptWord {
	readonly kept: Kept;
	readonly content: string;
}

/** The word a log entry keeps for a start to hand over, where it keeps one. */
function keptWordIn(entry: Record<string, unknown>): KeptWord | undefined {
	if (entry.type !== "custom" || entry.customType !== WORD_KEPT) {
		return undefined;
	}
	const kept = keptOf(entry.data);
	const content = isRecord(entry.data) ? entry.data.content : undefined;
	if (kept === undefined || typeof content !== "string") return undefined;
	return { kept, content };
}

/**
 * The words `branch` keeps that no message in it holds, oldest first,
 * each once: what a process ended holding, for pi to have written.
 */
function keptUnwritten(branch: readonly unknown[]): KeptWord[] {
	const entries = branch.filter(isRecord);
	const written = new Set(
		entries.flatMap((entry) => keptIn(entry)?.file ?? []),
	);
	const unwritten = new Map<string, KeptWord>();
	for (const entry of entries) {
		const word = keptWordIn(entry);
		if (word === undefined || written.has(word.kept.file)) continue;
		if (!unwritten.has(word.kept.file)) unwritten.set(word.kept.file, word);
	}
	return [...unwritten.values()];
}

/** The file of the word a log entry says was heard, where it says one. */
function heardIn(entry: Record<string, unknown>): string | undefined {
	if (entry.type !== "custom" || entry.customType !== WORD_HEARD) {
		return undefined;
	}
	const file = isRecord(entry.data) ? entry.data.file : undefined;
	return typeof file === "string" ? file : undefined;
}

/** Whether a log entry is an answer of the model's. */
function isAnswer(entry: Record<string, unknown>): boolean {
	return (
		entry.type === "message" &&
		isRecord(entry.message) &&
		entry.message.role === "assistant"
	);
}

/**
 * The words in `branch` written before its newest answer that the
 * branch doesn't say were heard. A word handed into the turn that
 * answer ended is written after it, so the next answer reads it.
 */
function unheardBeforeAnswer(branch: readonly unknown[]): Kept[] {
	const entries = branch.filter(isRecord);
	const before = entries.map(isAnswer).lastIndexOf(true);
	const heard = new Set(entries.flatMap((entry) => heardIn(entry) ?? []));
	return entries
		.slice(0, Math.max(before, 0))
		.flatMap((entry) => keptIn(entry) ?? [])
		.filter((kept) => !heard.has(kept.file));
}

/**
 * What the session reads over words that ask no turn: whose they are,
 * under the harness's header, so whatever reads who drives a session
 * knows them for not the person's, and that nothing is asked of it.
 */
export function noTurnText(steer: Pick<Steer, "from" | "by" | "text">): string {
	const who =
		steer.from === FROM_MACHINE
			? `this machine's ${steer.by ?? "mycelium node"}`
			: steer.from;
	return `${automatedHeader(`said by ${who} and asking no turn, ${NOT_THE_PERSONS_STEER}`)} These words ask nothing of this session and no reply is owed: weigh them in the work you do next.\n\n${steer.text}`;
}

/**
 * Handing over words that ask no turn, and saying each heard once:
 * `hand` as a steer brings them, `handKept` as a start steers its
 * inboxes, `hear` as each turn ends.
 */
export function createNoTurn(m: MeshState) {
	// The files handed over here that no call is yet known to have
	// read, and whether the log was read since the session started: a
	// call's end reads the log only while either says a word may wait.
	const owed = new Set<string>();
	let read = false;
	// Whether pi said the session started, and not by a reload, since
	// what the log kept was last handed over.
	let began = false;

	/** Give pi the words `content` to write as `kept`'s, with no turn. */
	const give = (kept: Kept, content: string, again = false) => {
		m.pi.sendMessage(
			{
				customType: WORD,
				content,
				display: true,
				details: again ? { ...kept, again } : kept,
			},
			{ triggerTurn: false },
		);
		owed.add(kept.file);
	};

	/** Add a line to the talk `kept` opened, where it opened one. */
	const say = (kept: Pick<Kept, "address" | "id">, event: TalkEvent) => {
		if (kept.id === undefined || m.steerRoot === undefined) return;
		try {
			sayTalk(inboxOf(m.steerRoot, kept.address), kept.id, event);
		} catch {
			// Its record only tells whoever follows the talk: the words went
			// their way already.
		}
	};

	/**
	 * Say what the turn `ended` read, each word once. One that failed
	 * or was stopped read nothing the next won't.
	 */
	const hear = (ended: TurnOver, ctx: ExtensionContext) => {
		if ((read && owed.size === 0) || ended.outcome !== "completed") return;
		let branch: readonly unknown[];
		try {
			branch = ctx.sessionManager.getBranch();
		} catch {
			// A stale context: a reload replaced it, and its start reads afresh.
			return;
		}
		read = true;
		for (const kept of unheardBeforeAnswer(branch)) {
			const { file, id } = kept;
			counts(m.pi, WORD_HEARD, { file, ...(id === undefined ? {} : { id }) });
			say(kept, { stage: "heard" });
			owed.delete(file);
		}
	};

	/**
	 * Hand over again, once a start, the words the log keeps that the
	 * process before ended holding. Said `again` in what each keeps, so
	 * the log counts them apart from a steer's first handing.
	 */
	const handKept = () => {
		if (!began) return;
		// A session that takes nothing: its log is leaving, as in `hand`.
		const session = m.peer?.session ?? "";
		if (session !== "" && turnedAway(session) !== undefined) return;
		began = false;
		let branch: readonly unknown[];
		try {
			branch = m.ctx?.sessionManager.getBranch() ?? [];
		} catch {
			// A stale context: a reload replaced it, and holds what pi does.
			return;
		}
		for (const { kept, content } of keptUnwritten(branch)) {
			try {
				give(kept, content, true);
			} catch {
				// A pi that takes no message now: the log keeps the words for
				// the next start, and this one goes on to steer its inboxes.
			}
		}
	};

	m.pi.on("session_start", (event) => {
		owed.clear();
		read = false;
		// A reload's start leaves it as it stood: the pi that holds the
		// words it handed over is still there.
		if (event.reason !== "reload") began = true;
	});

	return {
		hear,
		handKept,
		/** Hand `one`, taken from `inbox`, to the session with no turn. */
		hand(one: Steer, inbox: string): void {
			const session = m.peer?.session ?? "";
			const kept: Kept = {
				file: one.file,
				address: basename(inbox),
				...(one.id === undefined ? {} : { id: one.id }),
			};
			say(kept, {
				stage: "delivered",
				session,
				text: one.text,
				...(one.from ? { from: one.from } : {}),
				...(one.at ? { sentAt: one.at } : {}),
				...(one.re ? { re: one.re } : {}),
			});
			// A session that takes nothing: its words stay out of a log it
			// is leaving, and its talk says why none will be heard.
			const away = session === "" ? undefined : turnedAway(session);
			if (away !== undefined) {
				say(kept, { stage: "failed", why: away });
				return;
			}
			const content = noTurnText(one);
			// Kept first: pi holds words handed into a run in memory alone.
			try {
				m.pi.appendEntry(WORD_KEPT, { ...kept, content });
			} catch {
				// A log that can't be written keeps nothing; the words go on.
			}
			give(kept, content);
		},
	};
}
