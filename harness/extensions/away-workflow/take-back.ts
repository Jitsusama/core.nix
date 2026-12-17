/**
 * Taking back what is held for the person: a session that no longer
 * wants a call a gate held for their return says so by its number,
 * and one that no longer wants an act held for their word says so by
 * the name its refusal quoted (lib/guardian/wanted.ts). Either stops
 * waiting on them and does nothing else. A hold otherwise stands until
 * they are back, which on a cloud room nobody is, and a held act until
 * they answer its row: on 16 December six sessions left rows asking
 * for a yes to acts they no longer wanted.
 *
 * One door takes both, since a refusal already sent sessions here for
 * a held call, and a call of its own can't do the act, where a flag on
 * the refused call would do it whenever the flag was lost. A name is
 * never read as a goal, so it starts no absence.
 *
 * The same door takes back a landing the session said, by
 * {@link LANDING_NAME} and its ref: until 17 December 2026 a landing
 * left the person's list only by the "read" their launcher sends,
 * which a shell had sent for three they never opened. The session's
 * peer keeps its landings, in another extension, so it is asked on
 * pi's bus (lib/internal/session/landing-withdrawn.ts): the landing is
 * said withdrawn, nothing is marked read and nothing else is done.
 *
 * It takes back an approval panel standing in the session too, by its
 * title or by its place among those standing where no held call goes
 * by that number (lib/guardian/unanswered.ts): a panel a script in
 * the background asked is neither a held call nor a held act, and on
 * 17 December a session that asked for one back by both was told
 * nothing was held while its row stood on the person's list. A miss
 * names each panel standing.
 */

import type {
	EventBus,
	ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import { sessionKeyOf } from "../../lib/core/session/index.ts";
import {
	standingAsks,
	takeBackStanding,
} from "../../lib/guardian/unanswered.ts";
import { heldActs, takeBackWanted } from "../../lib/guardian/wanted.ts";
import { heldCalls, takeBackHeld } from "../../lib/internal/away/state.ts";
import { askLandingWithdrawn } from "../../lib/internal/session/landing-withdrawn.ts";
import {
	actTakenBackSaid,
	LANDING_NAME,
	landingTakenBackSaid,
	panelTakenBackSaid,
	TAKE_BACK_ALONE,
	takenBackSaid,
} from "./messages.ts";

/** A held call's number said in text: digits, with or without its mark. */
const NUMBER_SAID = /^#?(\d+)$/u;

/**
 * What a `withdraw` names, or nothing: a held call by a whole number
 * from 1, said as a number or in digits, or a held act by any other
 * text. A model that fills every field sends 0, null or an empty
 * string beside a goal, and means the goal.
 */
function named(withdraw: unknown): number | string | undefined {
	if (typeof withdraw === "number") {
		return Number.isInteger(withdraw) && withdraw >= 1 ? withdraw : undefined;
	}
	if (typeof withdraw !== "string") return undefined;
	const said = withdraw.trim();
	const digits = NUMBER_SAID.exec(said)?.[1];
	if (digits === undefined) return said === "" ? undefined : said;
	return named(Number(digits));
}

/**
 * What the model is told when its call takes back something held, in
 * `session`, or nothing when it asks no take-back. One asked beside a
 * goal or a return does neither and says so, since which was meant
 * can't be told. A landing is asked back of the session's own peer
 * over `bus`, and only that session's are in its reach.
 */
export function takeBackAsked(
	params: {
		readonly withdraw?: unknown;
		readonly goal?: unknown;
		readonly back?: unknown;
	},
	session: ExtensionContext,
	bus?: Pick<EventBus, "emit">,
): string | undefined {
	const what = named(params.withdraw);
	if (what === undefined) return undefined;
	if (params.goal !== undefined || params.back === true) return TAKE_BACK_ALONE;
	if (typeof what === "number") {
		const held = takeBackHeld(what);
		const panel = held ? undefined : takeBackStanding(what);
		if (panel) return panelTakenBackSaid(panel);
		return takenBackSaid(what, held, heldCalls(), standingAsks());
	}
	if (what.toLowerCase().startsWith(LANDING_NAME)) {
		const ref = what.slice(LANDING_NAME.length).trim();
		return landingTakenBackSaid(
			ref,
			askLandingWithdrawn(bus, sessionKeyOf(session), ref),
		);
	}
	const taken = takeBackWanted(session, what);
	const panel = taken ? undefined : takeBackStanding(what);
	if (panel) return panelTakenBackSaid(panel);
	return actTakenBackSaid(
		what,
		taken,
		heldActs(session),
		heldCalls(),
		standingAsks(),
	);
}

/** What a take-back's call row says, or nothing for any other call. */
export function takeBackSubject(withdraw: unknown): string | undefined {
	const what = named(withdraw);
	if (what === undefined) return undefined;
	return `take back ${typeof what === "number" ? `#${what}` : what}`;
}
