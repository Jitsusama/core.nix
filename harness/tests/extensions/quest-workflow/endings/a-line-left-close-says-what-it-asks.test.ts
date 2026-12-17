/**
 * A close the person left by a line they typed says, once its row
 * is back, what the close asks at that moment, and their yes closes
 * only what they were shown or told.
 *
 * A row a line of theirs lowered came back with the words it had
 * when they typed, though the close asked another thing by then, as
 * with another item open, and their yes on it was taken by the
 * close as it then asked: a yes spent on more than they read. A row
 * they had pressed Keep It Open on already says what it asks now
 * (a-pressed-close-comes-back.test.ts); this holds the same for one
 * a line left. Where what it asks changed, the row says the new
 * words in place, and first that it changed since they typed, under
 * the count and the start it had, so nothing rings. A yes they
 * press on the row, type while it stands, or type as their next
 * line after the session told them it stays open, is let go where
 * the close asks another thing at the call than they were shown or
 * told, and the hypha stays open.
 *
 * A returned row lowered because what it asks changed in a run no
 * line of theirs began, and a yes let go, left the close told as
 * one they had answered, with a yes as their next line awaited: a
 * yes to words no row showed them. So such a close is told what
 * happened, awaits no typed yes, and is back for their press at
 * their next line; the lowering is written in the Journey.
 */

import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { handle } from "../../../../extensions/quest-workflow/transitions.ts";
import { keptRowOf } from "../../../../lib/guardian/kept-rows.ts";
import {
	answerWanted,
	leftByTheirLine,
	theirRunEnded,
} from "../../../../lib/guardian/wanted.ts";
import { forgetNoPerson } from "../../../../lib/internal/session/no-person.ts";
import type { WantEvent } from "../../../../lib/internal/session/wants.ts";
import { sealActKey } from "../../../../lib/mesh/looks/awaited.ts";
import { aHomeEachCase } from "../../support/held-rows.ts";
import { journeyOf, succeeded } from "../_helpers.ts";
import { theirSession } from "../support/their-session.ts";

/** What a verb answered, as a refusal says it: nothing where it went. */
const refusal = (result: Awaited<ReturnType<typeof handle>>) =>
	result.ok ? "" : result.guidance;

/** How a row opens where it asks another thing than when they typed. */
const CHANGED = "Changed since you answered by typing. ";

/** What a close is told where a line of theirs left it and no row rises. */
const THEY_WROTE =
	"The person wrote in this session after the row that held this rose";

/** What a close is told once its row is back saying what it asks now. */
const ASKS_NOW = "saying what the autolyse asks now";

/** What a close is told where it asks another thing than they were shown. */
const NOT_SHOWN =
	"What this autolyse asks changed since the person was last shown or told it";

/** What a close is told where a yes as their next line is awaited. */
const YES_NEXT = "a yes as their next line here closes it";

/** What a Journey says of a returned row lowered for a change. */
const LOWERED =
	"Lowered its returned row: what it asks changed in a run no line of his began";

/** What a Journey says of a row that came back asking another thing. */
const ANEW = "Asked anew on its returned row, changed since his line";

/** What a Journey says of a yes on a returned row let go. */
const PRESSED_OTHER =
	"His yes on its returned row was to other words than the close asks now: not taken";

/** What a Journey says of a typed yes let go, before their line. */
const TYPED_OTHER =
	"His typed yes was to other words than the close asks now, not taken: ";

/** What `row` says to them, or nothing where none stands. */
const wordsOf = (row: WantEvent | undefined) =>
	row === undefined || row.said === null ? "" : row.said;

/** When the want of `row` began. */
const startOf = (row: WantEvent | undefined) =>
	row === undefined || row.said === null ? "" : row.since;

/** The count `row` is said under. */
const countOf = (row: WantEvent | undefined) =>
	(row?.said === null ? undefined : row?.ask?.raised) ?? 0;

aHomeEachCase("quest-line-left-asks-");
afterEach(() => {
	forgetNoPerson();
	vi.restoreAllMocks();
	vi.useRealTimers();
});

let root: string;

beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "quest-line-left-asks-quests-"));
	vi.stubEnv("XDG_CACHE_HOME", join(root, "cache"));
});

afterEach(() => {
	rmSync(root, { recursive: true, force: true });
});

/**
 * A hypha of the person's with an item open, made and loaded in a
 * session with a window of theirs: its conclude, the lines they
 * type there, a yes or not, into a run that goes on unless it
 * `ends`, the end of a run on a reply, and how many items are open
 * of it, which is what its conclude asks.
 */
