/**
 * A following plain pi handing its start to its holder, where a reload
 * handed to its own prompt would not do: what it starts again over,
 * how it says so, and what it does where nothing starts it again.
 *
 * It starts again over extension links that changed since its process
 * started, which a reload resolves through their first targets
 * (lib/internal/reload/extension-links.ts), and over a process grown
 * by reloading in place, which a reload leaves holding what it holds
 * (lib/internal/reload/grown.ts). The follower (follow.ts)
 * decides the moment and holds the machine's turn; this asks the park
 * watch, which answers only when nothing holds the session and nobody
 * may be looking at it.
 */

import type {
	ExtensionAPI,
	ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import {
	type LinkChange,
	namedWithVerdicts,
} from "../../lib/internal/reload/extension-links.ts";
import {
	GROWN_BYTES,
	grown,
	type Image,
} from "../../lib/internal/reload/grown.ts";
import { passTurnOn } from "../../lib/internal/reload/turn.ts";
import type { FollowState } from "../../lib/internal/session/code.ts";
import {
	RESTART_ASK,
	type RestartAsk,
} from "../../lib/internal/session/park.ts";
import { COMMAND, RESTART_ARG } from "./transitions.ts";

/**
 * The entry a session writes as its holder is about to start it again,
 * naming what it starts again over and what came in.
 */
export const RESTARTING_ENTRY = "reload-restarting";

/** What a session would start again over, and how it says so. */
export interface Over {
	/** How each of its reasons opens. */
	readonly says: string;
	/** The same with nothing named, as one with no log to start on says it. */
	readonly unnamed?: string;
	/**
	 * Whether a reload does where nothing starts it again; where none
	 * does, it keeps the code it runs and asks again after a while.
	 */
	readonly orReload: boolean;
	/**
	 * How it says that it reloads since `why` nothing starts it again,
	 * where the why sits beside what it explains (KP0L6A, 17 December
	 * 2026); left out, the reason ends on the why, as the links' does.
	 */
	readonly refused?: (why: string) => string;
	/** What its log entries carry beside the reason. */
	readonly data: Record<string, unknown>;
}

/**
 * A start over extension links that changed. Over links all made again
 * onto the same store folder a reload loads the same code, but not what
 * it imports from outside its folder, so a reload does where no start
 * can; over a link moved onto other code none does.
 */
export function overLinks(changes: LinkChange[]): Over {
	const data = namedWithVerdicts(changes);
	const named = data.links.join(", ");
	return changes.every((change) => change.verdict === "same")
		? {
				says: `its extension links were made again onto the same code (${named})`,
				orReload: true,
				data,
			}
		: {
				says: `its extension links moved (${named})`,
				unnamed: "its extension links moved",
				orReload: false,
				data,
			};
}

/**
 * A start over a process grown by reloading in place, or nothing where
 * `image` hasn't. A reload does where nothing starts it again, as it
 * did before: it loads the same code, and gives nothing back.
 */
export function overGrowth(image: Image): Over | undefined {
	if (!grown(image)) return undefined;
	const says = `its process has grown past ${GROWN_BYTES / (1024 * 1024)} MB`;
	return {
		says,
		orReload: true,
		refused: (why) =>
			`${says}, and it can't start again (${why}), so it reloads`,
		data: { resident: image.resident },
	};
}

/** What the follower lends a start: its sayings and what it keeps. */
export interface Following {
	/** Say once, in the log and for its presence, why it isn't reloading. */
	sayWhy(
		reason: string,
		data?: Record<string, unknown>,
		state?: FollowState | null,
	): void;
	/** Say for its presence alone what it does. */
	tell(state: FollowState, why: string): void;
	/** Whether the log has this reason already. */
	said(why: string): boolean;
	/** Keep the code it runs, asking nothing again for a while, for `why`. */
	holdOff(why: string): void;
	/** Its holder said it starts the session again. */
	starting(): void;
}

/** A session's start through its holder, as its follower hands it on. */
export interface StartOver {
	/**
	 * Say why a session with a turn put off for its reload asks its
	 * holder for no start; whether it reloads. Where a reload does, it
	 * does. Where none does it waits: the delivery that put the turn off
	 * starts it once this session waits no turn, and the look after that
	 * run asks for the start.
	 */
	turnOwed(over: Over): boolean;
	/**
	 * Have the holder start this session again on its own log. The park
	 * watch answers only when nothing holds the session (a bash call
	 * within its watch and a wait for word don't: each goes with the
	 * start) and nobody may be
	 * looking at it, and it carries the fence and the spawner (#1345).
	 * Refused where a reload does, it says why once and reloads; where
	 * none does, the session keeps the code it runs, asks again after a
	 * while, and says why once for each reason. Answers whether that was
	 * handled here, so false means reload.
	 */
	restart(over: Over, reason: string, going?: () => void): boolean;
}

/** The start of the session `ctx` names, held by `holder` in the turns. */
export function startOver(
	pi: ExtensionAPI,
	ctx: ExtensionContext,
	holder: string,
	{ sayWhy, tell, said, holdOff, starting }: Following,
): StartOver {
	const turnOwed = (over: Over): boolean => {
		sayWhy(
			over.orReload
				? `${over.says}, and a turn put off waits on it, which a start again would lose, so it reloads`
				: `${over.says}, and a turn put off waits on it, which a start again would lose, so it starts that turn first`,
			over.data,
		);
		return over.orReload;
	};

	const restart = (over: Over, reason: string, going?: () => void): boolean => {
		let ask: RestartAsk;
		try {
			const sessionFile = ctx.sessionManager.getSessionFile();
			if (sessionFile === undefined) {
				if (over.orReload) {
					sayWhy(
						`${over.says}, and it has no log to start on, so it reloads`,
						over.data,
					);
					return false;
				}
				const why = `${over.unnamed ?? over.says}, and it has no log to start on`;
				holdOff(why);
				sayWhy(why, over.data, "cannot");
				return true;
			}
			ask = { session: ctx.sessionManager.getSessionId(), sessionFile };
		} catch {
			// A stale context belongs to a runtime that has gone.
			sayWhy("its context has gone", {}, null);
			return true;
		}
		going?.();
		pi.events.emit(RESTART_ASK, ask);
		if (ask.restarting === true) {
			starting();
			// The process ends and another starts: the turn outlives it.
			passTurnOn(holder);
			try {
				pi.appendEntry(RESTARTING_ENTRY, {
					...over.data,
					reason,
					at: new Date().toISOString(),
				});
			} catch {
				// A stale runtime has no log to write to; the restart goes on.
			}
			return true;
		}
		const refused = ask.why ?? "nothing here starts it again";
		if (over.orReload) {
			sayWhy(
				over.refused?.(refused) ??
					`${over.says}, and it can't start again, so it reloads: ${refused}`,
				over.data,
			);
			return false;
		}
		const why = `${over.says}, and it can't start again: ${refused}`;
		holdOff(why);
		// Said again once it holds again, though the log has it already.
		tell("cannot", why);
		if (said(why)) return true;
		sayWhy(why, over.data, "cannot");
		try {
			ctx.ui.notify(
				`${why.charAt(0).toUpperCase()}${why.slice(1)}. It keeps the code it runs; /${COMMAND} ${RESTART_ARG} starts it again to load them afresh.`,
				"warning",
			);
		} catch {
			// A context with no screen; the entry still says it.
		}
		return true;
	};

	return { turnOwed, restart };
}
