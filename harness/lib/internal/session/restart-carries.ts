/**
 * A plain pi starting again on the log it runs on takes its bash calls
 * with it.
 *
 * A start again used to wait out every job, since a quit stops what it
 * started. On 9 December three sessions on one machine ran code ten to
 * seventeen hours old: each kept a command of its own out, laid again
 * each time the last ended, so the start their moved links asked for
 * was refused every ten minutes and would have been for good.
 *
 * A bash call already outlives a move to a host: the job workflow lets
 * it go unstopped as its session quits, names it in the log, and takes
 * it up under its own id as the log is opened again. A start again in
 * place opens the same log a moment later, so the same carry serves.
 * No move note is written, since a host adopts a session by one.
 *
 * A wait for word goes with a plain pi's start the same way
 * ({@link goesAlong}): its quit writes it in the log and the pi that
 * opens the log waits on under the job's id. On 17 December a session
 * that always held one, grown past 1,300 MB, was refused its start for
 * that wait at a lay and kept what it held. A park that keeps its bash
 * calls in a host takes no wait with it.
 *
 * That quit ends the pi's presence, and its node keeps the records of
 * a session's senses only while it gathers the session: the pi that
 * starts says each sense again and the node takes each anew, at a new
 * count, told how it stands with nothing marked as changed. Read
 * against the marks the wait kept of the node's records, that is no
 * word, and a change made between the quit and the start would never
 * be told. So the wait of a process the park watch armed is written
 * without those marks ({@link startsAnew}), as one carried to another
 * machine is. Every wait is written with what each unit held as it
 * last read it, which any node can say, and the pi that starts is
 * told how a sense stands only where a unit holds something else: no
 * turn for a start, and no change missed. A room's seat, whose node
 * takes its presence away as its link closes, is held the same way
 * (the mesh's tools/sense-carried.ts).
 *
 * Two things join the park watch, which decides the start, to the job
 * workflow, which carries at the quit:
 *
 * - An ask on the bus. The watch lets a call go only where the job
 *   workflow on its bus answers that it carries at a start again. One
 *   loaded from before this answers nothing, so its calls hold the
 *   start as they did: a quit there would stop them and say nothing.
 * - A mark on the process, naming the log its exit starts again on,
 *   set as the watch arms that exit. Nothing takes the watch's armed
 *   exit back, so the watch never takes its mark back: every later
 *   quit of the process starts that log again, a second on or an
 *   hour, through a reload too, and each carries. It is kept on the
 *   process, not on a clock, since a slow shutdown or a clock stepped
 *   back would otherwise stop the calls unsaid and start again all
 *   the same.
 *
 * A room's seat following the harness its node lays starts again the
 * same way and joins by the same two, marking as it arms its exit.
 * Where it stays up after all, its exit taken back, it takes its mark
 * back too. It lets a wait for word go ({@link lostAtStart}): a wait
 * keeps nothing running, may stand for days, and the start waits on
 * in its place. A bash call holds it as before: a room's pi is the
 * second process of a pid space of its own (pid-namespace.ts), which
 * ends with it, so a call there can't be known to outlive its quit.
 * One begun while its node is asked, under a quit by another hand, is
 * still named in the log, so the start says how it ended.
 *
 * So a session that always had a command out never went: each command's
 * end started a turn at once, and the session was busy again before
 * its next look (16 December, sessions many lays behind). A third thing
 * joins the two for that moment:
 *
 * - An ask on the bus, the other way. The job workflow asks, as a
 *   result is free to go and would start a turn, whether a start again
 *   takes that moment ({@link startsAhead}). Where the session's
 *   follower says yes the result stays unsent: the quit writes it in
 *   the log with what it carries, and the start made again says it,
 *   once, so the turn it starts runs on the harness laid. Counted
 *   `ahead` of such results, an end not yet said is no loss
 *   ({@link lostAtStart}). Nobody there to answer reads as no, and the
 *   result goes as it did.
 *
 * Known wrong: a command that never ends has no end to go ahead of, and
 * two that overlap for good never leave a last one, so a session with
 * either keeps the harness it runs.
 */

import type { EventBus } from "@earendil-works/pi-coding-agent";
import { type CarriedWork, findJobHost } from "../../jobs/host.ts";
import { SENSE_WAIT_WORK } from "../../mesh/sense.ts";
import { processGlobal } from "../process/process-global.ts";
import { isRecord } from "../record.ts";
import { isCarriedShell, withinWatch } from "../shell/carried.ts";
import type { Holding } from "./free.ts";

/**
 * Asked by the park watch before it lets a session's calls and its
 * wait go, and by a room's seat before it lets its wait go.
 */
const RESTART_CARRIES = "session:restart-carries:v1";

/**
 * Asked by the job workflow before it says a result that would start
 * a turn, of whoever starts its session again.
 */
const START_AHEAD = "session:start-ahead:v1";

/**
 * Whether somebody on `bus` starts `session` again ahead of the
 * results its job workflow holds unsent, or is asking its node to:
 * answered before `emit` returns, so nobody there reads as no. A yes
 * keeps them unsent; the asker asks again at its next look.
 */