const hypha = async () => {
	const { state, ctx, act, row, picks, startsAgain, takesBack } = theirSession(
		root,
		["make it so"],
		true,
	);
	(ctx as { hasUI: boolean }).hasUI = true;
	succeeded(await act({ action: "create", title: "Calm Water" }));
	const id = state.questId ?? "";
	await act({ action: "think", kind: "plan", note: "scope" });
	await act({ action: "draft", title: "The plan" });
	const plan = state.documentPath ?? "";
	const items = ["open item", "another", "a third"];
	/** That many items are open of it, so its conclude asks another thing. */
	const opens = (many: number) =>
		writeFileSync(
			plan,
			`# The plan\n\n## Work\n${items
				.slice(0, many)
				.map((item) => `- [ ] ${item}\n`)
				.join("")}`,
		);
	opens(1);
	const concludes = (reason = "its work moved to another hypha") =>
		act({ action: "conclude", id, reason });
	const types = (text: string, ends = false, yes = false) => {
		answerWanted(ctx, yes, { text, at: Date.now() }, true);
		if (ends) theirRunEnded(ctx, true);
	};
	const saysYes = (text = "yes") => types(text, false, true);
	const runEnds = () => theirRunEnded(ctx, true);
	const journey = () => journeyOf(state.questDir ?? "");
	return {
		state,
		ctx,
		key: sealActKey("conclude", id),
		concludes,
		types,
		saysYes,
		runEnds,
		opens,
		row,
		picks,
		startsAgain,
		takesBack,
		journey,
	};
};

describe("a close a line of theirs left, called again inside a run a line of theirs began", () => {
	it("comes back saying what it asks now, and first that it changed since they typed, under the count and the start it had", async () => {
		const { concludes, types, opens, row, journey } = await hypha();
		await concludes();
		const was = row();

		types("what do you want me for?");
		opens(2);
		const held = refusal(await concludes());

		const back = row();
		expect(wordsOf(back).startsWith(CHANGED), wordsOf(back)).toBe(true);
		expect(wordsOf(back).slice(CHANGED.length)).not.toBe(wordsOf(was));
		expect(countOf(back), "it rings under another count").toBe(countOf(was));
		expect(startOf(back), "its first start moved").toBe(startOf(was));
		expect(held).toContain(ASKS_NOW);
		expect(journey()).toContain(ANEW);
	});

	it("says the new words in place where it changed while its row stood again, under the count it had", async () => {
		const { concludes, types, opens, row, journey } = await hypha();
		await concludes();
		const was = row();
		types("what do you want me for?");
		await concludes();

		opens(2);
		await concludes();

		expect(wordsOf(row()).startsWith(CHANGED), wordsOf(row())).toBe(true);
		expect(countOf(row()), "it rings under another count").toBe(countOf(was));
		expect(startOf(row()), "its first start moved").toBe(startOf(was));
		expect(journey()).toContain(ANEW);
	});

	it("is lowered and as their line left it where it changed and the call comes in a run no line of theirs began", async () => {
		const { ctx, key, concludes, types, runEnds, opens, row, journey } =
			await hypha();
		await concludes();
		types("what do you want me for?");
		await concludes();

		runEnds();
		opens(2);
		const held = refusal(await concludes());

		expect(row(), "a row stood saying what it asks no more").toBeUndefined();
		expect(held).toContain(NOT_SHOWN);
		expect(held).not.toContain(YES_NEXT);
		expect(leftByTheirLine(ctx, key), "their line was forgotten").toBe(true);
		expect(keptRowOf(key)).toBe("left");
		expect(journey()).toContain(LOWERED);
	});

	it("is as their line left it where its session takes its returned row back", async () => {
		const { ctx, key, concludes, types, runEnds, row, takesBack } =
			await hypha();
		await concludes();
		types("what do you want me for?");
		await concludes();

		takesBack(key);
		runEnds();
		const held = refusal(await concludes());

		expect(row(), "a row rose for what they answered").toBeUndefined();
		expect(held).toContain(THEY_WROTE);
		expect(leftByTheirLine(ctx, key), "their line was forgotten").toBe(true);
	});

	it("is known as a line's still after a start of its session, saying that it changed as it did", async () => {
		const { ctx, key, concludes, types, opens, startsAgain } = await hypha();
		await concludes();
		types("what do you want me for?");
		opens(2);
		await concludes();

		const again = startsAgain();
		const stood = wordsOf(again.row());
		opens(3);
		const held = refusal(await concludes());

		expect(stood.startsWith(CHANGED), stood).toBe(true);
		expect(again.row(), "a row stood saying what it asks no more").toBe(
			undefined,
		);
		expect(held).toContain(NOT_SHOWN);
		expect(leftByTheirLine(ctx, key), "their line was forgotten").toBe(true);
	});
});

