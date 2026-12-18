/**
 * How each line the person typed into pi's queue left it, kept in the
 * session's own log as an entry the model is never sent.
 *
 * A line typed while a run goes on waits in pi's queue, and its typed
 * mark (`timing.ts`) says so. pi saves the line only once a run is
 * handed it, and wrote nothing where it left the queue any other way:
 * on 18 December a line of 397 letters was queued, no run was handed
 * it, and the log couldn't say whether the person drew it back or a
 * program lost it. So each such line ends in one `harness-typed-left`
 * entry, as it leaves: `handed` to a run; `drawn-back`, where pi's own
 * call emptied the queue, which the person's key makes (the key that
 * brings queued lines back to edit, Escape, or a walk to another
 * branch), putting the lines in the editor; or `dropped`, with its
 * reason and the program, where a program of the harness stopped the
 * run and so emptied the queue (`lib/internal/session/run-stopper.ts`),
 * or the session ended or was replaced with the line still queued. A
 * line drawn back and sent again in other words is two lines here; a
 * reader tells the pair. The entry names the line by its sum under the
 * machine's key (`lib/internal/firings/line-ref.ts`) and its length
 * as typed, and holds no word of it.
 *
 * pi tells extensions nothing of its queue, so this hears pi's session
 * itself: the session behind a context is the one whose count of
 * pending messages the context reads, found by watching that count be
 * read once. It listens to the session's `queue_update`, which says
 * both queues whole at each change, and wraps the session's own
 * `clearQueue` for as long as the load lives, to tell an emptying from
 * a hand-over that takes the last line. A typed line is matched to the
 * words pi queues after its Enter, in the queue its mark names; one
 * pi queues in other words, a skill's or a template's, is the next
 * line queued there within seconds that no typed one names. A line an
 * extension took at Enter is never queued, so it has no entry. Where
 * the session can't be found or lacks either, the log says once that
 * the queue is unheard, and no line's leaving is written.
 *
 * A reload keeps what is queued and the next load hears it on, so it
 * writes nothing. A line dropped at its session's end that the next
 * start finds queued again, as a host that carried it over a restart
 * shows it, is taken up as that line: its next leaving writes a second
 * entry with the same sum and typed time, by which a reader pairs the
 * two and counts no drop. Not heard: a line typed while pi compacts,
 * which waits in a list of pi's window and is marked typed only when
 * the compaction ends.
 */

