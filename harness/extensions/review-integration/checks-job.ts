/**
 * Waiting on CI as a background job.
 *
 * Without it a model waiting on checks either polls a turn at a time,
 * paying for each look, or runs `sleep` in a shell and holds the session
 * for as long as CI takes. Overnight, it does both. `review_see checks`
 * with `watch` hands the waiting to the job host instead: the call
 * returns at once, and the settled result arrives as a message of its
 * own.
 *
 * Only one watch per change at a time in a conversation, so a model that
 * asks twice does not get told twice; another conversation watching the
 * same change is told on its own bus. A look that fails is not a settled result; a run
 * of failures in a row is, and says so, since a watch that can never
 * read anything should not sit there for two hours.
 *
 * Where the machine's node senses the change (`lib/mesh/sense-watch.ts`)
 * the watch asks it for word and looks at the forge when word comes,
 * not on a clock: the node's receptor already reads the change once for
 * every cell, and the half-minute looks were most of what the review
 * tool read of a change's state (438 reads on the desktop on 4 December).
 * It still looks every ten minutes, as a fail-safe for word that never
 * came, and goes back to the half minute where the node refuses the
 * sense, keeps no tray or stops answering.
 *
 * The waiting lives at the forge, not in this process, so a move to a
 * host carries it: the watch is written down as its target and how long
 * it has left, and the host binds the target again and watches on under
 * the same job id.
 *
 * A move to another machine carries less, since its log arrives through
 * a quest's handover, which a fenced command may write, and the watch
 * is run again there with no call of the model's. It is written down as
 * the name a node's receptors know the change by and when it began,
 * and nothing else: the machine it lands on finds the change from the
 * name by a provider that reads its whole shape, gives it two hours
 * from a start no later than its own now, and takes up only so many.
 *
 * Nothing tells a log that came from another machine from one this
 * machine wrote, so the record a move within a machine leaves is read
 * as narrowly: a provider's word, a repository's key and a change's id
 * of plain shapes, and two times held to what a watch begun here could
 * say. Its label, its key, a checkout's path and a remote are made
 * again here or left out, and it counts toward the same few.
 */

import type { EventBus } from "@earendil-works/pi-coding-agent";
import { withCallSignal } from "../../lib/core/exec/index.ts";
import type {
	ChangeRef,
	ChecksRollup,
	ReviewTarget,
} from "../../lib/core/review/index.ts";
import { type SessionRef, sessionSlot } from "../../lib/core/session/index.ts";
import {
	type CarriedWork,
	findJobHost,
	type Job,
	type JobCarry,
} from "../../lib/jobs/index.ts";
import type { Taking } from "../../lib/jobs/take-up.ts";
import {
	findSenseWatcher,
	type SenseWatcher,
} from "../../lib/mesh/sense-watch.ts";
import { changeSense, checksStillRun } from "../../lib/mesh/sensed-change.ts";

/** How often to look. CI takes minutes; a tighter loop is cost with no reader. */
export const CHECKS_POLL_MS = 30_000;

/**
 * How often to look while the node tells of the change: a fail-safe for
 * word that never came, not the way the watch learns of anything.
 */
export const CHECKS_SENSED_MS = 10 * 60_000;

/** How long to keep looking before saying the checks have not settled. */
export const CHECKS_WATCH_MS = 2 * 60 * 60 * 1000;

/** Looks in a row that may fail before the watch gives up. */
export const MAX_FAILED_LOOKS = 5;

/** The kind a carried checks watch is written down as. */
export const CHECKS_WORK = "review-checks";

/** The kind a checks watch is written down as for another machine. */
export const CHECKS_UNIT_WORK = "review-checks-unit";

/**
 * The most watches a move brings one session, from this machine or
 * another: each is a read of a forge every half minute at worst, and
 * a log names as many as whoever wrote it liked.
 */
export const CHECKS_CARRIED_MOST = 6;

/** The longest name of a change taken as one; a provider reads its shape. */
const UNIT_LONGEST = 256;

/** Whether a rollup is still waiting on something. */
export function unsettled(rollup: ChecksRollup): boolean {
	return rollup.state === "pending" || rollup.state === "unreported";
}

