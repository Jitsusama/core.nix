/**
 * What one session's log says of a day's rests and wakes, for
 * `idle-cells.ts`.
 *
 * A session rests from the end of a run, an assistant message that
 * asks for no tool, to the start of its next model call, and that call
 * is a wake. The log says what began each wake (the last message that
 * came in while it rested: a background job reporting, a mesh message
 * and its intent, the harness itself or a line somebody typed), what
 * its first call cost and whether the provider's prompt cache still
 * held the context, and what the run it began went on to do.
 *
 * Nothing here reads a disk: a caller feeds it lines, so a test feeds
 * it a log written in the test. A session parked while it rested says
 * so as it wakes (`park-woke`), which is how the time it held no
 * process is known. Lines of the day after are read as far as its
 * first call, which is where a rest or a park that crossed midnight
 * says how it ended.
 */

import { isAutomatedText } from "../lib/internal/automated.ts";
import { isRecord } from "../lib/internal/record.ts";
import { OUTBOX_HEADER } from "../lib/jobs/report.ts";

/** A cache older than this is gone where the five-minute cache was asked for. */
export const CACHE_WINDOW_MS = 5 * 60_000;

/** Less of a call's prompt read from the cache than this, and it was cold. */
const WARM_SHARE = 0.5;

const DAY_MS = 86_400_000;
/** How long a prompt cache written to be kept an hour lives. */
export const HOUR_MS = 3_600_000;

/**
 * Messages that reach the log within this long of a call beginning came
 * in together: one began the turn and the rest rode in with it.
 */
const TOGETHER_MS = 10_000;

/** A stop that asks for tools, so the run goes on. */
const GOES_ON = "toolUse";

/**
 * Stops that cut a call short. The harness asks again at once after
 * most of them (45 of 45 on a worker machine's two days, each within
 * half a second), so the run goes on unless the session then rests.
 */
const CUT_SHORT: ReadonlySet<unknown> = new Set(["aborted", "error"]);

/** What began a wake. */
export type WakeBy =
	| "start"
	| "person"
	| "job"
	| "mesh"
	| "harness"
	| "parked"
	| "unknown";

/** Whom a mesh message was sent to. */
export type Reach = "alone" | "several" | "group";

/** What the run a wake began went on to do. */
export type Outcome = "acted" | "waited" | "nothing";

/** How much of its prompt a call read from the cache: none of it, under half, or more. */
export type CacheRead = "none" | "part" | "warm";

/** The first model call after a session started again on a newly laid harness. */
export interface Restart {
	/** The harness it started again on, by the end of its name. */
	readonly laid: string;
	readonly read: CacheRead;
	readonly cost: number;
	/** The session summed its context up since the call before: what it wrote is the summary. */
	readonly compacted?: true;
}

/** One wake: the first model call after a rest, and the run it began. */
export interface Wake {
	/** When the call began. */
	readonly at: string;
	/** How long the session had rested; null where the log holds no call before it. */
	readonly restedMs: number | null;
	readonly by: WakeBy;
	/** A mesh message's intent, or the harness note's kind. */
	readonly kind?: string;
	/** Whom a mesh message was sent to: this cell alone, several by name, or a group. */
	readonly reach?: Reach;
	/**
	 * False for a mesh message that is only context, an fyi or a finding,
	 * sent to more than this cell and answering nothing.
	 */
	readonly meant: boolean;
	/** From the message that woke it reaching its log to the call beginning. */
	readonly lagMs?: number;
	/**
	 * It rested holding no process: it said so as it started again, and
	 * what woke it came in with that word, not long after it.
	 */
	readonly parked?: true;
	/**
	 * From the message that woke it being sent to its first call ending,
	 * which is the cell's first act. From the message reaching its log
	 * where it says no sending, or one that can't be: after it reached
	 * the log, or before the rest began.
	 */
	readonly actMs?: number;
	/** Its first call was also the first after a restart onto a laid harness. */
	readonly restarted?: true;
	/**
	 * The session summed its context up as it rested, so its first call
	 * had the summary to write to the cache however short the rest.
	 */
	readonly compacted?: true;
	/** Whether most of the first call's prompt was read from the cache. */
	readonly warm: boolean;
	/**
	 * The cell's last write to the cache before it rested was kept five
	 * minutes, not an hour, as a harness from before the hour cache
	 * writes it.
	 */
	readonly short?: true;
	readonly firstCost: number;
	/** What the first call paid to write the cache. */
	readonly firstWrite: number;
	/** The whole run's calls, tool calls and cost, its first call included. */
	readonly calls: number;
	readonly tools: number;
	readonly runCost: number;
	readonly outcome: Outcome;
}