describe("their yes to a close a line of theirs left", () => {
	it("is let go where they press it on the returned row and the close asks another thing than the row showed, and the row is back at their next line", async () => {
		const { state, concludes, types, runEnds, opens, row, picks, journey } =
			await hypha();
		await concludes();
		const was = row();
		types("what do you want me for?");
		await concludes();
		runEnds();
		expect(picks("Autolyse It"), "the pick was taken").toBe(true);

		opens(2);
		const held = refusal(await concludes());

		expect(state.questStatus).toBe("active");
		expect(row(), "a row rose in a run not theirs").toBeUndefined();
		expect(held).toContain(NOT_SHOWN);
		expect(held).not.toContain(YES_NEXT);
		expect(journey()).toContain(PRESSED_OTHER);
		runEnds();
		types("what changed?");
		expect(refusal(await concludes())).toContain(ASKS_NOW);
		expect(wordsOf(row()).startsWith(CHANGED), wordsOf(row())).toBe(true);
		expect(countOf(row()), "it rings under another count").toBe(countOf(was));
	});

	it("is not awaited as their next line once a yes of theirs was let go", async () => {
		const { state, concludes, types, saysYes, runEnds, opens, picks } =
			await hypha();
		await concludes();
		types("what do you want me for?");
		await concludes();
		runEnds();
		picks("Autolyse It");
		opens(2);
		await concludes();
		runEnds();

		saysYes();
		const held = refusal(await concludes());

		expect(state.questStatus).toBe("active");
		expect(held).toContain(ASKS_NOW);
	});

	it("is not awaited as their next line once a row they had pressed to keep open was lowered for a change", async () => {
		const { state, concludes, types, saysYes, runEnds, opens, picks, journey } =
			await hypha();
		await concludes();
		picks("Keep It Open");
		types("carry on with the rest");
		await concludes();
		runEnds();
		opens(2);
		const lowered = refusal(await concludes());
		runEnds();

		saysYes();
		const held = refusal(await concludes());

		expect(lowered).toContain(NOT_SHOWN);
		expect(lowered).not.toContain(YES_NEXT);
		expect(journey()).toContain(LOWERED);
		expect(state.questStatus).toBe("active");
		expect(held).toContain(ASKS_NOW);
	});

	it("is let go where they type it while the returned row stands and the close asks another thing than the row showed", async () => {
		const { state, concludes, types, saysYes, opens, row, journey } =
			await hypha();
		await concludes();
		types("what do you want me for?");
		await concludes();
		saysYes("yes, close it");

		opens(2);
		const held = refusal(await concludes());

		expect(state.questStatus).toBe("active");
		expect(wordsOf(row()).startsWith(CHANGED), wordsOf(row())).toBe(true);
		expect(held).toContain(ASKS_NOW);
		expect(journey()).toContain(`${TYPED_OTHER}yes, close it`);
	});

	it("closes it where they type it while the returned row stands and the close asks what the row showed", async () => {
		const { state, concludes, types, saysYes } = await hypha();
		await concludes();
		types("what do you want me for?");
		await concludes();

		saysYes();

		expect(await concludes()).toMatchObject({ ok: true });
		expect(state.questStatus).toBe("concluded");
	});

	it("is let go where it is their next line after they were told it stays open and the close asks another thing than at that call", async () => {
		const { state, concludes, types, saysYes, runEnds, opens, journey } =
			await hypha();
		await concludes();
		types("what do you want me for?", true);
		await concludes();
		runEnds();

		opens(2);
		saysYes();
		const held = refusal(await concludes());

		expect(state.questStatus).toBe("active");
		expect(held).toContain(ASKS_NOW);
		expect(journey()).toContain(`${TYPED_OTHER}yes`);
	});

	it("closes what the call that told them asked, though its row had shown another thing", async () => {
		const { state, concludes, types, saysYes, runEnds, opens } = await hypha();
		await concludes();
		types("what do you want me for?", true);
		opens(2);
		await concludes();
		runEnds();

		saysYes();

		expect(await concludes()).toMatchObject({ ok: true });
		expect(state.questStatus).toBe("concluded");
	});
});