/** How a change's checks are read and said. */
export interface ChecksReading {
	readonly read: () => Promise<ChecksRollup | null>;
	readonly render: (rollup: ChecksRollup) => string;
	/** What a node's receptors name the change, where its backend says. */
	readonly unit?: string;
	/**
	 * Whether `unit` alone finds the change again, as its backend reads
	 * one from the name: such a watch goes with a session to another
	 * machine.
	 */
	readonly follows?: boolean;
}

/** What watching a change's checks needs. */
export interface ChecksWatch extends ChecksReading {
	readonly bus: EventBus;
	/** The conversation watching, whose second watch of a change is refused. */
	readonly session?: SessionRef;
	/** What identifies the change, so a second watch on it is refused. */
	readonly key: string;
	/** How the change is named to the model, e.g. `Harbour/app#7`. */
	readonly label: string;
	/** What is watched, written down when a move carries the watch. */
	readonly target?: ReviewTarget;
	readonly pollMs?: number;
	/** How often to look while the node tells of the change. */
	readonly sensedMs?: number;
	readonly watchMs?: number;
	readonly now?: () => number;
}

/** A checks watch as a move writes it down. */
interface CarriedChecks extends CarriedWork {
	readonly kind: typeof CHECKS_WORK;
	readonly key: string;
	readonly label: string;
	readonly target: ReviewTarget;
	readonly startedAt: number;
	readonly watchMs: number;
}

/** A checks watch as another machine takes it up: a name and a start. */
interface CarriedChecksUnit extends CarriedWork {
	readonly kind: typeof CHECKS_UNIT_WORK;
	readonly unit: string;
	readonly startedAt: number;
}

/** Why a watch could not be started. */
export type WatchRefusal = "no-host" | "already-watching";

const WATCHING_SLOT = "agentic-harness.review-integration.checks-watching.v1";

/** The changes a conversation is watching, its own in a host. */
function watchingIn(session?: SessionRef): Set<string> {
	return sessionSlot(WATCHING_SLOT, session, () => new Set<string>());
}

const CARRIED_SLOT = "agentic-harness.review-integration.checks-carried.v1";

/** The watches a conversation took up from a move and still holds. */
function carriedIn(session?: SessionRef): Set<string> {
	return sessionSlot(CARRIED_SLOT, session, () => new Set<string>());
}

/**
 * A change's key or name as the sets above hold one: in lower case,
 * since a forge reads `Harbour/App` and `harbour/app` as one
 * repository, and two spellings of one change are one watch.
 */
function fold(name: string): string {
	return name.toLowerCase();
}

/** A watch under way, which a move can stop without saying anything. */
interface Watching {
	readonly ended: () => boolean;
	readonly stop: () => void;
}

/** What of a watch a move writes down. */
type Carried = Pick<
	ChecksWatch,
	"key" | "label" | "target" | "watchMs" | "unit" | "follows"
>;

/** What a move carries of a watch, or nothing once it has ended. */
function carryOf(
	watch: Carried,
	startedAt: number,
	under: () => Watching | undefined,
): JobCarry | undefined {
	const { target, unit } = watch;
	const gone = () => under()?.ended() === true;
	// Another machine is told the change's name and its start alone:
	// what the target holds beside (a checkout's path, a reference as a
	// backend kept it) is this machine's, and none of it is read there.
	const elsewhere =
		watch.follows === true && unit !== undefined
			? (): CarriedChecksUnit | undefined =>
					gone() ? undefined : { kind: CHECKS_UNIT_WORK, unit, startedAt }
			: undefined;
	if (target === undefined && elsewhere === undefined) return undefined;
	return {
		what: () => {
			if (target === undefined) return elsewhere?.();
			if (gone()) return undefined;
			return {
				kind: CHECKS_WORK,
				key: watch.key,
				label: watch.label,
				target,
				startedAt,
				watchMs: watch.watchMs ?? CHECKS_WATCH_MS,
			} satisfies CarriedChecks;
		},
		...(elsewhere ? { anywhere: elsewhere } : {}),
		handed: () => under()?.stop(),
	};
}

