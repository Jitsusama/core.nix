/**
 * What holds the idle clock's park of a session on a worker machine,
 * beyond what holds any park.
 *
 * Its person's Park there is their own choice at the moment they make
 * it. The clock parks unasked, with nobody at the machine, so it parks
 * only a session whose wake is shown to come back as itself: started
 * with what it runs with, in a folder that still stands, in the tree
 * its worker machine cut for it, where its conversation was made.
 * A wake that begins elsewhere stops at pi's own question of whether
 * to fork the conversation, at a terminal nobody is at, and the asker
 * sees a peer that woke and never answers (a session sat deaf so for
 * 32 minutes on 16 December). A start made again is held to the same
 * (reload-workflow's room.ts), and a wake is begun the same way.
 *
 * A wake names the session by its id with its model flags alone
 * (laid.ts's `againCommand`), and the machine's launcher adds its own
 * words before them as it did at the start: no extension but the
 * harness's, no approval asked, the session folder, the skills and one
 * palette of tools. Those a wake gets again. Read as a plain pi's are,
 * where a restart drops what it isn't given, they held every park: on
 * 16 December the first worker machine switched on parked none of 50
 * idle sessions, each kept awake as one whose wake «would drop
 * --no-extensions, --no-approve, --session-dir, -e», all the
 * launcher's own. What its starter named besides, such as no tools or
 * a palette of its own, a wake does drop, and that still holds the
 * park: woken, the session would do what it was started not to.
 */

import { readFileSync } from "node:fs";
import { beginsElsewhere } from "../../lib/internal/reload/begins-held.ts";
import {
	type BeginsCarried,
	folderMisses,
} from "../../lib/internal/reload/laid.ts";
import { treeMoved } from "../../lib/internal/reload/sprout-tree.ts";
import {
	flagsLost,
	NAMED_PARK_AFTER_MS,
	PARK_AFTER_MS,
	PARK_ENV,
	parkAfterMs,
	parkSwitch,
} from "../../lib/internal/session/park.ts";

/** Why the clock parks no session nothing vouches the wake's folder of. */
export const WAKE_BEGINS_UNTOLD =
	"nothing says its wake would begin in the folder its conversation was made in, and one begun elsewhere stops at a question nobody answers";

/** A session the clock would park, as its wake would be begun. */
export interface Woken {
	/** pi's own arguments: its launcher's words, then its starter's. */
	readonly args: readonly string[];
	/** The folder the session runs in. */
	readonly folder: string | undefined;
	/** Its conversation's record. */
	readonly record: string | undefined;
	/** The folder a worker machine's start reads records from. */
	readonly reads: string;
	/** The launcher's own asking of where a carried session begins. */
	readonly begins?: BeginsCarried;
}

/**
 * The flags a worker machine's launcher gives every start, a wake's
 * among them, and a starter may not name for itself or names to no
 * other end: as every session of one such machine ran on 16 December.
 */
const LAUNCHER_GIVES = new Set([
	"--no-extensions",
	"-ne",
	"--no-approve",
	"-na",
	"--session-dir",
	"-e",
	"--extension",
	"--skill",
]);

/** The flag naming a palette of tools, of which the launcher gives one. */
const PALETTE = new Set(["--tools", "-t"]);

/**
 * The flags in pi's arguments that a wake on a worker machine would
 * not give it again: those a restart drops anywhere (`flagsLost`), less
 * what the machine's launcher gives each start. The launcher's words
 * come first, so the first palette named is its own and a second is
 * the starter's, which a wake drops.
 */
export function wakeDrops(args: readonly string[]): string[] {
	let palettes = 0;
	return flagsLost(args).filter((flag) => {
		if (LAUNCHER_GIVES.has(flag)) return false;
		if (!PALETTE.has(flag)) return true;
		palettes += 1;
		return palettes > 1;
	});
}

/**
 * Why a wake of `seat` would not come back as the session it is, or
 * nothing where everything read here says it would. Read from the
 * machine alone, starting no program, so a look asks it each minute.
 */
export function wakeAstray(
	seat: Woken,
	env: NodeJS.ProcessEnv = process.env,
): string | undefined {
	const lost = wakeDrops(seat.args);
	if (lost.length > 0) return `its wake would drop ${lost.join(", ")}`;
	const nowhere = folderMisses(seat.folder);
	if (nowhere !== undefined) return nowhere;
	const moved = treeMoved(seat.folder, env);
	if (moved !== undefined) return moved;
	return beginsElsewhere(seat, env) === undefined
		? undefined
		: WAKE_BEGINS_UNTOLD;
}

/**
 * The lines of the switch at `path`, read once: nothing where no
 * switch is written, and `unread` where one stands that can't be
 * read.
 */
function switchSays(path: string): readonly string[] | "unread" | undefined {
	try {
		return readFileSync(path, "utf8")
			.split("\n")
			.map((line) => line.trim())
			.filter((line) => line !== "");
	} catch (error) {
		const none =
			error instanceof Error && "code" in error && error.code === "ENOENT";
		return none ? undefined : "unread";
	}
}

/**
 * How long `session` waits idle before it parks, or nothing while
 * parking is off for it. Off a worker machine that is what its switch
 * and `PI_PARK` say (`parkAfterMs`). On one, a machine with no switch
 * written parks by the usual half hour: a worker machine is made by
 * the hour and nobody writes its switch, so a rule that parks only
 * where one says `on` parks on the machine somebody switched by hand
 * and leaves the rest holding (at 14:58Z on 16 December 180 idle
 * sessions on 11 worker machines each held its process).
 *
 * With parking the default there, what a switch fails to say can no
 * longer mean go. So a switch that stands is believed only for what
 * it says outright: a session it names parks, whatever else it says;
 * `off` parks no other, though `on` or `PI_PARK=on` stand beside it,
 * being the one stop a machine's keeper can write while sessions run;
 * `on`, or `PI_PARK=on`, parks every session. One that says none of
 * those (read empty as it is rewritten, `off` mistyped, another
 * session's name alone) parks none, and so does one that can't be
 * read. `PI_PARK=off` keeps its session out whatever the switch says.
 */
export function idleWaitMs(
	session: string,
	env: NodeJS.ProcessEnv,
	switchPath: string = parkSwitch(),
	worker: boolean,
): number | undefined {
	if (!worker) return parkAfterMs(session, env, switchPath);
	if (env[PARK_ENV] === "off") return undefined;
	const says = switchSays(switchPath);
	if (says === undefined) return PARK_AFTER_MS;
	if (says === "unread") return undefined;
	if (session !== "" && says.includes(session)) return NAMED_PARK_AFTER_MS;
	if (says.includes("off")) return undefined;
	return says.includes("on") || env[PARK_ENV] === "on"
		? PARK_AFTER_MS
		: undefined;
}

/**
 * `asks`, whose answer is kept for `forMs` while it holds the park and
 * asked afresh once it doesn't: each ask starts a program, and only an
 * answer that lets the park go has to be the moment's own.
 */
export function keptWhileHeld(
	asks: () => string | undefined,
	forMs: number,
	now: () => number = Date.now,
): () => string | undefined {
	let held: { at: number; why: string } | undefined;
	return () => {
		if (held !== undefined && now() - held.at < forMs) return held.why;
		const why = asks();
		held = why === undefined ? undefined : { at: now(), why };
		return why;
	};
}
