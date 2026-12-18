/**
 * Reply So Far Workflow Extension
 *
 * While a reader follows a session's log, the session keeps the
 * message its model is writing, as far as it has got, in a file beside
 * that log, so a page of the session's record shows a long reply as
 * it is written and not only once it lands
 * (lib/internal/logs/so-far.ts has the file, and the follower's mark).
 *
 * It registers no tool and no command, adds nothing to any prompt,
 * writes no session entry and calls no model. With no follower it
 * looks at one name a second while its model writes, and writes
 * nothing.
 */

import type {
	ExtensionAPI,
	ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import {
	clearSoFar,
	dropSoFar,
	followedUntil,
	liftMark,
	soFarOf,
	touchSoFar,
	writeSoFar,
} from "../../lib/internal/logs/so-far.ts";
import { isRecord } from "../../lib/internal/record.ts";

/** How often a session writes its message so far, or looks for a follower, at most. */
export const WRITE_EVERY_MS = 1_000;

/** The log the session writes, or nothing where it keeps none. */
function logOf(ctx: ExtensionContext): string | undefined {
	try {
		return ctx.sessionManager.getSessionFile();
	} catch {
		// A context that outlived its session names no log to write beside.
		return undefined;
	}
}

/** Whether pi's event carries a message of the model's. */
function ofTheModel(event: { readonly message?: unknown }): boolean {
	return isRecord(event.message) && event.message.role === "assistant";
}

export default function replySoFarWorkflow(pi: ExtensionAPI) {
	/** When it last wrote, or looked for a follower. */
	let looked = Number.NEGATIVE_INFINITY;
	/** Until when the last mark seen says a reader follows. */
	let followed = Number.NEGATIVE_INFINITY;
	/** The file it wrote and has not taken away: its log, and what it holds. */
	let standing: { readonly log: string; readonly said: string } | undefined;

	/** Takes the file away: its message landed, its run stopped or it ends. */
	const over = (): void => {
		if (standing !== undefined) dropSoFar(standing.log);
		standing = undefined;
		// The next message is written as soon as its first word comes.
		looked = Number.NEGATIVE_INFINITY;
	};

	/** Whether a reader follows `log` at `moment`, by the mark beside it. */
	const follows = (log: string, moment: number): boolean => {
		const until = followedUntil(log);
		if (until !== undefined && until <= moment) liftMark(log);
		// A mark one follower lifted as it left is laid again by another.
		followed = Math.max(followed, until ?? Number.NEGATIVE_INFINITY);
		return moment < followed;
	};

	/** Keeps `message` as far as it is written, where a reader follows `log`. */
	const wrote = (message: unknown, log: string | undefined): void => {
		const moment = Date.now();
		if (log === undefined || moment - looked < WRITE_EVERY_MS) return;
		looked = moment;
		if (!follows(log, moment)) {
			over();
			looked = moment;
			return;
		}
		const soFar = soFarOf(message);
		if (soFar === undefined) return;
		const said = JSON.stringify(soFar);
		try {
			if (standing?.log === log && standing.said === said) {
				touchSoFar(log, moment);
				return;
			}
			writeSoFar(log, { at: new Date(moment).toISOString(), ...soFar });
			standing = { log, said };
		} catch {
			// A folder that takes no file shows no reply as it is written;
			// the session's work goes on, and its log says the same folder's
			// fault louder.
			standing = undefined;
		}
	};

	pi.on("session_start", async (_event, ctx) => {
		const log = logOf(ctx);
		if (log !== undefined) clearSoFar(log, Date.now());
	});
	pi.on("message_update", async (event, ctx) => {
		if (ofTheModel(event)) wrote(event.message, logOf(ctx));
	});
	pi.on("message_end", async (event) => {
		if (ofTheModel(event)) over();
	});
	pi.on("agent_settled", async () => over());
	pi.on("agent_end", async () => over());
	// Every end of a session comes by here: a quit, a park, a reload, and
	// a log left for another.
	pi.on("session_shutdown", async () => over());
}