/** Hold the waiting as a job, or say why it cannot be. */
export function watchChecks(watch: ChecksWatch): Job | WatchRefusal {
	const watching = watchingIn(watch.session);
	const key = fold(watch.key);
	if (watching.has(key)) return "already-watching";
	const host = findJobHost(watch.bus);
	if (host === undefined) return "no-host";
	const started = (watch.now ?? Date.now)();
	let armed: Watching | undefined;
	const carry = carryOf(watch, started, () => armed);
	const job = host.start({
		kind: "review",
		label: `checks on ${watch.label}`,
		...(carry ? { carry } : {}),
	});
	watching.add(key);
	armed = arm(
		job,
		watch,
		started,
		() => watching.delete(key),
		findSenseWatcher(watch.bus),
	);
	return job;
}

/**
 * Look at the checks under `job` until they settle: when `senses` has
 * word of the change, where it tells of it, and on a schedule. `over`
 * is called once, as the watch ends. A watch nothing here has read yet
 * looks `first`, at once: a machine that can't read the forge says so
 * in minutes, not after ten of them five times.
 */
function arm(
	job: Job,
	watch: Omit<ChecksWatch, "bus">,
	started: number,
	over: () => void,
	senses: SenseWatcher | undefined,
	first = false,
): Watching {
	const now = watch.now ?? Date.now;
	let ended = false;
	let timer: ReturnType<typeof setInterval> | undefined;
	let unsense: (() => void) | undefined;
	const stop = () => {
		if (ended) return;
		ended = true;
		clearInterval(timer);
		unsense?.();
		unsense = undefined;
		over();
	};

	// Outside the calling tool's signal, which ends when the call returns;
	// every later look would be cancelled by a call long finished.
	withCallSignal(undefined, () => {
		let looking = false;
		// Word came while a look was out: what that look read may be older.
		let again = false;
		let failed = 0;
		// Whether the node's last word was of checks that no longer run.
		let settling = false;
		const pollMs = watch.pollMs ?? CHECKS_POLL_MS;
		const sensedMs = watch.sensedMs ?? CHECKS_SENSED_MS;
		let everyMs: number | undefined;
		/**
		 * Look on the clock the watch's state asks for: the slow one only
		 * while the node tells of the change, its last word was of checks
		 * still running and the last look read the forge. A forge that
		 * can't be read is asked on the half minute, so five failures are
		 * said within minutes where on the slow clock they were most of
		 * an hour; a look that reads it again puts the slow clock back.
		 */
		const pace = () => {
			if (ended) return;
			const slow = unsense !== undefined && !settling && failed === 0;
			const ms = slow ? sensedMs : pollMs;
			if (ms === everyMs) return;
			everyMs = ms;
			clearInterval(timer);
			timer = setInterval(look, ms);
			timer.unref?.();
		};
		const done = (summary: string, failure = false) => {
			stop();
			job.finish({ summary, ...(failure ? { failed: true } : {}) });
		};
		const look = async (): Promise<void> => {
			if (looking || ended) return;
			looking = true;
			try {
				let rollup: ChecksRollup | null;
				try {
					rollup = await watch.read();
					failed = 0;
					pace();
				} catch (error) {
					failed += 1;
					pace();
					if (failed >= MAX_FAILED_LOOKS) {
						const why = error instanceof Error ? error.message : String(error);
						done(
							`Stopped watching checks on ${watch.label}: the last ${MAX_FAILED_LOOKS} looks failed (${why}). Read them again with review_see checks.`,
							true,
						);
					}
					return;
				}
				// Handed on by a move while the look was out: said there.
				if (ended) return;
				if (!rollup) {
					done(`Checks on ${watch.label} are no longer reported.`);
					return;
				}
				if (!unsettled(rollup)) {
					done(
						`Checks on ${watch.label} have settled: ${rollup.state}.\n${watch.render(rollup)}`,
					);
					return;
				}
				if (now() - started >= (watch.watchMs ?? CHECKS_WATCH_MS)) {
					done(
						`Checks on ${watch.label} were still ${rollup.state} after two hours of watching.\n${watch.render(rollup)}`,
					);
				}
			} finally {
				looking = false;
				if (again && !ended) {
					again = false;
					void look();
				}
			}
		};
		const { unit } = watch;
		const sensed =
			unit === undefined
				? undefined
				: senses?.watch(changeSense(unit), {
						word: (record) => {
							// Still running: the slow clock is enough again, where
							// the forge is read.
							settling = !checksStillRun(record, unit);
							pace();
							if (!settling) return;
							// Looked at now, and on the half minute until a look
							// settles it: a read that fails, or a forge a moment
							// behind the node, would else wait out the slow clock.
							if (looking) again = true;
							else void look();
						},
						// Nothing tells of it here any more: look as before.
						lost: () => {
							unsense = undefined;
							pace();
						},
					});
		if (typeof sensed === "function") unsense = sensed;
		pace();
		if (first) void look();

		job.signal.addEventListener("abort", stop, { once: true });
	});
	return { ended: () => ended, stop };
}

