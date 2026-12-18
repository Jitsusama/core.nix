/**
 * A reload says first that it goes and how the session comes back,
 * then each step as it takes it, and the next start that finds a
 * reload that never landed says so once.
 *
 * A reload ends the runtime that asked for it before the next is
 * loaded. pi draws a load that failed in the window alone, and the
 * runtime that asked is stale by then: it has no log to write to and
 * no screen to say it on. So everything said here is said before pi's
 * reload is called, in the session's log and in a record of its own
 * (lib/internal/reload/way-back.ts), and what follows goes to that
 * record by the file system alone. The window is shown a line only
 * for a reload somebody asked for: one the session began itself drew
 * a notice an install, which filled idle windows, and its log and
 * record hold it.
 *
 * The runtime's voice, its log and what its install has now, is kept
 * in the session's slot as each runtime starts, so a reload in a pi
 * of its own and one through a host say it the same way, and neither
 * hands the other its `pi`.
 */

import { fileURLToPath } from "node:url";
import type {
	ExtensionAPI,
	ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import {
	hosted,
	type SessionContext,
	sessionSlot,
} from "../../lib/core/session/index.ts";
import {
	cameBack,
	didNotComeBack,
	goFirst,
	wentNowhere,
} from "../../lib/internal/reload/first-back.ts";
import { homely } from "../../lib/internal/reload/loaded.ts";
import {
	type ReloadRequest,
	reloadSlot,
} from "../../lib/internal/reload/slot.ts";
import {
	GOING_ENTRY,
	type Going,
	LANDED,
	LEFT,
	NOT_LANDED,
	notLandedText,
	SAID,
	sayGoing,
	stepTaken,
	unfinished,
	wayBack,
	wentOf,
} from "../../lib/internal/reload/way-back.ts";

/** What a runtime leaves for a reload of its session to say with. */
interface Voice {
	/** Write an entry in the session's log. */
	entry?: (data: Record<string, unknown>) => void;
	/** What the session's install has now, as one word a version. */
	version?: () => string;
	/** Whether a reload through its host has yet to land. */
	going?: boolean;
}

const SLOT = "agentic-harness.reload.says-first.v1";

/** The folder this code was loaded from. */
const LOADED_FROM = fileURLToPath(new URL("../..", import.meta.url));

/** The step a reload ends on where the code it went for never started. */
export const NOTHING_STARTED = "no runtime of this harness started";

/** What the window is told of a reload that does not land. */
const SAYS_AT_NEXT_START =
	"Where it does not land, the session's next start says what was tried.";

/** Why the follower's own reload is taken back behind another session's. */
export const BEHIND_THE_FIRST =
	"another session on this machine went first onto what its install has now, and has not come back";

/** The voice left for `ctx`'s session; an empty one where none can be found. */
function voice(ctx: SessionContext): Voice {
	try {
		return sessionSlot<Voice>(SLOT, ctx, () => ({}));
	} catch {
		// Outside any conversation of a host there is no slot to read.
		return {};
	}
}

/** The session's id, or nothing from a context gone stale, which throws. */
function sessionOf(ctx: SessionContext): string | undefined {
	try {
		return ctx.sessionManager?.getSessionId?.();
	} catch {
		// Stale, it names no session to keep a record for.
		return undefined;
	}
}

/**
 * Leave this runtime's voice for a reload of its session: its log,
 * and what its install has now. Called as each runtime starts, since
 * a reload makes the one before it stale.
 */
export function speaksThrough(
	pi: Pick<ExtensionAPI, "appendEntry">,
	ctx: SessionContext,
	version: () => string,
): void {
	const kept = voice(ctx);
	kept.entry = (data) => pi.appendEntry(GOING_ENTRY, data);
	kept.version = version;
}

/** A reload's record as it is taken, from saying it goes to how it ended. */
export interface Trail {
	/** Keep a step as it is taken. */
	step(step: string, why?: string): void;
	/** The new runtime started: the reload landed. */
	landed(): void;
	/** The reload ended with no new runtime, and why. */
	failed(step: string, why: string): void;
	/**
	 * The runtime that asked said the failure itself, to whoever
	 * asked, so no later start says it again.
	 */
	said(): void;
	/**
	 * The reload was left before it was tried, and why, which says
	 * nothing of whether what it went for loads: its record ends
	 * there, and where it went first its go is taken back.
	 */
	left(why: string): void;
}

/** What a reload that keeps no record is given: nothing is written. */
const UNKEPT: Trail = {
	step() {},
	landed() {},
	failed() {},
	said() {},
	left() {},
};

/**
 * What `ctx`'s session's install has now, as one word a version, as
 * its live runtime reads it; no word where nothing can be read, which
 * no session waits on.
 */
export function versionOf(ctx: SessionContext): string {
	try {
		return voice(ctx).version?.() ?? "";
	} catch {
		// Settings nobody can read just now name no version to wait on.
		return "";
	}
}

/**
 * Whether the follower's own reload of `ctx`'s session waits behind
 * another session's: it says that it goes first onto what its install
 * has now where nobody has, and otherwise where it stands to the one
 * that did (lib/internal/reload/first-back.ts). Asked as pi's reload
 * is about to be called, since that is when the first goes.
 */
export function behindTheFirst(ctx: SessionContext): boolean {
	const session = sessionOf(ctx);
	if (session === undefined) return false;
	const standing = goFirst(versionOf(ctx), session);
	return standing.is === "wait" || standing.is === "stay";
}

/**
 * Say that `ctx`'s session reloads, before pi's reload is called: in
 * its log, in its record, and in its window where somebody asked.
 * `from` is the folder the code it runs was loaded from, and `tree`
 * what it loads in place of its install. Answers the trail its steps
 * are then kept on; nothing here throws, and a session it can't name
 * keeps none.
 */
export function saysItGoes(
	ctx: ExtensionContext,
	request: ReloadRequest,
	from: string = LOADED_FROM,
): Trail {
	const session = sessionOf(ctx);
	if (session === undefined) return UNKEPT;
	const kept = voice(ctx);
	const inHost = hosted() !== undefined;
	// Unread, the install is named without its version.
	const version = versionOf(ctx);
	const going: Going = {
		session,
		at: new Date().toISOString(),
		by: request.by,
		reason: request.reason,
		from,
		onto:
			request.tree ??
			(version === ""
				? "what its install has now"
				: `what its install has now (${version})`),
		...wayBack(session, ctx.cwd, inHost),
	};
	const record = sayGoing(going);
	try {
		kept.entry?.({ ...going, ...(record ? { record } : {}) });
	} catch {
		// A log that takes no entry stops no reload; the record stands.
	}
	if (request.by !== "self") {
		// The window is the person's, who is handed no command to type:
		// the way by hand is the session's, in its log and its record.
		try {
			ctx.ui.notify(
				`Reloading onto ${request.tree ? homely(request.tree) : "the install"}. ${going.comesBack} ${SAYS_AT_NEXT_START}`,
				"info",
			);
		} catch {
			// A context with no screen to say it on.
		}
	}
	if (inHost) kept.going = true;
	return {
		step: (step, why) => stepTaken(session, step, why),
		landed() {
			kept.going = false;
			stepTaken(session, LANDED);
			cameBack(session);
		},
		failed(step, why) {
			kept.going = false;
			stepTaken(session, step, why);
			didNotComeBack(session, `${step}: ${why}`);
		},
		said: () => stepTaken(session, SAID),
		left(why) {
			kept.going = false;
			stepTaken(session, LEFT, why);
			wentNowhere(session);
		},
	};
}

/**
 * Say, once, that a reload this session began never landed, where
 * its record says so: to the session, shown, in a message that starts
 * no turn. `runs` says what this pi runs. Whether it was said. A
 * runtime that the reload itself is starting says nothing: the
 * runtime that asked ends the record once pi's reload returns.
 */
export function sayNotLanded(
	pi: Pick<ExtensionAPI, "sendMessage">,
	ctx: ExtensionContext,
	runs: () => string,
): boolean {
	const session = sessionOf(ctx);
	if (session === undefined) return false;
	const underWay = hosted()
		? voice(ctx).going === true
		: reloadSlot().reloading === true;
	if (underWay) return false;
	const went = wentOf(session);
	if (went === undefined || !unfinished(went)) return false;
	try {
		pi.sendMessage(
			{
				customType: NOT_LANDED,
				content: notLandedText(went, runs()),
				display: true,
			},
			{ triggerTurn: false },
		);
	} catch {
		// A runtime replaced already: the next one to start says it.
		return false;
	}
	stepTaken(session, SAID);
	return true;
}