import {
	AgentSession,
	type ExtensionAPI,
	type ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import {
	type SessionContext,
	sessionSlot,
} from "../../lib/core/session/index.ts";
import {
	lineRef,
	lineRefKey,
	spareLineRefKey,
} from "../../lib/internal/firings/line-ref.ts";
import { stateDir } from "../../lib/internal/paths.ts";
import { isRecord } from "../../lib/internal/record.ts";
import { leaveInParentLog } from "../../lib/internal/session/rollover.ts";
import { runStopper } from "../../lib/internal/session/run-stopper.ts";

/** The custom type of the entry saying how a typed line left the queue. */
export const LEFT_ENTRY = "harness-typed-left";

/** The custom type of the entry saying the session's queue can't be heard. */
export const UNHEARD_ENTRY = "harness-queue-unheard";

/** How long a typed line waits to be matched to what pi queues. */
const MATCH_WITHIN_MS = 60_000;

/** How long one waits for pi to queue it in other words than its own. */
const OTHER_WORDS_WITHIN_MS = 5000;

/** How many typed lines wait to be matched, the oldest dropped first. */
const MOST_AWAITING = 32;

type Mode = "steer" | "followUp";

/** How a typed line left pi's queue, as its entry keeps it. */
interface Left {
	readonly v: 1;
	/** When it left the queue. */
	readonly at: string;
	/** When the person pressed Enter: the `at` of its typed mark. */
	readonly typedAt: string;
	/** Its sum under the machine's key. */
	readonly ref: string;
	/** Its length as typed. */
	readonly chars: number;
	/** The queue it waited in. */
	readonly queued: Mode;
	readonly how: "handed" | "drawn-back" | "dropped";
	/** Why it was dropped. */
	readonly why?: string;
	/** The program that dropped it, by its folder, or `session-end`. */
	readonly by?: string;
}

/** What took lines out of the queue. */
type Cause = Pick<Left, "how" | "why" | "by">;

/** A typed line, as its Enter told of it. */
interface Line {
	readonly text: string;
	readonly typedAt: string;
	/** The queue pi was to put it in. */
	readonly queued: Mode;
}

/** One message in pi's queue: its words there, and the typed line it is. */
interface Queued {
	readonly words: string;
	readonly line?: Line;
}

/** What is known of a session's queue, kept for the process so a reload keeps it. */
interface Heard {
	/** The session this is of; another session starts it afresh. */
	of?: object;
	/** Typed lines pi has yet to queue, with when each was typed. */
	awaiting: { readonly line: Line; readonly since: number }[];
	steer: Queued[];
	followUp: Queued[];
	/** Whether pi's `clearQueue` is emptying the queue now. */
	clearing: boolean;
	/** pi's own `clearQueue`, while a load has it wrapped. */
	clearQueue?: () => unknown;
	/** Whether the log was told the queue is unheard. */
	unheardSaid: boolean;
}

/** pi's session, as far as hearing its queue needs it. */
interface QueueSaying {
	subscribe(listener: (event: unknown) => void): () => void;
	clearQueue(): unknown;
	getSteeringMessages(): readonly string[];
	getFollowUpMessages(): readonly string[];
}

/** A session's context, as far as finding its session needs it. */
type Context = SessionContext & Pick<ExtensionContext, "hasPendingMessages">;

/** A line the log says a session's end dropped, by its sum. */
type EndedQueued = Map<string, Pick<Line, "typedAt" | "queued">>;

/**
 * The lines `entries` say were dropped at a session's end and of
 * which they say nothing since: those a later start may find queued.
 */
function endedQueued(entries: readonly unknown[]): EndedQueued {
	const ended: EndedQueued = new Map();
	for (const entry of entries) {
		if (!isRecord(entry) || entry.customType !== LEFT_ENTRY) continue;
		const { data } = entry;
		if (!isRecord(data) || typeof data.ref !== "string") continue;
		const queued = data.queued === "followUp" ? "followUp" : "steer";
		if (data.by === "session-end" && typeof data.typedAt === "string") {
			ended.set(data.ref, { typedAt: data.typedAt, queued });
		} else ended.delete(data.ref);
	}
	return ended;
}

/** The typed mark's part a line's leaving is matched by. */
interface TypedMark {
	readonly at: string;
	/** How pi was to queue it; none for a line typed at rest. */
	readonly queued?: Mode;
}

/** What a load is given that a test gives its own of. */
interface Given {
	/** The prototype pi's sessions share. */
	readonly proto?: object;
	/** The key lines are named under. */
	readonly key?: () => Promise<Buffer>;
}

function isQueueSaying(value: unknown): value is QueueSaying {
	return (
		isRecord(value) &&
		typeof value.subscribe === "function" &&
		typeof value.clearQueue === "function" &&
		typeof value.getSteeringMessages === "function" &&
		typeof value.getFollowUpMessages === "function"
	);
}

/**
 * pi's session behind `ctx`: the one whose count of pending messages
 * the context reads, seen by watching `proto`'s count be read once.
 * Nothing where the context reads no such count, as a pi that renamed
 * it wouldn't.
 */
function sessionBehind(ctx: Context, proto: object): QueueSaying | undefined {
	const count = Object.getOwnPropertyDescriptor(proto, "pendingMessageCount");
	const read = count?.get;
	if (count === undefined || read === undefined || !count.configurable) {
		return undefined;
	}
	let seen: unknown;
	Object.defineProperty(proto, "pendingMessageCount", {
		...count,
		get(this: unknown) {
			seen = this;
			return read.call(this);
		},
	});
	try {
		ctx.hasPendingMessages();
	} catch {
		// A context pi replaced throws on use: it has no session to hear.
	} finally {
		Object.defineProperty(proto, "pendingMessageCount", count);
	}
	return isQueueSaying(seen) ? seen : undefined;
}

/** The strings of `value`, where it is a list of them. */
function texts(value: unknown): readonly string[] {
	return Array.isArray(value)
		? value.filter((text) => typeof text === "string")
		: [];
}

/**
 * Record how each typed line leaves pi's queue. Answers `typed`, told
 * of each line as its typed mark is written, and `settled`, which
 * ends once every entry begun is in the log.
 */
export function queuedLeaves(pi: ExtensionAPI, given: Given = {}) {
	leaveInParentLog(LEFT_ENTRY);
	leaveInParentLog(UNHEARD_ENTRY);
	const proto = given.proto ?? AgentSession.prototype;
	let key: Promise<Buffer> | undefined;
	const keyed = (): Promise<Buffer> => {
		key ??=
			given.key?.() ??
			lineRefKey(stateDir("line-needs-workflow"), spareLineRefKey());
		return key;
	};
	/** The entries on their way into the log. */
	const writing = new Set<Promise<void>>();
	/** The lines a session's end dropped that this start may find queued. */
	let ended: EndedQueued = new Map();
	/**
	 * The key, read as the session starts, so an entry is written the
	 * instant its line leaves: before pi saves the message a hand-over
	 * starts, on a plain pi and in a host alike.
	 */
	let keyNow: Buffer | undefined;
	/** The session this load hears, with what stops the hearing. */
	let hearing: { readonly heard: Heard; stop(): void } | undefined;

	const write = (line: Line, at: Date, cause: Cause) => {
		const append = (key: Buffer) => {
			const left: Left = {
				v: 1,
				at: at.toISOString(),
				typedAt: line.typedAt,
				ref: lineRef(key, line.text),
				chars: line.text.length,
				queued: line.queued,
				...cause,
			};
			try {
				pi.appendEntry(LEFT_ENTRY, left);
			} catch {
				// A load pi replaced can't append: the entry is lost with it.
			}
		};
		if (keyNow !== undefined) {
			append(keyNow);
			return;
		}
		// A line typed before the session's start had read the key.
		const entry = keyed().then(append, () => undefined);
		writing.add(entry);
		void entry.finally(() => writing.delete(entry));
	};

	/** The typed line pi queued as `words` in `mode`, taken from those awaiting. */
	const typedAs = (
		heard: Heard,
		words: string,
		mode: Mode,
	): Line | undefined => {
		const now = Date.now();
		const there = heard.awaiting.filter((one) => one.line.queued === mode);
		const found =
			there.find((one) => one.line.text === words) ??
			there.find(
				(one) =>
					one.line.text.startsWith("/") &&
					now - one.since < OTHER_WORDS_WITHIN_MS,
			);
		if (found !== undefined) {
			heard.awaiting = heard.awaiting.filter((one) => one !== found);
			return found.line;
		}
		if (ended.size === 0 || keyNow === undefined) return undefined;
		const ref = lineRef(keyNow, words);
		const back = ended.get(ref);
		if (back === undefined || back.queued !== mode) return undefined;
		ended.delete(ref);
		return { text: words, typedAt: back.typedAt, queued: mode };
	};

	/** Take in both queues as pi says them now, writing what left for `cause`. */
	const takeIn = (
		heard: Heard,
		now: Record<Mode, readonly string[]>,
		cause: Cause,
	) => {
		const at = new Date();
		for (const mode of ["steer", "followUp"] as const) {
			const said = now[mode];
			const kept: Queued[] = [];
			for (const one of heard[mode]) {
				if (said[kept.length] === one.words) kept.push(one);
				else if (one.line !== undefined) write(one.line, at, cause);
			}
			for (const words of said.slice(kept.length)) {
				const line = typedAs(heard, words, mode);
				kept.push(line === undefined ? { words } : { words, line });
			}
			heard[mode] = kept;
		}
	};

	/** What an emptying by pi's `clearQueue` is put down to. */
	const emptiedBy = (session: string): Cause => {
		const stopper = runStopper(session);
		return stopper === undefined
			? { how: "drawn-back" }
			: { how: "dropped", why: stopper.why, by: stopper.by };
	};

	/** Hear the session behind `ctx`, once a load; says whether it is heard. */
	const hear = (ctx: Context): Heard | undefined => {
		if (hearing !== undefined) return hearing.heard;
		const heard = sessionSlot<Heard>("pi:harness:queue-heard", ctx, () => ({
			awaiting: [],
			steer: [],
			followUp: [],
			clearing: false,
			unheardSaid: false,
		}));
		const session = sessionBehind(ctx, proto);
		if (session === undefined) {
			if (!heard.unheardSaid) {
				heard.unheardSaid = true;
				pi.appendEntry(UNHEARD_ENTRY, { v: 1, at: new Date().toISOString() });
			}
			return undefined;
		}
		if (heard.of !== session) {
			heard.of = session;
			heard.awaiting = [];
			heard.steer = [];
			heard.followUp = [];
			heard.clearQueue = undefined;
		}
		const own = heard.clearQueue ?? session.clearQueue;
		heard.clearQueue = own;
		session.clearQueue = () => {
			heard.clearing = true;
			try {
				return own.call(session);
			} finally {
				heard.clearing = false;
			}
		};
		// Read now: the context throws on use once pi replaces the session.
		const id = ctx.sessionManager.getSessionId();
		const unsubscribe = session.subscribe((event) => {
			if (!isRecord(event) || event.type !== "queue_update") return;
			takeIn(
				heard,
				{ steer: texts(event.steering), followUp: texts(event.followUp) },
				heard.clearing ? emptiedBy(id) : { how: "handed" },
			);
		});
		hearing = {
			heard,
			stop: () => {
				unsubscribe();
				session.clearQueue = own;
				heard.clearQueue = undefined;
			},
		};
		// What left while no load heard, as between a reload's two loads.
		takeIn(
			heard,
			{
				steer: session.getSteeringMessages(),
				followUp: session.getFollowUpMessages(),
			},
			{
				how: "dropped",
				why: "it left the queue between two loads of the harness, unheard: handed or lost",
				by: "reload",
			},
		);
		return heard;
	};

	pi.on("session_start", async (_event, ctx) => {
		ended = endedQueued(ctx.sessionManager.getEntries());
		keyNow = await keyed().catch(() => undefined);
		hear(ctx);
	});
	pi.on("session_shutdown", async (event) => {
		const heard = hearing?.heard;
		if (heard !== undefined && event.reason !== "reload") {
			takeIn(
				heard,
				{ steer: [], followUp: [] },
				{
					how: "dropped",
					why: `the session ended with the line still queued (${event.reason})`,
					by: "session-end",
				},
			);
		}
		hearing?.stop();
		hearing = undefined;
		await Promise.all(writing);
	});

	return {
		/** The person pressed Enter on `text`, marked typed as `mark` says. */
		typed(text: string, mark: TypedMark, ctx: Context): void {
			const heard = hear(ctx);
			if (heard === undefined || mark.queued === undefined) return;
			const now = Date.now();
			heard.awaiting = heard.awaiting
				.filter((one) => now - one.since < MATCH_WITHIN_MS)
				.slice(1 - MOST_AWAITING);
			heard.awaiting.push({
				line: { text, typedAt: mark.at, queued: mark.queued },
				since: now,
			});
		},
		/** Ends once every entry begun is in the log. */
		async settled(): Promise<void> {
			await Promise.all(writing);
		},
	};
}