/** What one log says of the day. */
export interface LogDay {
	readonly wakes: readonly Wake[];
	readonly restarts: readonly Restart[];
	/** Time at rest within the day, parked or not. */
	readonly idleMs: number;
	/** How much of that it said it was parked for, holding no process. */
	readonly parkedMs: number;
	readonly calls: number;
	readonly cost: number;
	/** Whether it rested as the count ended. */
	readonly resting: boolean;
	/**
	 * How much of its idle time is a rest nothing in the log ended. A
	 * session that ended left one too, so only a session still living
	 * is known to have rested through it.
	 */
	readonly unendedMs: number;
}

/** A message that came in while a session rested. */
interface Waker {
	readonly by: WakeBy;
	readonly kind?: string;
	readonly reach?: Reach;
	readonly meant: boolean;
	/** When it reached the log. */
	readonly at?: number;
	/** When it was sent, where it says: a parked cell's log has it only once started again. */
	readonly sent?: number;
	/** It starts no turn of its own, and waits for whatever begins one. */
	readonly rides?: boolean;
}

/** A wake whose run is still going. */
interface OpenWake {
	at: string;
	began: number;
	/** When its first call ended. */
	acted: number;
	/** When what woke it was sent, or reached the log. */
	from: number | undefined;
	restedMs: number | null;
	parked: boolean;
	restarted: boolean;
	compacted: boolean;
	waker: Waker;
	warm: boolean;
	short: boolean;
	firstCost: number;
	firstWrite: number;
	calls: number;
	tools: number;
	waits: number;
	runCost: number;
}

/**
 * A mesh message's first line, for a log from before a delivery kept
 * its messages as data: its intent, whom it went to, and whether it
 * answers.
 */
const MESH_HEAD =
	/^Mesh message \[[0-9a-f]+\] \((\w+)\) from \S+ to ([^\n]*?) at \d\d:\d\d(, answering)?/;
/** A mesh message that is context only and starts no turn of its own. */
const CONTEXT_ONLY = new Set(["fyi", "finding"]);