/** A word no command reads as a flag and no folder as a way up. */
const PLAIN = "[A-Za-z0-9][\\w.-]{0,99}";

/** A provider's id as a record may name one. */
const PROVIDER = /^[a-z][a-z0-9-]{0,31}$/;

/** A change's id as a record may name one. */
const CHANGE_ID = new RegExp(`^${PLAIN}$`);

/** A repository's key as a record may name one: `github:Harbour/app`. */
const REPO_KEY = new RegExp(`^[a-z][a-z0-9-]{0,31}:${PLAIN}(/${PLAIN}){1,2}$`);

/**
 * The hosted change a record's target names, made again from its
 * provider's word, its repository's key and its id, each of a plain
 * shape; nothing where any is another. No watch is started on a range
 * or a stack, whose checks nothing reports, so a record naming one is
 * not a watch's. What a target holds beside is not read: a checkout's
 * path or a remote would be the record's choice of where a provider
 * runs, and its label the record's choice of what the model is told.
 */
function changeOf(target: unknown): ChangeRef | undefined {
	if (typeof target !== "object" || target === null) return undefined;
	if (!("kind" in target && "change" in target)) return undefined;
	const { kind, change } = target;
	if (kind !== "change" || typeof change !== "object" || change === null)
		return undefined;
	if (!("provider" in change && "id" in change && "repo" in change))
		return undefined;
	const { provider, id, repo } = change;
	if (typeof provider !== "string" || typeof id !== "string") return undefined;
	if (typeof repo !== "object" || repo === null || !("key" in repo))
		return undefined;
	const { key } = repo;
	if (typeof key !== "string") return undefined;
	if (!(PROVIDER.test(provider) && CHANGE_ID.test(id) && REPO_KEY.test(key)))
		return undefined;
	// Named as the providers name a change of a repository of theirs.
	const label = `${key.slice(key.indexOf(":") + 1)}#${id}`;
	return { provider, id, label, repo: { key } };
}

/** A checks watch as read from the record a move left of it. */
interface ReadChecks {
	readonly key: string;
	readonly label: string;
	readonly target: ReviewTarget;
	readonly startedAt: number;
	readonly watchMs: number;
}

/**
 * The checks watch carried work is, read at `now`; nothing when it is
 * not one this version can read. Its times are held to what a watch
 * begun here could say: a start no later than now, and no longer than
 * a watch is given.
 */
function readChecks(work: CarriedWork, now: number): ReadChecks | undefined {
	if (work.kind !== CHECKS_WORK) return undefined;
	const { startedAt, watchMs } = work;
	if (typeof startedAt !== "number" || !Number.isFinite(startedAt))
		return undefined;
	if (typeof watchMs !== "number" || !Number.isFinite(watchMs))
		return undefined;
	const change = changeOf(work.target);
	if (change === undefined) return undefined;
	return {
		key: `${change.provider}:${change.label}`,
		label: change.label,
		target: { kind: "change", change },
		startedAt: Math.min(startedAt, now),
		watchMs: Math.min(Math.max(watchMs, 0), CHECKS_WATCH_MS),
	};
}

