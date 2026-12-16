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
 * process is known.
 */

import { isRecord } from "../lib/internal/record.ts";

/** A cache older than this is gone where the five-minute cache was asked for. */
export const CACHE_WINDOW_MS = 5 * 60_000;

/** Less of a call's prompt read from the cache than this, and it was cold. */
const WARM_SHARE = 0.5;

const DAY_MS = 86_400_000;

/**
 * Messages that reach the log within this long of a call beginning came
 * in together: one began the turn and the rest rode in with it.
 */
const TOGETHER_MS = 10_000;

/** A stop that asks for tools, so the run goes on. */
const GOES_ON = "toolUse";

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
	/** Whether most of the first call's prompt was read from the cache. */
	readonly warm: boolean;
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
	/** Time at rest within the day, parked or not. */
	readonly idleMs: number;
	/** How much of that it said it was parked for, holding no process. */
	readonly parkedMs: number;
	readonly calls: number;
	readonly cost: number;
	/** Whether it rested as the count ended. */
	readonly resting: boolean;
}

/** A message that came in while a session rested. */
interface Waker {
	readonly by: WakeBy;
	readonly kind?: string;
	readonly reach?: Reach;
	readonly meant: boolean;
	/** When it reached the log. */
	readonly at?: number;
}

/** A wake whose run is still going. */
interface OpenWake {
	at: string;
	began: number;
	restedMs: number | null;
	waker: Waker;
	warm: boolean;
	firstCost: number;
	firstWrite: number;
	calls: number;
	tools: number;
	waits: number;
	runCost: number;
}

const AUTOMATED = "[Automated message, no human input: ";
const JOB_REPORT = `${AUTOMATED}background work is reporting.]`;
/** A mesh message's first line: its intent, whom it went to, and whether it answers. */
const MESH_HEAD =
	/^Mesh message \[[0-9a-f]+\] \((\w+)\) from \S+ to ([^\n]*?) at \d\d:\d\d(, answering)?/;
/** A mesh message that is context only and starts no turn of its own. */
const CONTEXT_ONLY = new Set(["fyi", "finding"]);
/** How a log's first line opens: the session's own record, with when it was made. */
const SESSION_HEAD = '{"type":"session"';
/** A shell command that only waits, then at most says the time: a session's own timer. */
const ONLY_SLEEPS =
	/^\s*sleep\s+\d+\s*(?:(?:;|&&)\s*(?:date|echo|true)\b[^;&|]*)?$/;