/** The mesh's reasons, as a delivery keeps them, that make context start a turn. */
const AWAITED = new Set([
	"answering this peer's question",
	"from the peer this peer rests blocked on",
]);
/** How a log's first line opens: the session's own record, with when it was made. */
const SESSION_HEAD = '{"type":"session"';
/** A shell command that only waits, then at most says the time: a session's own timer. */
const ONLY_SLEEPS =
	/^\s*sleep\s+\d+\s*(?:(?:;|&&)\s*(?:date|echo|true)\b[^;&|<>$`\n]*)?$/;

/**
 * Counts one log's day as its lines are fed, oldest first. Lines of
 * the day before are read too, so the first rest of the day has its
 * beginning.
 */
export class LogCount {
	private readonly from: number;
	private readonly until: number;
	private readonly days: readonly string[];
	private readonly seen: Set<string>;
	/** When the last call ended, and whether its run ended with it. */
	private lastEnd: number | undefined;
	private atRest = true;
	/** The last call was cut short, so it rests only if nothing follows soon. */
	private cut = false;
	/** A call of the day after was met: the day is read. */
	private past = false;
	private unendedMs = 0;
	private began: number | undefined;
	/** When the session was made, whenever that was: no rest is older. */
	private born: number | undefined;
	private came: Waker[] = [];
	private parkedWaiting = 0;
	/** When the session said, at rest, that it started again from a park. */
	private wokeParkedAt: number | undefined;
	/** The harness the session last started again on, until its next call. */
	private restartedOnto: string | undefined;
	/** The session summed its context up since its last call that sent a prompt. */
	private compacted = false;
	/** Its last write to the cache was kept five minutes only. */
	private shortKept = false;
	private open: OpenWake | undefined;
	private readonly wakes: Wake[] = [];
	private readonly restarts: Restart[] = [];
	private idleMs = 0;
	private parkedMs = 0;
	private calls = 0;
	private cost = 0;

	/**
	 * `day` is a UTC date, `YYYY-MM-DD`. `seen` holds the calls other
	 * logs already counted, since a fork copies its history.
	 */
	constructor(day: string, seen: Set<string> = new Set()) {
		this.from = Date.parse(`${day}T00:00:00.000Z`);
		this.until = this.from + DAY_MS;
		this.days = [-DAY_MS, 0, DAY_MS].map((off) =>
			new Date(this.from + off).toISOString().slice(0, 10),
		);
		this.seen = seen;
	}

	/**
	 * Take one line of the log. One that isn't of the day, the day
	 * before or the day after is skipped unread, as is everything once
	 * the day after's first call was met.
	 */
	feed(line: string): void {
		if (this.past) return;
		if (this.born === undefined && line.startsWith(SESSION_HEAD)) {
			const made = Date.parse(String(parsed(line)?.timestamp));
			if (Number.isFinite(made)) this.born = made;
		}
		if (!this.days.some((day) => line.includes(`"timestamp":"${day}T`))) {
			return;
		}
		const entry = parsed(line);
		if (entry === undefined) return;
		const at = Date.parse(String(entry.timestamp));
		if (!(at >= this.from - DAY_MS && at < this.until + DAY_MS)) return;
		if (entry.type === "session") {
			if (at < this.until) this.began = at;
			return;
		}
		const message = isRecord(entry.message) ? entry.message : undefined;
		if (entry.type === "message" && message?.role === "assistant") {
			this.call(entry, message, at);
		} else if (entry.type === "message" && message?.role === "user") {
			this.came.push({ ...typedOrAutomated(textOf(message.content)), at });
		} else if (entry.type === "custom_message") {
			this.note(entry, at);
		} else if (
			entry.type === "custom" &&
			entry.customType === "reload-restarting"
		) {
			this.restartedOnto = laidBy(entry.data);
		} else if (entry.type === "compaction") {
			this.compacted = true;
		}
	}

	/** What the log said, with a rest still under way counted up to `now`. */
	done(now: number): LogDay {
		this.close();
		const end = Math.min(now, this.until);
		const resting = this.atRest || this.cut;
		if (resting && !this.past) {
			const since = this.lastEnd ?? this.born ?? this.from;
			this.unendedMs = within(since, end, this.from, this.until);
			this.idleMs += this.unendedMs;
			this.parkedMs += Math.min(this.parkedWaiting, this.unendedMs);
		}
		return {
			wakes: this.wakes,
			restarts: this.restarts,
			idleMs: this.idleMs,
			parkedMs: Math.min(this.parkedMs, this.idleMs),
			calls: this.calls,
			cost: this.cost,
			resting,
			unendedMs: this.unendedMs,
		};
	}

	/** A message the harness put in the conversation: a mesh message, or a note. */
	private note(entry: Readonly<Record<string, unknown>>, at: number): void {
		const kind = String(entry.customType ?? "");
		const details = isRecord(entry.details) ? entry.details : {};
		if (kind === "park-woke") {
			// Said mid-run it is no word of a rest: only a session at rest
			// was parked.
			if (this.atRest || this.cut) {
				this.parkedWaiting += this.parkedWithin(details, at);
				this.wokeParkedAt = at;
			}
			this.came.push({ by: "parked", meant: true, at });
			return;
		}
		if (kind !== "mesh") {
			// One that opens as an automated turn does is a job's report or
			// the harness asking for a turn; any other note starts none.
			const text = textOf(entry.content);
			const asks = isAutomatedText(text);
			this.came.push(
				asks && typedOrAutomated(text).by === "job"
					? { by: "job", meant: true, at }
					: { by: "harness", kind, meant: true, at, rides: !asks },
			);
			return;
		}
		const said = meshSaid(details) ?? meshHead(textOf(entry.content));
		this.came.push({
			by: "mesh",
			...said,
			at,
			...(details.turn === false ? { rides: true } : {}),
		});
	}

	/** How much of the park a wake's note tells of lies within the day. */
	private parkedWithin(
		details: Readonly<Record<string, unknown>>,
		at: number,
	): number {
		const rested = amount(details.restedMs);
		const woke = Date.parse(String(details.wokeAt));
		const until = Number.isFinite(woke) ? woke : at;
		return within(until - rested, until, this.from, this.until);
	}

	/** One model call: a wake where the session rested, else a step of the run under way. */
	private call(
		entry: Readonly<Record<string, unknown>>,
		message: Readonly<Record<string, unknown>>,
		ended: number,
	): void {
		const began = startOf(message, ended);
		// A fork copies its history, calls and all: those are the log's it
		// was copied from, and so are the rests between them.
		if (!this.fresh(entry, ended)) {
			this.came = [];
			this.restartedOnto = undefined;
			this.compacted = false;
			this.wokeParkedAt = undefined;
			return;
		}
		const gap = this.lastEnd === undefined ? undefined : began - this.lastEnd;
		const rested =
			this.atRest || (this.cut && gap !== undefined && gap >= TOGETHER_MS);
		if (began >= this.until) {
			// The day after's first call ends whatever rest the day left open.
			this.close();
			if (rested) this.rested(began);
			this.past = true;
			return;
		}
		const usage = usageOf(message);
		const counted = began >= this.from;
		// A restart's first call is one that sent a prompt, soon enough
		// after the call before that the cache it wrote was still kept:
		// past that, the rest is why it read cold, not the restart.
		const kept = this.shortKept ? CACHE_WINDOW_MS : HOUR_MS;
		const restarted =
			this.restartedOnto !== undefined &&
			usage.sent &&
			(gap === undefined || gap < kept);
		if (rested) {
			this.close();
			const waker = this.wokenBy(began);
			this.rested(began);
			if (counted) {
				this.open = {
					at: new Date(began).toISOString(),
					began,
					acted: ended,
					from: this.sentOrCame(waker),
					restedMs: gap ?? null,
					parked: this.fromPark(waker),
					restarted,
					compacted: this.compacted && usage.sent,
					waker,
					warm: usage.warm,
					short: this.shortKept,
					firstCost: usage.cost,
					firstWrite: usage.write,
					calls: 0,
					tools: 0,
					waits: 0,
					runCost: 0,
				};
			}
		}
		if (counted) {
			this.calls += 1;
			this.cost += usage.cost;
			if (restarted && this.restartedOnto !== undefined) {
				this.restarts.push({
					laid: this.restartedOnto,
					read: usage.read,
					cost: usage.cost,
					...(this.compacted ? { compacted: true as const } : {}),
				});
			}
		}
		// A call cut short before it sent a prompt says nothing of the
		// cache, so the restart and the compaction wait for the next one.
		if (usage.sent) {
			this.restartedOnto = undefined;
			this.compacted = false;
		}
		this.wokeParkedAt = undefined;
		if (usage.short !== undefined) this.shortKept = usage.short;
		if (this.open !== undefined) {
			const tools = toolCalls(message.content);
			this.open.calls += 1;
			this.open.runCost += usage.cost;
			this.open.tools += tools.length;
			this.open.waits += tools.filter(onlyWaits).length;
		}
		this.lastEnd = ended;
		this.cut = CUT_SHORT.has(message.stopReason);
		this.atRest = !this.cut && message.stopReason !== GOES_ON;
		this.came = [];
		if (this.atRest) this.close();
	}

	/**
	 * What woke it: its start where the log began within the count and
	 * holds no call before this one, else a message that came in as the
	 * call began. Of several that came in together, one that starts a
	 * turn is taken before a note that waits for one, and of those one
	 * meant for it before one that is context; word of a park is taken
	 * only where nothing else came.
	 */
	private wokenBy(began: number): Waker {
		if (this.lastEnd === undefined && this.began !== undefined) {
			return { by: "start", meant: true };
		}
		const last = this.came.at(-1);
		if (last === undefined) return { by: "unknown", meant: true };
		const together = this.came.filter(
			(one) => (one.at ?? 0) >= began - TOGETHER_MS,
		);
		const starts = (some: readonly Waker[]) =>
			some.filter((one) => one.by !== "parked" && one.rides !== true);
		const near = starts(together);
		return (
			near.find((one) => one.meant) ??
			near[0] ??
			starts(this.came).at(-1) ??
			this.came.filter((one) => one.by !== "parked").at(-1) ??
			last
		);
	}

	/**
	 * Whether the rest a wake ended was a park: the session said it
	 * started again from one, and what woke it is that word or came in
	 * with it. A message that reached a cell long since started again
	 * found it holding its process.
	 */
	private fromPark(waker: Waker): boolean {
		const woke = this.wokeParkedAt;
		if (woke === undefined) return false;
		if (waker.by === "parked") return true;
		return waker.at !== undefined && Math.abs(waker.at - woke) <= TOGETHER_MS;
	}

	/**
	 * When what woke it was sent, where it says a time that can be:
	 * within the rest and no later than it reached the log. The sender
	 * stamped it by its own clock, so any other is taken as when it
	 * reached the log.
	 */
	private sentOrCame(waker: Waker): number | undefined {
		const { sent, at } = waker;
		if (sent === undefined || at === undefined || sent > at) return at;
		return this.lastEnd !== undefined && sent < this.lastEnd ? at : sent;
	}

	/** Book the rest that a call beginning at `began` ended. */
	private rested(began: number): void {
		const since = this.lastEnd ?? this.born ?? this.from;
		const idle = within(since, began, this.from, this.until);
		this.idleMs += idle;
		this.parkedMs += Math.min(this.parkedWaiting, idle);
		this.parkedWaiting = 0;
	}

	/** Whether no log fed before this one held the call. */
	private fresh(
		entry: Readonly<Record<string, unknown>>,
		ended: number,
	): boolean {
		const key = `${String(entry.id)}@${ended}`;
		if (this.seen.has(key)) return false;
		this.seen.add(key);
		return true;
	}

	/** End the run under way, and keep its wake. */
	private close(): void {
		const wake = this.open;
		if (wake === undefined) return;
		this.open = undefined;
		const from = wake.from;
		this.wakes.push({
			at: wake.at,
			restedMs: wake.restedMs,
			by: wake.waker.by,
			...(wake.waker.kind === undefined ? {} : { kind: wake.waker.kind }),
			...(wake.waker.reach === undefined ? {} : { reach: wake.waker.reach }),
			meant: wake.waker.meant,
			...(wake.waker.at === undefined
				? {}
				: { lagMs: Math.max(0, wake.began - wake.waker.at) }),
			...(wake.parked ? { parked: true as const } : {}),
			...(from === undefined ? {} : { actMs: Math.max(0, wake.acted - from) }),
			warm: wake.warm,
			...(wake.short ? { short: true as const } : {}),
			...(wake.restarted ? { restarted: true as const } : {}),
			...(wake.compacted ? { compacted: true as const } : {}),
			firstCost: wake.firstCost,
			firstWrite: wake.firstWrite,
			calls: wake.calls,
			tools: wake.tools,
			runCost: wake.runCost,
			outcome: outcomeOf(wake.tools, wake.waits),
		});
	}
}