/** Whether carried work is a checks watch as another machine wrote one. */
function isCarriedUnit(work: CarriedWork): work is CarriedChecksUnit {
	return (
		work.kind === CHECKS_UNIT_WORK &&
		typeof work.unit === "string" &&
		work.unit.length <= UNIT_LONGEST &&
		typeof work.startedAt === "number" &&
		Number.isFinite(work.startedAt)
	);
}

/** What the process taking a carried watch up says of itself. */
interface TakingHere {
	readonly pollMs?: number;
	readonly sensedMs?: number;
	readonly now?: () => number;
	/** The conversation taking it up, else the one the call runs in. */
	readonly session?: SessionRef;
	/** The bus the session's sense watcher is found on, where there is one. */
	readonly bus?: Pick<EventBus, "emit">;
}

/** What taking a carried watch up needs from the process taking it. */
export interface TakingChecks extends TakingHere {
	/** Bind the target here and say how its checks are read. */
	readonly reading: (
		target: ReviewTarget,
	) => Promise<ChecksReading | undefined>;
}

/** A change found again from its name, and how its checks are read. */
export interface ChecksFound extends ChecksReading {
	/** What identifies the change, as a watch begun here would say it. */
	readonly key: string;
	/** How the change is named to the model, said from its name's parts. */
	readonly label: string;
	readonly target: ReviewTarget;
	readonly unit: string;
}

/** What taking up a watch from another machine needs from this one. */
export interface TakingChecksUnit extends TakingHere {
	/**
	 * Find the change `unit` names, by a provider that reads the whole
	 * name, and say how its checks are read; nothing where none does.
	 */
	readonly found: (unit: string) => Promise<ChecksFound | undefined>;
}

/** The clocks a taken-up watch looks by, where the taker names any. */
function clocksOf(here: TakingHere) {
	return {
		...(here.pollMs !== undefined ? { pollMs: here.pollMs } : {}),
		...(here.sensedMs !== undefined ? { sensedMs: here.sensedMs } : {}),
		...(here.now !== undefined ? { now: here.now } : {}),
	};
}

/**
 * Give a taken-up watch's place back where its job is stopped before
 * the watch is armed, since nothing armed would hear the stop; true
 * where it was stopped before it began, and nothing more is to run.
 */
function stoppedUnarmed(
	job: Job,
	armed: () => boolean,
	leave: () => void,
): boolean {
	if (job.signal.aborted) {
		leave();
		return true;
	}
	job.signal.addEventListener(
		"abort",
		() => {
			if (!armed()) leave();
		},
		{ once: true },
	);
	return false;
}

/**
 * Watch on, here, the checks a move carried in, under the job id it had
 * and to the deadline it started with; nothing when the work is not a
 * watch this version can read, when this session already watches that
 * change, or when it has taken up as many as one may.
 */
export function takeUpChecks(
	work: CarriedWork,
	here: TakingChecks,
): Taking | undefined {
	const read = readChecks(work, (here.now ?? Date.now)());
	if (read === undefined) return undefined;
	const { label, target, startedAt } = read;
	const name = fold(read.key);
	const watching = watchingIn(here.session);
	const carried = carriedIn(here.session);
	if (watching.has(name) || carried.size >= CHECKS_CARRIED_MOST)
		return undefined;
	watching.add(name);
	carried.add(name);
	const watch = { ...read, ...clocksOf(here) };
	let armed: Watching | undefined;
	// Over: handed on, stopped, ended or not to be read here.
	let over = false;
	const leave = () => {
		over = true;
		watching.delete(name);
		carried.delete(name);
	};
	// Until the target is bound here, a move hands on the watch as it
	// was read, and one handed on has nothing left to hand again.
	const binding: Watching = { ended: () => over, stop: leave };
	// Bound, it moves on as a watch begun here does: where its backend
	// reads its name back, to another machine too.
	let carry = carryOf(watch, startedAt, () => binding);
	return {
		carry: {
			what: () => carry?.what(),
			anywhere: () => carry?.anywhere?.(),
			handed: () => carry?.handed(),
		},
		start: (job) => {
			if (stoppedUnarmed(job, () => armed !== undefined, leave)) return;
			const cannot = (why: string) => {
				leave();
				job.finish({
					summary: `Checks on ${label} were being watched when this session moved here, but they can't be read here (${why}). Read them again with review_see checks.`,
					failed: true,
				});
			};
			here.reading(target).then(
				(reading) => {
					if (job.signal.aborted || over) return;
					if (reading === undefined) {
						cannot("no provider serves the change");
						return;
					}
					const bound = { ...watch, ...reading };
					armed = arm(
						job,
						bound,
						startedAt,
						leave,
						here.bus && findSenseWatcher(here.bus),
					);
					carry = carryOf(bound, startedAt, () => armed);
				},
				(error: unknown) => {
					if (job.signal.aborted || over) return;
					cannot(error instanceof Error ? error.message : String(error));
				},
			);
		},
	};
}