/** Tools that change nothing outside the session's own window. */
const WAITING_TOOLS = new Set(["standing", "jobs"]);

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
	private began: number | undefined;
	/** When the session was made, whenever that was: no rest is older. */
	private born: number | undefined;
	private came: Waker[] = [];
	private parkedWaiting = 0;
	private open: OpenWake | undefined;
	private readonly wakes: Wake[] = [];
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
		this.days = [day, new Date(this.from - DAY_MS).toISOString().slice(0, 10)];
		this.seen = seen;
	}

	/** Take one line of the log. One that isn't of the day or the day before is skipped unread. */
	feed(line: string): void {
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
		if (!(at >= this.from - DAY_MS && at < this.until)) return;
		if (entry.type === "session") {
			this.began = at;
			return;
		}
		const message = isRecord(entry.message) ? entry.message : undefined;
		if (entry.type === "message" && message?.role === "assistant") {
			this.call(entry, message, at);
		} else if (entry.type === "message" && message?.role === "user") {
			this.came.push({ ...typedOrAutomated(textOf(message.content)), at });
		} else if (entry.type === "custom_message") {
			this.note(entry, at);
		}
	}

	/** What the log said, with a rest still under way counted up to `now`. */
	done(now: number): LogDay {
		this.close();
		const end = Math.min(now, this.until);
		if (this.atRest) {
			const since = this.lastEnd ?? this.born ?? this.from;
			this.idleMs += within(since, end, this.from, this.until);
		}
		return {
			wakes: this.wakes,
			idleMs: this.idleMs,
			parkedMs: Math.min(this.parkedMs, this.idleMs),
			calls: this.calls,
			cost: this.cost,
			resting: this.atRest,
		};
	}

	/** A message the harness put in the conversation: a mesh message, or a note. */
	private note(entry: Readonly<Record<string, unknown>>, at: number): void {
		const kind = String(entry.customType ?? "");
		if (kind === "park-woke") {
			const details = isRecord(entry.details) ? entry.details : {};
			const rested = Number(details.restedMs);
			if (Number.isFinite(rested) && rested > 0) this.parkedWaiting += rested;
			this.came.push({ by: "parked", meant: true, at });
			return;
		}
		if (kind !== "mesh") {
			this.came.push({ by: "harness", kind, meant: true, at });
			return;
		}
		const head = MESH_HEAD.exec(textOf(entry.content));
		const intent = head?.[1];
		if (head === null || intent === undefined) {
			this.came.push({ by: "mesh", meant: true, at });
			return;
		}
		const reach = reachOf(head[2] ?? "");
		const answers = head[3] !== undefined;
		this.came.push({
			by: "mesh",
			kind: intent,
			reach,
			meant: !CONTEXT_ONLY.has(intent) || answers || reach === "alone",
			at,
		});
	}

	/** One model call: a wake where the session rested, else a step of the run under way. */
	private call(
		entry: Readonly<Record<string, unknown>>,
		message: Readonly<Record<string, unknown>>,
		ended: number,
	): void {
		const began = startOf(message, ended);
		const usage = usageOf(message);
		const counted = began >= this.from && this.fresh(entry, ended);
		const gap = this.lastEnd === undefined ? undefined : began - this.lastEnd;
		if (this.atRest) {
			this.close();
			this.rested(began);
			if (counted) {
				this.open = {
					at: new Date(began).toISOString(),
					began,
					restedMs: gap ?? null,
					waker: this.wokenBy(began),
					warm: usage.warm,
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
		}
		if (this.open !== undefined) {
			const tools = toolCalls(message.content);
			this.open.calls += 1;
			this.open.runCost += usage.cost;
			this.open.tools += tools.length;
			this.open.waits += tools.filter(onlyWaits).length;
		}
		this.lastEnd = ended;
		this.atRest = message.stopReason !== GOES_ON;
		this.came = [];
		if (this.atRest) this.close();
	}

	/**
	 * What woke it: its start where the log began within the count and
	 * holds no call before this one, else a message that came in as the
	 * call began. Of several that came in together, one meant for it
	 * that isn't only word of a park is taken before one that is context,
	 * which waits for a turn and rides in with whatever begins one.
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
		return (
			together.find((one) => one.meant && one.by !== "parked") ??
			together.find((one) => one.meant) ??
			last
		);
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
			warm: wake.warm,
			firstCost: wake.firstCost,
			firstWrite: wake.firstWrite,
			calls: wake.calls,
			tools: wake.tools,
			runCost: wake.runCost,
			outcome: outcomeOf(wake.tools, wake.waits),
		});
	}
}

/** Whom a mesh message's list of addresses and groups reaches. */
function reachOf(to: string): Reach {
	if (to.includes("#")) return "group";
	return to.includes(",") ? "several" : "alone";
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
	if (text.startsWith(JOB_REPORT)) return { by: "job", meant: true };
	if (text.startsWith(AUTOMATED)) {
		return { by: "harness", kind: "automated", meant: true };
	}
	return { by: "person", meant: true };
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

/** A call's cost, what of it wrote the cache, and whether its prompt read warm. */
function usageOf(message: Readonly<Record<string, unknown>>): {
	cost: number;
	write: number;
	warm: boolean;
} {
	const usage = isRecord(message.usage) ? message.usage : {};
	const cost = isRecord(usage.cost) ? usage.cost : {};
	const read = amount(usage.cacheRead);
	const prompt = amount(usage.input) + read + amount(usage.cacheWrite);
	return {
		cost: amount(cost.total),
		write: amount(cost.cacheWrite),
		warm: prompt === 0 || read / prompt >= WARM_SHARE,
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
	if (WAITING_TOOLS.has(name)) return true;
	if (name !== "bash") return false;
	const asked = isRecord(call.arguments) ? call.arguments : {};
	return ONLY_SLEEPS.test(String(asked.command ?? ""));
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
