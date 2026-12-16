/**
 * The away tool's `withdraw` takes back an act held for the person's
 * word, by the name its refusal quoted.
 *
 * On 16 December six sessions held rows asking the person a yes for
 * acts they no longer wanted, and no call of theirs lowered one. A
 * call held while the person is away already had a door, `withdraw`
 * with its number, and a refusal already sent sessions to it. A
 * council of four read which tool should carry the door for a held
 * act: this one, by a name in place of a number, since a call of its
 * own can't do the act, where a flag on the refused call does the
 * act whenever the flag is lost. A name is never read as anything
 * else: it starts no absence, and a build from before refuses one as
 * no number.
 */

import { rmSync } from "node:fs";
import {
	createEventBus,
	type ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import { beforeEach, describe, expect, it } from "vitest";
import {
	takeBackAsked,
	takeBackSubject,
} from "../../../extensions/away-workflow/take-back.ts";
import { AWAY_TOOL } from "../../../extensions/away-workflow/tool-words.ts";
import { keptRowsDir, readKeptRows } from "../../../lib/guardian/kept-rows.ts";
import {
	forgetWanted,
	leftOnItsRow,
	noteWanted,
	tellHeldThrough,
	yesTo,
} from "../../../lib/guardian/wanted.ts";
import {
	hold,
	isAway,
	resetAway,
	snapshot,
} from "../../../lib/internal/away/state.ts";
import {
	createWants,
	onWants,
	type WantEvent,
	wantId,
} from "../../../lib/internal/session/wants.ts";

const NOON = 1_800_000_000_000;
const MERGE = "merge:https://example.test/a/pull/1";
const CLOSE = "seal:conclude:H1";

const SESSION = {
	ui: { notify: () => {} },
	sessionManager: { getSessionId: () => "s-1" },
} as unknown as ExtensionContext;

/** What the session was told of a pick. */
const heardOfPick: string[] = [];

/** The rows the session raises: the one that stands, and a pick of `label` on it. */
function rows() {
	const bus = createEventBus();
	const heard: WantEvent[] = [];
	onWants(bus, (want) => heard.push(want));
	const wants = createWants(NOON);
	wants.bind(bus);
	const standing = () => {
		const last = heard.at(-1);
		return last?.kind === "approval" && last.said !== null ? last : undefined;
	};
	const pick = (label: string) => {
		const row = standing();
		const choice = row?.ask?.choices.find((one) => one.label === label);
		if (row === undefined || choice === undefined) return false;
		return wants.answer?.(wantId("approval", row.since), {
			value: choice.value,
		});
	};
	return { wants, standing, pick };
}

/** Hold the merge of a#1 for the person's word, on a row of `wants`. */
const holdsMerge = (wants: ReturnType<typeof createWants>) =>
	noteWanted(SESSION, MERGE, "merging a#1", NOON, {
		yes: "Merge a#1",
		typed: false,
		wants,
	});

/** Hold the close of a hypha for the person's word, on a row of `wants`. */
const holdsClose = (wants: ReturnType<typeof createWants>) =>
	noteWanted(SESSION, CLOSE, "concluding the hypha Calm Water", NOON, {
		yes: "Conclude It",
		leave: "Keep It Open",
		typed: false,
		wants,
	});

/** The model calling the away tool with `params`, and what it is told. */
const calls = (params: Record<string, unknown>) =>
	takeBackAsked(params, SESSION);

beforeEach(() => {
	forgetWanted(SESSION);
	rmSync(keptRowsDir(), { recursive: true, force: true });
	resetAway();
	heardOfPick.length = 0;
	tellHeldThrough(SESSION, (text) => heardOfPick.push(text));
});

describe("the away tool's withdraw, given the name of an act held for the person's word", () => {
	it("takes the act back, and says its row is gone and the act undone and unasked", () => {
		const { wants, standing } = rows();
		holdsMerge(wants);

		const said = calls({ withdraw: MERGE });

		expect(said).toBe(
			`Took back "${MERGE}" (merging a#1): its row is gone, so nothing asks the user for it, and no start of this session raises it again. It was not done and nothing was closed: it stays undone and unasked. If it is wanted again, make the call again and they are asked anew.`,
		);
		expect(standing(), "the row still stood").toBeUndefined();
		expect(readKeptRows("s-1"), "the file kept it").toEqual([]);
	});

	it("does nothing else: no absence starts, no yes stands and the session is told of no pick", () => {
		holdsMerge(rows().wants);

		calls({ withdraw: MERGE });

		expect(isAway(), "a name was read as leaving").toBe(false);
		expect(yesTo(SESSION, MERGE, NOON)).toBeUndefined();
		expect(heardOfPick).toEqual([]);
	});

	it("takes nothing back for a name no act is held under, and says what is held", () => {
		const { wants, standing } = rows();
		holdsMerge(wants);
		holdsClose(wants);

		const said = calls({ withdraw: "merge:https://example.test/a/pull/12" });

		expect(said).toBe(
			`⊘ Nothing this session holds for the user's word goes by "merge:https://example.test/a/pull/12", and nothing was changed. Held for their word: "${MERGE}" (merging a#1), "${CLOSE}" (concluding the hypha Calm Water).`,
		);
		expect(standing(), "a row was lowered").toBeDefined();
		expect(readKeptRows("s-1")).toHaveLength(2);
		expect(isAway(), "a name that matched nothing was read as leaving").toBe(
			false,
		);
	});

	it("says nothing is held where nothing is, and names the calls an absence holds by their numbers", () => {
		expect(calls({ withdraw: MERGE })).toBe(
			`⊘ Nothing this session holds for the user's word goes by "${MERGE}", and nothing was changed. Nothing is held for their word.`,
		);

		hold({ guard: "pr", title: "Open PR #2" });

		expect(calls({ withdraw: MERGE })).toBe(
			`⊘ Nothing this session holds for the user's word goes by "${MERGE}", and nothing was changed. Nothing is held for their word. Calls held while they are away go by number: #1 (Open PR #2).`,
		);
		expect(snapshot().held, "a held call was taken back").toHaveLength(1);
	});

	it("leaves an act they left on its row as left, and says so", () => {
		const { wants, pick } = rows();
		holdsClose(wants);
		pick("Keep It Open");

		const said = calls({ withdraw: CLOSE });

		expect(said).toBe(
			"⊘ The user left concluding the hypha Calm Water undone on its row: no row stands, nothing asks them and nothing was changed. Don't try it again or ask them another way.",
		);
		expect(leftOnItsRow(SESSION, CLOSE), "their answer was forgotten").toBe(
			true,
		);
	});

	it("refuses one beside a goal or a return, and takes nothing back", () => {
		const { wants, standing } = rows();
		holdsMerge(wants);

		const beside = calls({ goal: "finish the plan", withdraw: MERGE });
		const back = calls({ back: true, withdraw: MERGE });

		expect(beside).toMatch(
			/^⊘ withdraw takes back one thing held and does nothing else/,
		);
		expect(back).toBe(beside);
		expect(standing(), "the row was lowered").toBeDefined();
	});

	// A model that fills every field sends an empty string beside its
	// goal, as it sends a 0 or a null, and means the goal.
	it("reads an empty name as no take-back, and digits as a held call's number", () => {
		hold({ guard: "pr", title: "Open PR #1" });

		expect(calls({ goal: "finish the plan", withdraw: "" })).toBeUndefined();
		expect(calls({ goal: "finish the plan", withdraw: "  " })).toBeUndefined();
		expect(calls({ withdraw: "0" })).toBeUndefined();
		expect(calls({ withdraw: " #1 " })).toMatch(/^Took back #1 \(Open PR #1\)/);
		expect(snapshot().held).toEqual([]);
	});

	it("shows what it takes back on the call's row", () => {
		expect(takeBackSubject(MERGE)).toBe(`take back ${MERGE}`);
		expect(takeBackSubject(2)).toBe("take back #2");
		expect(takeBackSubject("2")).toBe("take back #2");
		expect(takeBackSubject("")).toBeUndefined();
	});
});

describe("what the away tool says of withdraw", () => {
	// The schema as a provider is sent it: what a model reads of the field.
	const withdraw: { anyOf: { type: string }[]; description: string } =
		JSON.parse(JSON.stringify(AWAY_TOOL.parameters.properties.withdraw));

	it("takes a number or a name, so a build from before refuses a name as no number", () => {
		expect(withdraw.anyOf.map((one) => one.type)).toEqual(["number", "string"]);
	});

	it("says both things it takes back, and that it does nothing else", () => {
		expect(withdraw.description).toBe(
			"What is held for the user and no longer wanted, sent alone: the number of a held call (the 2 of 'Held as #2'), or the name of an act held for their word, whole, as its refusal quoted it. It stops waiting on them. Nothing else changes: the call or the act is not made, nothing is closed and away mode is not switched on.",
		);
	});
});