/** How a watch that can't go on here opens what it says: no name from a record. */
const CAME =
	"A watch of a change's checks came with this session to this machine";

/**
 * Watch on, on this machine, the checks a move from another carried
 * in, under the job id it had; nothing when the work is not such a
 * watch, when this session already took that name up, or when it has
 * taken up as many as one may.
 *
 * The record is a change's name and a start. The name is said to
 * nobody until a provider has read the whole of it, the start is held
 * no later than now, and the watch is given the two hours any watch
 * is: nothing the record says is how long, how often or what is read.
 */
export function takeUpChecksUnit(
	work: CarriedWork,
	here: TakingChecksUnit,
): Taking | undefined {
	if (!isCarriedUnit(work)) return undefined;
	const carried = carriedIn(here.session);
	const { unit } = work;
	const name = fold(unit);
	if (carried.has(name) || carried.size >= CHECKS_CARRIED_MOST)
		return undefined;
	carried.add(name);
	const startedAt = Math.min(work.startedAt, (here.now ?? Date.now)());
	const again: CarriedChecksUnit = { kind: CHECKS_UNIT_WORK, unit, startedAt };
	let armed: Watching | undefined;
	// Over before it was found: handed on, stopped, or not to be read.
	let over = false;
	const leave = () => {
		over = true;
		carried.delete(name);
	};
	// Until the change is found here the watch moves on as it came,
	// made afresh from what was read of the record; once found, as any
	// watch begun here does.
	const unfound: JobCarry = {
		what: () => (over ? undefined : again),
		anywhere: () => (over ? undefined : again),
		handed: leave,
	};
	let carry = unfound;
	return {
		carry: {
			what: () => carry.what(),
			anywhere: () => carry.anywhere?.(),
			handed: () => carry.handed(),
		},
		start: (job) => {
			if (stoppedUnarmed(job, () => armed !== undefined, leave)) return;
			const cannot = (said: string) => {
				leave();
				job.finish({
					summary: `${said} Read them again with review_see checks.`,
					failed: true,
				});
			};
			here.found(unit).then(
				(found) => {
					if (job.signal.aborted || over) return;
					if (found === undefined || found.unit !== unit) {
						cannot(
							`${CAME}, but no provider here reads the name it was written down by.`,
						);
						return;
					}
					const watching = watchingIn(here.session);
					const key = fold(found.key);
					if (watching.has(key)) {
						leave();
						job.finish({
							summary: `Checks on ${found.label} are watched here under another job already, so this watch of them, which came with the session, ends.`,
						});
						return;
					}
					watching.add(key);
					const watch = { ...found, ...clocksOf(here) };
					armed = arm(
						job,
						watch,
						startedAt,
						() => {
							watching.delete(key);
							carried.delete(name);
						},
						here.bus && findSenseWatcher(here.bus),
						true,
					);
					carry = carryOf(watch, startedAt, () => armed) ?? unfound;
				},
				(error: unknown) => {
					if (job.signal.aborted || over) return;
					const why = error instanceof Error ? error.message : String(error);
					cannot(`${CAME}, but it can't be read here (${why}).`);
				},
			);
		},
	};
}
