/**
 * A close the person left by Keep It Open on its row comes back for
 * their press, where its session calls it inside a run a line of
 * theirs began.
 *
 * A line they typed that was no yes put the row back as it was, and
 * a press of Keep It Open did not: under the count it had, their
 * daemon holds the press they gave as its answer and shows the row
 * no more, and under the next count their shell rings. So only a
 * plain yes as their very next line closed what they had pressed to
 * keep open. The row is said again under its want's first start and
 * its words, a start's count past the one they answered: the press
 * they gave is no answer to it, and the bell reads it as the ask
 * said again and rings for nothing.
 *
 * Their Keep It Open is not taken away by it. It holds the hypha
 * open against a delivery's close until they answer the row that
 * came back; a call in a run no line of theirs began raises
 * nothing; and a session that takes the row back leaves it as they
 * answered it.
 */

import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { handle } from "../../../../extensions/quest-workflow/transitions.ts";
import { keptRowOf } from "../../../../lib/guardian/kept-rows.ts";
import {
	answerWanted,
	leftOnItsRow,
	takeBackWanted,
	theirRunEnded,
} from "../../../../lib/guardian/wanted.ts";
import { stateDir } from "../../../../lib/internal/paths.ts";
import { forgetNoPerson } from "../../../../lib/internal/session/no-person.ts";
import {
	answerWant,
	sessionWants,
	type WantEvent,
	wantId,
} from "../../../../lib/internal/session/wants.ts";
import { sealActKey } from "../../../../lib/mesh/looks/awaited.ts";
import { leftOpen } from "../../../../lib/mesh/looks/delivered.ts";
import { ownChangesBeside } from "../../../../lib/mesh/looks/own-changes.ts";
import { aHomeEachCase } from "../../support/held-rows.ts";
import { journeyOf, succeeded } from "../_helpers.ts";
import { theirSession } from "../support/their-session.ts";

/** What a verb answered, as a refusal says it: nothing where it went. */
const refusal = (result: Awaited<ReturnType<typeof handle>>) =>
	result.ok ? "" : result.guidance;

/** How far apart two starts of a session count, at the least. */
const A_START = 1000;

/** What a close is told where they answered Keep It Open and no row rises. */
const KEPT_OPEN = 'The person answered "Keep It Open" on the row';

/** What a close is told once its row is back for their press. */
const BACK =
	"so the row that held this is back in their launcher as it was, with no bell, for their press.";

/** The count `row` is said under. */
const countOf = (row: WantEvent | undefined) =>
	(row?.said === null ? undefined : row?.ask?.raised) ?? 0;

/** All `row` says but the count it is said under. */
const saidBy = (row: WantEvent | undefined) =>
	row === undefined || row.said === null
		? undefined
		: { ...row, ask: { ...row.ask, raised: 0 } };

aHomeEachCase("quest-pressed-back-");
afterEach(() => {
	forgetNoPerson();
	vi.restoreAllMocks();
	vi.useRealTimers();
});

let root: string;

beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "quest-pressed-back-quests-"));
	vi.stubEnv("XDG_CACHE_HOME", join(root, "cache"));
});

afterEach(() => {
	rmSync(root, { recursive: true, force: true });
});

/**
 * A hypha of the person's with an item open, made and loaded in a
 * session with a window of theirs: its closes, the line they type
 * there that is no yes, into a run that goes on unless it `ends`,
 * and the rows and picks of the process that follows a start.
 */
const hypha = async () => {
	const { state, ctx, act, row, picks, startsAgain } = theirSession(
		root,
		["make it so"],
		true,
	);
	(ctx as { hasUI: boolean }).hasUI = true;
	succeeded(await act({ action: "create", title: "Calm Water" }));
	const id = state.questId ?? "";
	await act({ action: "think", kind: "plan", note: "scope" });
	await act({ action: "draft", title: "The plan" });
	writeFileSync(
		state.documentPath ?? "",
		"# The plan\n\n## Work\n- [ ] open item\n",
	);
	const why = "its work moved to another hypha";
	const retires = (reason = why) => act({ action: "retire", id, reason });
	const concludes = (reason = why) => act({ action: "conclude", id, reason });
	const types = (text: string, ends = false) => {
		answerWanted(ctx, false, { text, at: Date.now() }, true);
		if (ends) theirRunEnded(ctx, true);
	};
	const journey = () => journeyOf(state.questDir ?? "");
	return {
		state,
		ctx,
		id,
		retires,
		concludes,
		types,
		row,
		picks,
		startsAgain,
		journey,
	};
};

