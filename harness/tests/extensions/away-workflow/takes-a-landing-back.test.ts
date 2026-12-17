/**
 * The away tool's `withdraw` takes back a landing its session said,
 * by `landing:` and the landing's ref.
 *
 * On 16 December 2026 a landing left the person's list only by the
 * "read" their launcher sends, and a shell sent it: their record said
 * they read three landings they never opened. A session that said a
 * landing by mistake takes it back through the door that already
 * takes back a held call and a held act: the landing is said
 * withdrawn, nothing is marked read, nothing is done and the person
 * is asked nothing.
 */

import type { ExtensionContext } from "@earendil-works/pi-coding-agent";
import { beforeEach, describe, expect, it } from "vitest";
import {
	takeBackAsked,
	takeBackSubject,
} from "../../../extensions/away-workflow/take-back.ts";
import { forgetWanted, noteWanted } from "../../../lib/guardian/wanted.ts";
import { isAway, resetAway } from "../../../lib/internal/away/state.ts";
import {
	isLandingWithdrawAsk,
	LANDING_WITHDRAW_ASK,
	type LandingWithdrawn,
	leftToTakeBack,
	takeBackLanding,
} from "../../../lib/internal/session/landing-withdrawn.ts";
import type { Landing } from "../../../lib/internal/session/landings.ts";
import { rowsAt } from "../../support/heard-wants.ts";

const NOON = 1_800_000_000_000;
const AT_NOON = new Date(NOON).toISOString();

const SESSION = {
	ui: { notify: () => {} },
	sessionManager: { getSessionId: () => "s-1" },
} as unknown as ExtensionContext;

const WIDGETS: Landing = {
	at: "2027-01-15T07:00:00.000Z",
	ref: "widgets#12",
	what: "Count the Widgets Twice",
};
const NOTES: Landing = {
	at: "2027-01-15T06:00:00.000Z",
	ref: "notes#3",
	what: "File the Mail",
};
const APPROVED: Landing = {
	at: "2027-01-15T05:00:00.000Z",
	ref: "gadgets#88",
	what: "Approved acme/gadgets#88",
	approval: { change: "https://changes.example/acme/gadgets/88" },
};

/**
 * A bus on which the keeper of the peer of the session `of` answers,
 * holding `landings`: what it marked, and every word said on it.
 */
function meshOf(of: string, landings: readonly Landing[]) {
	const marks: LandingWithdrawn[] = [];
	const heard: string[] = [];
	return {
		marks,
		heard,
		emit(channel: string, data: unknown) {
			heard.push(channel);
			if (channel !== LANDING_WITHDRAW_ASK || !isLandingWithdrawAsk(data))
				return;
			if (data.session !== of) return;
			data.took = takeBackLanding(landings, marks, data.ref, NOON);
			if (data.took.how === "taken") marks.push(data.took.mark);
			data.holds = leftToTakeBack(landings, marks);
		},
	};
}

beforeEach(() => {
	forgetWanted(SESSION);
	resetAway();
});