/**
 * The harness a `reload-restarting` entry says the session started
 * again on, by the end of its name. Undefined for one that says the
 * session stayed after all, or that names no laid harness, as a
 * reload onto a folder does.
 */
function laidBy(data: unknown): string | undefined {
	if (!isRecord(data) || data.stayed === true) return undefined;
	if (typeof data.laid !== "string") return undefined;
	return data.laid.split("/").at(-1)?.split("-").at(-1) || undefined;
}

/** Whom a mesh message's addresses and groups reach. */
function reachOf(to: readonly string[]): Reach {
	if (to.some((one) => one.includes("#"))) return "group";
	return to.length > 1 ? "several" : "alone";
}

/** What a mesh message is to the cell it reached. */
type MeshSaid = Pick<Waker, "kind" | "reach" | "meant" | "sent">;

/**
 * One mesh message judged: context sent to more than the cell isn't
 * meant for it unless it `answers`, which news the mesh gave a turn as
 * the word the cell rests on does too, though it names no thread.
 */
function judged(
	intent: string,
	to: readonly string[],
	answers: boolean,
): MeshSaid {
	const reach = reachOf(to);
	return {
		kind: intent,
		reach,
		meant: !CONTEXT_ONLY.has(intent) || answers || reach === "alone",
	};
}