describe("a close they left by Keep It Open on its row, called again inside a run a line of theirs began", () => {
	it("is back on its row under its first start and its words, a start's count past the one they answered", async () => {
		const { state, retires, types, row, picks, journey } = await hypha();
		await retires();
		const was = row();
		expect(picks("Keep It Open"), "the pick was taken").toBe(true);

		types("carry on with the rest");
		const held = refusal(await retires("nobody wants it now"));

		const back = row();
		expect(saidBy(back), "its start or its words moved").toEqual(saidBy(was));
		expect(
			countOf(back) - countOf(was),
			"how far past the count they answered it is said",
		).toBeGreaterThanOrEqual(A_START);
		expect(held).toContain(BACK);
		expect(journey()).toContain(
			"Back for his press after his line: carry on with the rest",
		);
		expect(state.questStatus).toBe("active");
	});

	it("takes no answer that names the count they answered, and is theirs by a press of the row that came back", async () => {
		const { state, retires, types, row, picks } = await hypha();
		await retires();
		const was = row();
		const keep = (was?.said === null ? undefined : was?.ask)?.choices.find(
			(one) => one.label === "Keep It Open",
		);
		picks("Keep It Open");
		types("carry on with the rest");
		await retires();

		expect(
			answerWant(
				wantId("approval", was?.said === null ? "" : (was?.since ?? "")),
				{ value: keep?.value ?? "" },
				sessionWants(),
				countOf(was),
			),
			"the press they gave before answered it",
		).toBe(false);
		expect(row(), "the row that came back was lowered").toBeDefined();

		expect(picks("Regress It"), "the pick was taken").toBe(true);
		expect(await retires()).toMatchObject({ ok: true });
		expect(state.questStatus).toBe("retired");
	});

	it("stays in place, as it came back, through a call after", async () => {
		const { retires, types, row, picks } = await hypha();
		await retires();
		picks("Keep It Open");
		types("carry on with the rest");
		await retires();
		const back = row();

		const held = refusal(await retires("it is still unwanted"));

		expect(row(), "its start, its words or its count moved").toEqual(back);
		expect(held).toContain("The retire is held on a row in their launcher");
	});

	it("is left again by a second Keep It Open, and comes back a start past that for a line after", async () => {
		const { retires, types, row, picks } = await hypha();
		await retires();
		const was = row();
		picks("Keep It Open");
		types("carry on with the rest");
		await retires();
		const back = row();

		expect(picks("Keep It Open"), "the second pick was taken").toBe(true);
		expect(row(), "a row stood after their answer").toBeUndefined();
		types("and what of the tree?");
		await retires();

		expect(saidBy(row()), "its start or its words moved").toEqual(saidBy(was));
		expect(countOf(row()) - countOf(back)).toBeGreaterThanOrEqual(A_START);
	});

	it("stays answered where the call comes in a run no line of theirs began", async () => {
		const { retires, types, row, picks } = await hypha();
		await retires();
		picks("Keep It Open");

		types("carry on with the rest", true);
		const held = refusal(await retires("nobody wants it now"));

		expect(row(), "a row rose in a run not theirs").toBeUndefined();
		expect(held).toContain(KEPT_OPEN);
	});
});

describe("a close they left by Keep It Open, once its row is back", () => {
	it("still holds the hypha open against a delivery's close, until their yes on the row closes it", async () => {
		const { state, id, concludes, types, row, picks } = await hypha();
		const looks = () => ownChangesBeside(stateDir("looks"));
		await concludes();
		picks("Keep It Open");
		types("carry on with the rest");
		await concludes();

		expect(row(), "no row came back").toBeDefined();
		expect(keptRowOf(sealActKey("conclude", id))).toBe("stands");
		expect(leftOpen(looks(), id), "their Keep It Open holds it").toBe(true);

		expect(picks("Autolyse It"), "the pick was taken").toBe(true);
		expect(await concludes()).toMatchObject({ ok: true });
		expect(state.questStatus).toBe("concluded");
		expect(leftOpen(looks(), id), "held open past their yes").toBe(false);
	});

	it("is as they left it once its session takes the row back: no row, and none anew for a call after", async () => {
		const { ctx, id, retires, types, row, picks } = await hypha();
		const key = sealActKey("retire", id);
		await retires();
		picks("Keep It Open");
		types("carry on with the rest");
		await retires();

		takeBackWanted(ctx, key);

		expect(row(), "a row stood once taken back").toBeUndefined();
		expect(leftOnItsRow(ctx, key), "their answer was forgotten").toBe(true);
		expect(keptRowOf(key)).toBe("left");
		types("thanks", true);
		expect(refusal(await retires())).toContain(KEPT_OPEN);
		expect(row(), "they were asked anew").toBeUndefined();
	});

	it("stands through a start of its session under the count it came back with, and is still theirs to leave", async () => {
		const { ctx, id, retires, types, row, picks, startsAgain } = await hypha();
		const key = sealActKey("retire", id);
		await retires();
		picks("Keep It Open");
		types("carry on with the rest");
		await retires();
		const back = row();

		// A start is seconds after the press and the line that brought the
		// row back, so its clock is past the count the row came back with.
		vi.useFakeTimers({ toFake: ["Date"] });
		vi.setSystemTime(Date.now() + 2 * A_START);
		const next = startsAgain();

		expect(next.row(), "its start, its words or its count moved").toEqual(back);
		takeBackWanted(ctx, key);
		expect(next.row(), "a row stood once taken back").toBeUndefined();
		expect(leftOnItsRow(ctx, key), "their answer was forgotten").toBe(true);
	});
});
