/**
 * When a session at rest takes a harness laid since it last reloaded.
 *
 * A session follows the harness laid for it by reloading, or by being
 * started again, once nothing would be lost
 * (extensions/reload-workflow/follow.ts and room.ts). For a session
 * nobody works in, that moment is always: on 16 December 2026 a
 * machine with a dozen idle sessions took three lays in an hour, and
 * in the four minutes after one of them five idle sessions each cost
 * 5.9 to 10.9% of a core, against 4.75 for one that did not reload.
 * Code a session doesn't run can wait: nothing in it is used until the
 * session next makes a run.
 *
 * So a session at rest takes a laid harness only once it has made a
 * run since it last reloaded, or an hour has passed since the lay it
 * lacks was laid, whichever is first. One that works takes each lay as
 * its run ends, as before; one that doesn't reloads at most once an
 * hour however many lays land, and takes a lay no later than that
 * hour, and its place in the spread, after the later of the lay and
 * its own last reload.
 *
 * Nothing here is kept across a process: a pi that starts begins on
 * what is laid, has made no run and was loaded just then, so it has
 * nothing to forget that would make it reload sooner. Within one, a
 * session's last run and last reload are kept in the session's cell,
 * since a host's conversations share the code they loaded and each
 * rests by its own. On plain pi that cell is the process's, so a new
 * session begun in it counts the last one's run as its own, and takes
 * the next lay as before.
 */

import { lstatSync } from "node:fs";
import { type SessionRef, sessionCell } from "../../core/session/index.ts";

/**
 * How long a session that has made no run since it last reloaded
 * leaves a laid harness before it takes it.
 */
export const REST_MS = 60 * 60_000;

/** Where a session at rest stands against the lay it lacks. */
export interface Rest {
	/** When the first lay it lacks was laid, epoch ms. */
	readonly laidAt: number;
	/** When it last reloaded, or its code was first loaded, epoch ms. */
	readonly reloadedAt: number;
	/** Whether it has made a run since then. */
	readonly ranSince: boolean;
}

/**
 * Whether a session at rest takes the lay it lacks `now`, or the time
 * to look again: now where it has made a run since it last reloaded,
 * else once `restMs` has passed since the lay was laid. The time is
 * counted from its last reload where the lay reads as older than that,
 * as a lay misread does and one a reload didn't take, so no reading
 * has an idle session reload twice inside the time.
 */
export function takesLaid(
	rest: Rest,
	now: number,
	restMs: number = REST_MS,
): "now" | number {
	if (rest.ranSince) return "now";
	const again = Math.max(rest.laidAt, rest.reloadedAt) + restMs;
	return now >= again ? "now" : again;
}

/**
 * When a session last began a run, kept with the session and not with
 * the code: a reload must not forget a run made before it, or a run
 * begun as the reload landed would read as none.
 */
const RAN_CELL = "agentic-harness.reload.ran-at";

/** Note that the session `ref` names began a run, at `now`. */
export function noteRun(ref: SessionRef, now: number = Date.now()): void {
	sessionCell<number>(RAN_CELL, ref).set(now);
}

/** Whether the session `ref` names began a run at or after `since`. */
export function ranSince(ref: SessionRef, since: number): boolean {
	const ran = sessionCell<number>(RAN_CELL, ref).get();
	return ran !== undefined && ran >= since;
}

/** When a session last reloaded in place, kept with it likewise. */
const RELOADED_CELL = "agentic-harness.reload.reloaded-at";

/** Note that the session `ref` names reloaded in place, at `now`. */
export function noteReload(ref: SessionRef, now: number = Date.now()): void {
	sessionCell<number>(RELOADED_CELL, ref).set(now);
}

/**
 * Whether the session `ref` names has reloaded in place: on plain pi,
 * whether its process has since it began, whatever session it held.
 */
export function reloadedInPlace(ref: SessionRef): boolean {
	return (sessionCell<number>(RELOADED_CELL, ref).get() ?? 0) > 0;
}

/**
 * When the session `ref` names last reloaded: the later of the reload
 * noted for it and `loadedAt`, when the code it runs was loaded, which
 * is all a session that never reloaded in place has.
 */
export function lastReloadAt(ref: SessionRef, loadedAt: number): number {
	return Math.max(sessionCell<number>(RELOADED_CELL, ref).get() ?? 0, loadedAt);
}

/**
 * When the link at `link` was last laid: the link's own time, which
 * whatever lays a harness under a link moves as it lays. Nothing where
 * no link is there to read.
 */
export function linkLaidAt(link: string): number | undefined {
	try {
		return lstatSync(link).mtimeMs;
	} catch {
		// No link, or one that can't be read: it says no time.
		return undefined;
	}
}