/**
 * What a delivery's messages say, as its entry keeps them: the one that
 * starts a turn where any does, since a delivery hands over every
 * message that waited and context put to the cell alone waits with the
 * rest until a question, a hold or an answer begins the turn. Read from
 * the first that waited, a parked cell's seconds to its first act ran
 * from context sent a quarter of an hour before the question that woke
 * it. An answer starts a turn only where the mesh's own reason for the
 * message, kept beside it, says it answers a question the cell sent or
 * comes from the peer it rests blocked on: a message that answers
 * another's is context still. With none that starts a turn, one meant
 * for the cell, else the first.
 */
function meshSaid(
	details: Readonly<Record<string, unknown>>,
): MeshSaid | undefined {
	const messages = Array.isArray(details.messages)
		? details.messages.filter(isRecord)
		: [];
	const why = Array.isArray(details.why) ? details.why.map(String) : [];
	const each = messages.map((message, index) => {
		const sent = Date.parse(String(message.at));
		const intent = String(message.intent ?? "");
		const awaited = AWAITED.has(why[index] ?? "");
		return {
			starts: !CONTEXT_ONLY.has(intent) || awaited,
			said: {
				...judged(
					intent,
					Array.isArray(message.to) ? message.to.map(String) : [],
					awaited || typeof message.re === "string",
				),
				...(Number.isFinite(sent) ? { sent } : {}),
			},
		};
	});
	const began =
		each.find((one) => one.starts) ??
		each.find((one) => one.said.meant) ??
		each[0];
	return began?.said;
}

