/**
 * Whether the node of the worker machine a session stands on wakes a
 * parked session for a mesh message.
 *
 * A worker machine's node wakes a parked session's hold itself for a
 * message that gives it a turn (mycelium's `node/worker/rouse.rs`),
 * and has since the build of 13 December that judges a wake only where
 * the holds can be read. An older node wakes one for a steer alone, so
 * a session the idle clock parked there would lie unwoken under every
 * question put to it. A node says the commit time of the build it runs
 * as the `revision` of its own machine's row in `mycelium machines`,
 * and says none where it can't; a session asks through its worker
 * socket, as any `mycelium` verb does there. A session whose fence is
 * refused that read is answered no row, and stays awake as on a node
 * that says no build.
 *
 * It is a time and not a commit, so a build cut from a branch that
 * left main before the wake and committed after it would pass; none is
 * cut so (VTE40Q, 16 December). It is read as the session parks and
 * not again: a node put back to an older build leaves what is parked
 * unwoken by a message, so whoever puts one back wakes those first,
 * by the markers in the park folder.
 *
 * A later build is asked of a session that rests on a sense
 * ({@link sensesWakeNot}). A node from before it either let go of a
 * worker session's senses in the moment the session parked, or kept
 * them and held the park for sensing only by a mark of its own, which
 * a session the idle clock parks never gets: it marks its hold itself.
 * On each a made session slept through its change's close until a
 * question woke it. The build asked for puts each unit a parked
 * session senses into the node's ask of its maker, whose word of a
 * move wakes the session as a move the node read itself would.
 */

import { machineNameHere } from "../internal/carry/machine-here.ts";
import { messageOf } from "../internal/carry/message.ts";
import { isRecord } from "../internal/record.ts";
import { byName, type Runs } from "../internal/reload/begins-asked.ts";
import { nodesMycelium } from "./nodes-program.ts";

/**
 * The commit time, in seconds, of the first node build held to wake a
 * parked session for a message: 13 December 2026, 18:12:11 UTC.
 */
export const WAKES_SINCE = 1_797_185_531;

/**
 * How far ahead of now a revision may say it was committed and still
 * be believed, in seconds: mycelium believes none further ahead.
 */
const AHEAD_MOST = 86_400;

/**
 * The commit time, in seconds, of the first node build that wakes a
 * worker session parked by its own ask when what it senses moves:
 * 18 December 2026, 18:29:55 UTC.
 */
export const SENSES_WAKE_SINCE = 1_797_618_595;

/** How every reason ends: what the build was asked for. */
const UNSHOWN = "so nothing shows it would wake a parked session for a message";

/** How a reason ends where the build was asked for a sense's sake. */
const UNROUSED =
	"so nothing shows it would wake a parked session for what it senses";

/**
 * Why this machine's node can't be taken to wake a parked session for
 * a message, or nothing where it says a build that does. Anything
 * short of that says why: a name unread, a node that doesn't answer,
 * a row with no revision, one mycelium itself believes nothing of, or
 * one from before {@link WAKES_SINCE}.
 */
export function nodeWakesNot(
	env: NodeJS.ProcessEnv = process.env,
	runs: Runs = byName,
	now: () => number = Date.now,
): string | undefined {
	const build = buildHere(env, runs, now);
	if (typeof build === "string") return `${build}, ${UNSHOWN}`;
	return build >= WAKES_SINCE
		? undefined
		: "its worker machine's node is a build from before 13 December, which wakes a parked session for a steer alone and never for a message";
}

/**
 * Why this machine's node can't be taken to wake a parked session
 * when what it senses moves, or nothing where it says a build that
 * does. It is asked each time, with no answer kept: only a session
 * that holds such a sense and is due to park asks, and one on a node
 * that wakes for them parks at the first.
 */
export function sensesWakeNot(
	env: NodeJS.ProcessEnv = process.env,
	runs: Runs = byName,
	now: () => number = Date.now,
): string | undefined {
	const build = buildHere(env, runs, now);
	if (typeof build === "string") return `${build}, ${UNROUSED}`;
	return build >= SENSES_WAKE_SINCE
		? undefined
		: "its worker machine's node is a build from before it woke a parked session for what it senses, so what it rests on would move unheard";
}

/**
 * The commit time of the build this machine's node runs, in seconds,
 * or why it can't be told, in words a reason opens with.
 */
function buildHere(
	env: NodeJS.ProcessEnv,
	runs: Runs,
	now: () => number,
): number | string {
	let revision: unknown;
	try {
		const ran = runs(nodesMycelium(env), [
			"machines",
			machineNameHere(env),
			"-o",
			"json",
		]);
		if (ran.failed !== undefined || ran.status !== 0) {
			const how = ran.failed ?? `exit ${ran.status ?? "none"}`;
			return `its node didn't say what build it runs (${how})`;
		}
		const said: unknown = JSON.parse(ran.stdout);
		const answer = isRecord(said) && isRecord(said.Ok) ? said.Ok : {};
		revision = isRecord(answer.Machine) ? answer.Machine.revision : undefined;
	} catch (error) {
		return `its node's build couldn't be read (${messageOf(error)})`;
	}
	if (typeof revision !== "number" || revision <= 0) {
		return "its node doesn't say what build it runs";
	}
	if (revision > now() / 1000 + AHEAD_MOST) {
		return "its node says a build committed more than a day from now";
	}
	return revision;
}
