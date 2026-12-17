/**
 * What the journal says of a window's attach that waits: when it has
 * waited past a bound and on what, each step after that holds it past
 * the bound again, and how it ended, answered or refused. An attach
 * answered at once says nothing. Before any of those waits, an attach
 * to a conversation with no screen of pi's is refused, since no window
 * of pi's can show it and a wake for one would start it for nothing.
 */
import type { RosterEntry } from "../../lib/core/session/roster.ts";
import {
	asksNoScreen,
	NO_SCREEN,
	SCREEN_VARIABLE,
} from "../../lib/internal/session/screen-variable.ts";
import { sessionAddress } from "../../lib/mesh/address.ts";
import { hostRefusal } from "./dispatch.ts";

/** The code a window's attach is refused with for a conversation with no screen of pi's. */
export const NO_SCREEN_CODE = "no-screen";

/**
 * The conversation `sessionId`, for a window's attach to show: refused
 * where the roster's `entries` hold it as launched with no screen of
 * pi's (screen-variable.ts), parked or running, with words its
 * requester reads. One the roster doesn't hold yet is answered as
 * before, by what its start comes to.
 */
export function shownByPi(
	entries: readonly RosterEntry[],
	sessionId: string,
): string {
	const held = entries.find((entry) => entry.sessionId === sessionId);
	if (!asksNoScreen(held?.launch ?? {})) return sessionId;
	throw hostRefusal(
		NO_SCREEN_CODE,
		`${sessionAddress(sessionId)} (${sessionId}) has no screen of pi's to attach to: it was started with ${SCREEN_VARIABLE}=${NO_SCREEN}, so the window that reads its machine's node shows it and answers what it asks. It runs on as it was. Its person's steer through that node moving it to plain pi ({"act":"move","to":"pi"}) gives it pi's screen in its hold.`,
	);
}

/**
 * How long a window's attach may wait for its answer, or go undrawn
 * after it, before the journal says so. Six windows attached during a
 * host's start on 18 November sat blank for 2 h 20 min, and nothing
 * kept could say which wait never settled.
 */
export const ATTACH_SLOW_MS = 5_000;

const MS_PER_SECOND = 1_000;

/** Seconds since `began`, to a tenth, as the journal says a wait. */
export function secondsSince(began: number): string {
	return ((Date.now() - began) / MS_PER_SECOND).toFixed(1);
}

/** The steps of one attach as they begin, and its end. */
export interface AttachWaits {
	/** Begins the step named `waiting`, ending the one before. */
	next(waiting: string): void;
	/** Ends the attach answered, saying so if it was slow. */
	answered(): void;
	/** Ends the attach refused for `refusal`, saying so if it was slow. */
	refused(refusal: unknown): void;
}

/**
 * The waits of `who`'s attach, journaled through `say`. The whole attach
 * passing `slowMs` says the step it is on, however many quicker steps
 * came before; after that, each step that itself passes `slowMs` says so
 * again, and one that gives way at once says nothing.
 */
export function attachWaits(
	who: string,
	say: ((line: string) => void) | undefined,
	slowMs: number = ATTACH_SLOW_MS,
): AttachWaits {
	const began = Date.now();
	let slow = false;
	let waitingOn = "";
	let timer: NodeJS.Timeout | undefined;
	const arm = () => {
		clearTimeout(timer);
		timer = setTimeout(() => {
			slow = true;
			say?.(
				`${who}: a window's attach has waited ${secondsSince(began)} s, now on ${waitingOn}`,
			);
		}, slowMs);
		// A host stopping never waits on a window's journal line.
		timer.unref();
	};
	// Ends the attach, saying how it ended if it was slow.
	const end = (how: string, why = "") => {
		clearTimeout(timer);
		if (slow)
			say?.(
				`${who}: a window's attach was ${how} after ${secondsSince(began)} s${why}`,
			);
	};
	return {
		next(waiting) {
			waitingOn = waiting;
			if (timer === undefined || slow) arm();
		},
		answered() {
			end("answered");
		},
		refused(refusal) {
			end("refused", `: ${reasonOf(refusal)}`);
		},
	};
}

/** The first character past C0's controls, which move or colour a terminal. */
const FIRST_PRINTABLE = 0x20;
/** DEL and C1's controls, which a terminal may act on too. */
const DEL = 0x7f;
const LAST_C1 = 0x9f;

/** The marks that reorder how the text around them reads, as bidi runs. */
const BIDI = [
	[0x200e, 0x200f],
	[0x202a, 0x202e],
	[0x2066, 0x2069],
] as const;

// Whether `character` would show as itself rather than act on a terminal
// or reorder the line it sits in.
function printable(character: string): boolean {
	const code = character.codePointAt(0) ?? 0;
	if (code < FIRST_PRINTABLE || (code >= DEL && code <= LAST_C1)) return false;
	return !BIDI.some(([first, last]) => code >= first && code <= last);
}

// A refusal as text, or none when it has none or can't say one: the
// journal never replaces the refusal a window gets with its own error.
function textOf(refusal: unknown): string {
	try {
		if (refusal instanceof Error) return String(refusal.message);
		return refusal === undefined || refusal === null ? "" : String(refusal);
	} catch {
		// A refusal whose text throws is said as one with no reason.
		return "";
	}
}

// A refusal's reason on one plain line, as the journal keeps one line a
// wait: its whitespace one space, its control characters dropped.
function reasonOf(refusal: unknown): string {
	const plain = [...textOf(refusal).replace(/\s+/g, " ")]
		.filter(printable)
		.join("")
		.trim();
	return plain === "" ? "no reason given" : plain;
}