/** The same from a delivery's first line, where its entry kept no messages. */
function meshHead(text: string): MeshSaid {
	const head = MESH_HEAD.exec(text);
	const intent = head?.[1];
	if (head === null || intent === undefined) return { meant: true };
	return judged(intent, (head[2] ?? "").split(", "), head[3] !== undefined);
}

/** A run that called no tool did nothing; one whose every call only waited, waited. */
function outcomeOf(tools: number, waits: number): Outcome {
	if (tools === 0) return "nothing";
	return waits === tools ? "waited" : "acted";
}

/** The part of `since` to `until` that lies within `from` to `to`, never negative. */
function within(
	since: number,
	until: number,
	from: number,
	to: number,
): number {
	return Math.max(0, Math.min(until, to) - Math.max(since, from));
}

/** What a user message was: a job's report, another note of the harness's, or a typed line. */
function typedOrAutomated(text: string): Waker {
	if (text.trimStart().startsWith(OUTBOX_HEADER)) {
		return { by: "job", meant: true };
	}
	return isAutomatedText(text)
		? { by: "harness", kind: "automated", meant: true }
		: { by: "person", meant: true };
}

/** When a call began: its own stamp, else its end less how long it took. */
function startOf(
	message: Readonly<Record<string, unknown>>,
	ended: number,
): number {
	const stamp = Number(message.timestamp);
	if (Number.isFinite(stamp) && stamp > 0 && stamp <= ended) return stamp;
	const took = Number(message.durationMs);
	return Number.isFinite(took) && took > 0 ? ended - took : ended;
}

/**
 * A call's cost, what of it wrote the cache, whether it sent a prompt
 * at all and how much of it was read from the cache, and whether what
 * it wrote there is kept five minutes only: undefined where it wrote
 * nothing, and false where its usage doesn't say how much was written
 * to be kept an hour, as another provider's doesn't.
 */
function usageOf(message: Readonly<Record<string, unknown>>): {
	cost: number;
	write: number;
	sent: boolean;
	warm: boolean;
	read: CacheRead;
	short: boolean | undefined;
} {
	const usage = isRecord(message.usage) ? message.usage : {};
	const cost = isRecord(usage.cost) ? usage.cost : {};
	const read = amount(usage.cacheRead);
	const wrote = amount(usage.cacheWrite);
	const prompt = amount(usage.input) + read + wrote;
	const warm = prompt === 0 || read / prompt >= WARM_SHARE;
	return {
		cost: amount(cost.total),
		write: amount(cost.cacheWrite),
		sent: prompt > 0,
		warm,
		read: warm ? "warm" : read === 0 ? "none" : "part",
		short: wrote > 0 ? usage.cacheWrite1h === 0 : undefined,
	};
}

/** The tool calls an assistant message made. */
function toolCalls(content: unknown): Readonly<Record<string, unknown>>[] {
	if (!Array.isArray(content)) return [];
	return content.filter(isRecord).filter((part) => part.type === "toolCall");
}

/** Whether a tool call only waits or says where the session stands. */
function onlyWaits(call: Readonly<Record<string, unknown>>): boolean {
	const name = String(call.name ?? "");
	const asked = isRecord(call.arguments) ? call.arguments : {};
	if (name === "standing") return true;
	// Reading or listing its jobs changes nothing; stopping one does.
	if (name === "jobs") return asked.action !== "stop";
	return name === "bash" && ONLY_SLEEPS.test(String(asked.command ?? ""));
}

/** A message's text: a string as it is, or its text parts joined. */
function textOf(content: unknown): string {
	if (typeof content === "string") return content;
	if (!Array.isArray(content)) return "";
	return content
		.map((part) => (isRecord(part) ? part.text : undefined))
		.filter((text) => typeof text === "string")
		.join(" ");
}

/** A finite number at least zero, else zero. */
function amount(value: unknown): number {
	const number = Number(value);
	return Number.isFinite(number) && number > 0 ? number : 0;
}

/** A log line as a record, or undefined where it isn't JSON. */
function parsed(line: string): Readonly<Record<string, unknown>> | undefined {
	try {
		const value: unknown = JSON.parse(line);
		return isRecord(value) ? value : undefined;
	} catch {
		// A line cut short by a crash is no entry; the next line is read.
		return undefined;
	}
}