export function startsAhead(
	bus: Pick<EventBus, "emit">,
	session: string,
): boolean {
	const ask = { session, ahead: false };
	bus.emit(START_AHEAD, ask);
	return ask.ahead === true;
}

/**
 * Answer the job workflow's ask for each session `ahead` says yes to.
 * Returns a disposer.
 */
export function answerStartsAhead(
	bus: Pick<EventBus, "on">,
	ahead: (session: string) => boolean,
): () => void {
	return bus.on(START_AHEAD, (data) => {
		if (!isRecord(data) || typeof data.session !== "string") return;
		if (data.ahead !== true && ahead(data.session)) data.ahead = true;
	});
}

/**
 * Whether somebody on `bus` carries what `session` has out at a start
 * again, each job that names how it is taken up: answered before
 * `emit` returns, so nobody there reads as no.
 */
export function restartCarried(
	bus: Pick<EventBus, "emit">,
	session: string,
): boolean {
	const ask = { session, carried: false };
	bus.emit(RESTART_CARRIES, ask);
	return ask.carried === true;
}

/**
 * Answer the watch's ask for each session `carries` says yes to.
 * Returns a disposer.
 */
export function answerRestartCarries(
	bus: Pick<EventBus, "on">,
	carries: (session: string) => boolean,
): () => void {
	return bus.on(RESTART_CARRIES, (data) => {
		if (!isRecord(data) || typeof data.session !== "string") return;
		if (carries(data.session)) data.carried = true;
	});
}

/**
 * What takes a session's jobs with it: nothing; a park that keeps its
 * bash calls (`calls`); or a plain pi's start again on the log it runs
 * on (`start`).
 */
export type Carrying = false | "calls" | "start";

/**
 * Whether `work` goes with its session `by` what carries it at `now`,
 * rather than holding it: a bash call within its watch by either, and
 * a wait for word by a start alone, which the pi opened on the log
 * waits on in its place. Any other work holds, as nothing does where
 * nothing carries.
 */
export function goesAlong(
	work: CarriedWork,
	by: Carrying,
	now: number,
): boolean {
	if (by === false) return false;
	if (isCarriedShell(work) && withinWatch(work, now)) return true;
	return by === "start" && work.kind === SENSE_WAIT_WORK;
}

/**
 * The logs this process's exit starts pi again on, and of them those
 * a plain pi's park watch armed: absent where a runtime from before
 * that mark made the process's record, so it is made as first marked.
 */
const starting = processGlobal<{
	readonly logs: Set<string>;
	anew?: Set<string>;
}>("agentic-harness.session.restart-carries", () => ({ logs: new Set() }));

/**
 * Mark that this process's exit starts pi again on `log`; `plain`
 * where a plain pi's park watch arms it, whose node then takes the
 * session's senses anew ({@link startsAnew}). Returns how to take the
 * mark back, for an exit that was taken back; a mark that stood
 * before stays.
 */
export function startsAgainOn(log: string, plain = false): () => void {
	const stood = starting.logs.has(log);
	starting.logs.add(log);
	starting.anew ??= new Set();
	const anew = starting.anew;
	const marked = plain && !anew.has(log);
	if (marked) anew.add(log);
	return () => {
		if (!stood) starting.logs.delete(log);
		if (marked) anew.delete(log);
	};
}

/**
 * Whether this process is a plain pi its park watch armed to start
 * again: its quit ends its presence, so its node takes each sense the
 * pi that starts says anew, and what a wait had read of the node's
 * records says nothing of them after that.
 */
export function startsAnew(): boolean {
	return (starting.anew?.size ?? 0) > 0;
}

/**
 * The jobs out on `bus` that a room's seat starting `session` again,
 * on the log it runs on, would lose, named where its job host can say
 * which. Every one where nobody there carries at such a start. Else
 * all but a wait for word, and each end not yet said; `ahead` of the
 * results its job workflow holds unsent ({@link startsAhead}), an end
 * not yet said is none of them, since the quit writes it in the log.
 */
export function lostAtStart(
	bus: Pick<EventBus, "emit">,
	session: string,
	ahead = false,
): Pick<Holding, "jobs" | "heldBy"> {
	const jobs = findJobHost(bus);
	const pending = jobs?.pending?.() ?? 0;
	if (!jobs?.holds || !jobs.running || !restartCarried(bus, session))
		return { jobs: pending };
	const heldBy = jobs.holds((work) => work.kind === SENSE_WAIT_WORK);
	const unsaid = ahead ? 0 : Math.max(0, pending - jobs.running().length);
	return {
		jobs: heldBy.length + unsaid,
		...(heldBy.length > 0 && unsaid === 0 ? { heldBy } : {}),
	};
}

/**
 * Whether a quit of the session writing `log` is one that starts it
 * again on that log: this process's exit was armed to.
 */
export function quitsToStartAgain(log: string | undefined): boolean {
	return log !== undefined && starting.logs.has(log);
}
