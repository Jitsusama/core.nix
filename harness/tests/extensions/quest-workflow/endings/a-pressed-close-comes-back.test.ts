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
 *
 * A row that came back says what its close asks at that moment.
 * Where that changed since they kept it open, the row says the new
 * words, and first that it changed, under the count it had, so
 * nothing rings; their yes takes only what the row they pressed
 * showed.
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

/** How a row opens where it asks another thing than they answered. */
const CHANGED = 'Changed since you answered "Keep It Open". ';

/** What a Journey says of a row that came back asking another thing. */
const ANEW = "Asked anew on its returned row, changed since he kept it open";

/** What `row` says to them, or nothing where none stands. */
const wordsOf = (row: WantEvent | undefined) =>
	row === undefined || row.said === null ? "" : row.said;

/** When the want of `row` began. */
const startOf = (row: WantEvent | undefined) =>
	row === undefined || row.said === null ? "" : row.since;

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
	const plan = state.documentPath ?? "";
	/** Another item is open of it, so its conclude asks another thing. */
	const opensAnother = () =>
		writeFileSync(
			plan,
			"# The plan\n\n## Work\n- [ ] open item\n- [ ] another\n",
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
		opensAnother,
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
		expect(held).toContain("The regress is held on a row in their launcher");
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

describe("a close they left by Keep It Open whose row came back, where what it asks changed since", () => {
	it("says what the close asks now, and first that it changed, under the count and the start it had, and their yes takes what it shows", async () => {
		const { state, concludes, types, opensAnother, row, picks, journey } =
			await hypha();
		await concludes();
		picks("Keep It Open");
		types("carry on with the rest");
		await concludes();
		const back = row();

		opensAnother();
		const held = refusal(await concludes());

		const anew = row();
		expect(wordsOf(anew).startsWith(CHANGED), wordsOf(anew)).toBe(true);
		expect(wordsOf(anew).slice(CHANGED.length)).not.toBe(wordsOf(back));
		expect(countOf(anew), "it rings under another count").toBe(countOf(back));
		expect(startOf(anew), "its first start moved").toBe(startOf(back));
		expect(held).toContain("The autolyse is held on a row in their launcher");
		expect(journey()).toContain(ANEW);

		expect(picks("Autolyse It"), "the pick was taken").toBe(true);
		expect(await concludes()).toMatchObject({ ok: true });
		expect(state.questStatus).toBe("concluded");
	});

	it("comes back saying so where it changed while they had left it, under the count they answered", async () => {
		const { concludes, types, opensAnother, row, picks, journey } =
			await hypha();
		await concludes();
		const was = row();
		picks("Keep It Open");

		opensAnother();
		types("carry on with the rest");
		const held = refusal(await concludes());

		const back = row();
		expect(wordsOf(back).startsWith(CHANGED), wordsOf(back)).toBe(true);
		expect(wordsOf(back).slice(CHANGED.length)).not.toBe(wordsOf(was));
		expect(countOf(back), "it rings under another count").toBe(countOf(was));
		expect(startOf(back), "its first start moved").toBe(startOf(was));
		expect(held).toContain("saying what the autolyse asks now");
		expect(journey()).toContain(ANEW);
	});

	it("says no more that it changed once they kept that open too and it asks the same, under the count it had", async () => {
		const { concludes, types, opensAnother, row, picks } = await hypha();
		await concludes();
		picks("Keep It Open");
		opensAnother();
		types("carry on with the rest");
		await concludes();
		const changed = row();
		expect(picks("Keep It Open"), "the second pick was taken").toBe(true);

		types("and what of the tree?");
		await concludes();

		// A row's words are cut to a length, so the opening is what is held.
		const opening = wordsOf(changed).slice(CHANGED.length, CHANGED.length + 60);
		expect(wordsOf(row()).startsWith(opening), wordsOf(row())).toBe(true);
		expect(countOf(row()), "it rings under another count").toBe(
			countOf(changed),
		);
	});

	it("takes no answer made to the row as they answered it", async () => {
		const { concludes, types, opensAnother, row, picks } = await hypha();
		await concludes();
		const was = row();
		const yes = (was?.said === null ? undefined : was?.ask)?.choices.find(
			(one) => one.label === "Autolyse It",
		);
		picks("Keep It Open");
		opensAnother();
		types("carry on with the rest");
		await concludes();

		answerWant(
			wantId("approval", startOf(was)),
			{ value: yes?.value ?? "" },
			sessionWants(),
			countOf(was),
		);

		expect(row(), "a yes to the words before lowered it").toBeDefined();
		expect(refusal(await concludes())).toContain(
			"The autolyse is held on a row in their launcher",
		);
	});

	it("is lowered and as they left it where the call comes in a run no line of theirs began", async () => {
		const { ctx, id, concludes, types, opensAnother, row, picks } =
			await hypha();
		const key = sealActKey("conclude", id);
		await concludes();
		picks("Keep It Open");
		types("carry on with the rest");
		await concludes();

		theirRunEnded(ctx, true);
		opensAnother();
		const held = refusal(await concludes());

		expect(row(), "a row stood saying what it asks no more").toBeUndefined();
		// Told what happened, not that they answered a row they never saw.
		expect(held).toContain(
			"What this conclude asks changed since the person was last shown or told it",
		);
		expect(held).not.toContain(KEPT_OPEN);
		expect(leftOnItsRow(ctx, key), "their answer was forgotten").toBe(true);
		expect(keptRowOf(key)).toBe("left");
	});

	it("is not closed by their yes where the close asks another thing than the row they pressed showed", async () => {
		const { state, concludes, types, opensAnother, row, picks, journey } =
			await hypha();
		await concludes();
		picks("Keep It Open");
		types("carry on with the rest");
		await concludes();
		const back = row();
		expect(picks("Autolyse It"), "the pick was taken").toBe(true);

		opensAnother();
		const held = refusal(await concludes());

		expect(state.questStatus).toBe("active");
		expect(wordsOf(row()).startsWith(CHANGED), wordsOf(row())).toBe(true);
		expect(countOf(row()), "it rings under another count").toBe(countOf(back));
		expect(held).toContain("saying what the autolyse asks now");
		expect(journey()).toContain(
			"His yes on its returned row was to other words than the close asks now: not taken",
		);
	});
});