describe("the away tool's withdraw, given landing: and the ref of a landing its session said", () => {
	it("takes the landing back, and says what that means: off their list, nothing read, undone or asked", () => {
		const mesh = meshOf("s-1", [WIDGETS, NOTES]);

		const said = takeBackAsked(
			{ withdraw: "landing:widgets#12" },
			SESSION,
			mesh,
		);

		expect(said).toBe(
			"Took back the landing \"widgets#12\" (Count the Widgets Twice): this session's presence says it withdrawn from now on, so it leaves the user's list of what landed wherever their machine reads that. Nothing is marked read, nothing is undone or closed and the user is asked nothing: what landed stays landed, and the landing stays in this session's record. Nothing puts it back on their list; if it lands again it is said anew.",
		);
		expect(mesh.marks).toEqual([
			{ ref: "widgets#12", at: WIDGETS.at, withdrawn: AT_NOON },
		]);
	});

	it("does nothing else: one ask on the bus, no absence, and no act held for their word is touched", () => {
		const { wants, standing } = rowsAt(NOON);
		noteWanted(SESSION, "merge:a#1", "merging a#1", NOON, {
			yes: "Merge a#1",
			typed: false,
			wants,
		});
		const mesh = meshOf("s-1", [WIDGETS]);

		takeBackAsked({ withdraw: "landing:widgets#12" }, SESSION, mesh);

		expect(mesh.heard).toEqual([LANDING_WITHDRAW_ASK]);
		expect(isAway(), "a landing's name was read as leaving").toBe(false);
		expect(standing(), "a row of theirs was lowered").toBeDefined();
	});

	it("takes nothing back for a ref the session said no landing by, and names what it can take back", () => {
		const mesh = meshOf("s-1", [WIDGETS, APPROVED, NOTES]);

		const said = takeBackAsked(
			{ withdraw: "landing:gadgets#7" },
			SESSION,
			mesh,
		);

		expect(said).toBe(
			'⊘ No landing this session said goes by "gadgets#7", and nothing was changed. Only its own landings are in reach: another session\'s is that session\'s to take back. It can take back: "landing:widgets#12" (Count the Widgets Twice), "landing:notes#3" (File the Mail).',
		);
		expect(mesh.marks).toEqual([]);
	});

	it("says so where it holds none it can take back, as with the name alone", () => {
		const mesh = meshOf("s-1", [APPROVED]);

		expect(takeBackAsked({ withdraw: "landing:" }, SESSION, mesh)).toBe(
			"⊘ No landing this session said goes by \"\", and nothing was changed. Only its own landings are in reach: another session's is that session's to take back. It holds no landing it can take back.",
		);
	});

	// The peer's keeper answers a session only for itself, so another's
	// landing is asked of nobody.
	it("reaches no other session's landings: an ask its own peer's keeper doesn't answer changes nothing", () => {
		const mesh = meshOf("s-other", [WIDGETS]);

		const said = takeBackAsked(
			{ withdraw: "landing:widgets#12" },
			SESSION,
			mesh,
		);

		expect(said).toBe(
			"⊘ No landing of this session's is in reach: nothing that keeps its presence answered, as before its peer on the mesh is made. Nothing was changed.",
		);
		expect(mesh.marks).toEqual([]);
		expect(takeBackAsked({ withdraw: "landing:widgets#12" }, SESSION)).toBe(
			said,
		);
	});

	it("leaves the person's record of an approval as it is, and says whose it is", () => {
		const mesh = meshOf("s-1", [APPROVED]);

		const said = takeBackAsked(
			{ withdraw: "landing:gadgets#88" },
			SESSION,
			mesh,
		);

		expect(said).toBe(
			'⊘ The landing "gadgets#88" (Approved acme/gadgets#88) is the user\'s record of a review this session approved in their name, which no session takes back: it stays as it is, and nothing was changed.',
		);
		expect(mesh.marks).toEqual([]);
	});

	it("says a landing taken back before was, and when, and changes nothing", () => {
		const mesh = meshOf("s-1", [WIDGETS]);
		takeBackAsked({ withdraw: "landing:widgets#12" }, SESSION, mesh);

		const again = takeBackAsked(
			{ withdraw: " Landing: Widgets#12 " },
			SESSION,
			mesh,
		);

		expect(again).toBe(
			`The landing "widgets#12" (Count the Widgets Twice) was taken back already, at ${AT_NOON}: nothing was changed.`,
		);
		expect(mesh.marks).toHaveLength(1);
	});

	it("refuses one beside a goal or a return, and asks nothing on the bus", () => {
		const mesh = meshOf("s-1", [WIDGETS]);

		const beside = takeBackAsked(
			{ goal: "finish the plan", withdraw: "landing:widgets#12" },
			SESSION,
			mesh,
		);
		const back = takeBackAsked(
			{ back: true, withdraw: "landing:widgets#12" },
			SESSION,
			mesh,
		);

		expect(beside).toMatch(
			/^⊘ withdraw takes back one thing held and does nothing else/,
		);
		expect(back).toBe(beside);
		expect(mesh.heard).toEqual([]);
	});

	it("shows what it takes back on the call's row", () => {
		expect(takeBackSubject("landing:widgets#12")).toBe(
			"take back landing:widgets#12",
		);
	});
});
