/**
 * A close held for the person's word is one ask, however often its
 * session tries it and whatever it says of why.
 *
 * On 17 December a session retired a hypha of theirs and a row rose
 * and rang. They typed a question in its window, which lowered the
 * row and left nothing behind, so the retire tried again, with other
 * words for its reason, was a new ask: a second row. They typed that
 * the session should clear it, the session retired a third time, and
 * a third row rose and rang. Each refusal said the same words, so
 * the session could not tell they had answered.
 *
 * So a close tried again keeps its row, its start and its first
 * words while what it asks is the same, whatever reason is said with
 * it; and a line they type that is no yes is kept as their answer,
 * as Keep It Open on the row is: the same call raises no row, and
 * its refusal says they wrote and that the hypha stays open.
 */

import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { handle } from "../../../../extensions/quest-workflow/transitions.ts";
import { answerWanted } from "../../../../lib/guardian/wanted.ts";
import { forgetNoPerson } from "../../../../lib/internal/session/no-person.ts";
import { aHomeEachCase } from "../../support/held-rows.ts";
import { succeeded } from "../_helpers.ts";
import { theirSession } from "../support/their-session.ts";

/** What a verb answered, as a refusal says it: nothing where it went. */
const refusal = (result: Awaited<ReturnType<typeof handle>>) =>
	result.ok ? "" : result.guidance;

/** Why a session asks for their word, as it first says it. */
const WHY = "its work moved to another hypha";

/** Half a day, the time an act they answered waits to be asked anew. */
const HALF_A_DAY_MS = 12 * 60 * 60 * 1000;

/** What a close is told once a line of theirs that was no yes answered it. */
const THEY_WROTE =
	"The person wrote in this session after the row that held this rose, and their line was not read as a yes, so the hypha Calm Water stays open and this call raises no row for it. If their line asked this session to clear that row, it is cleared already: call nothing more for it.";

aHomeEachCase("quest-one-ask-");
afterEach(() => {
	forgetNoPerson();
	vi.restoreAllMocks();
});

let root: string;

beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "quest-one-ask-quests-"));
	vi.stubEnv("XDG_CACHE_HOME", join(root, "cache"));
});

afterEach(() => {
	rmSync(root, { recursive: true, force: true });
});

/**
 * A hypha of the person's, made and loaded in a session with a
 * window of theirs: its closes, the line they type there, a yes or
 * not, and the plan it is given, whose work is a line an item.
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
	const retires = (reason = WHY) => act({ action: "retire", id, reason });
	const concludes = (reason = WHY) => act({ action: "conclude", id, reason });
	const types = (text: string, yes = false) =>
		answerWanted(ctx, yes, { text, at: Date.now() }, true);
	const plans = async (...items: string[]) => {
		await act({ action: "think", kind: "plan", note: "scope" });
		await act({ action: "draft", title: "The plan" });
		const path = state.documentPath ?? "";
		const write = (...lines: string[]) =>
			writeFileSync(path, `# The plan\n\n## Work\n${lines.join("\n")}\n`);
		write(...items);
		return write;
	};
	return { state, retires, concludes, types, plans, row, picks, startsAgain };
};

describe("a close held on a row, tried again while the row stands", () => {
	it("keeps its row, its start and its first words where a retire says another reason", async () => {
		const { retires, row } = await hypha();
		await retires();
		const was = row();

		const held = refusal(await retires("nobody wants it now"));

		expect(was?.asked).toContain(`: ${WHY}.`);
		expect(row(), "its start, its words or its count moved").toEqual(was);
		expect(held).toContain("The retire is held on a row in their launcher");
		expect(held).toContain(
			"It is the row raised when this was first asked, and it keeps the words it had then: calling again changes nothing on it.",
		);
	});

	it("keeps its row, its start and its first words where a conclude says another reason", async () => {
		const { concludes, plans, row } = await hypha();
		await plans("- [ ] open item");
		await concludes();
		const was = row();

		await concludes("it waits on a vendor");

		expect(was?.asked).toContain(`; its session says: ${WHY}.`);
		expect(row(), "its start, its words or its count moved").toEqual(was);
	});

	it("is raised in place where what it asks changed: more stands open than its row says", async () => {
		const { concludes, plans, row } = await hypha();
		const write = await plans("- [ ] open item");
		await concludes();
		const was = row();
		write("- [ ] open item", "- [ ] another");

		await concludes();

		expect(was?.asked).toContain("with 1 item of its plan unchecked");
		expect(row()?.asked).toContain("with 2 items of its plan unchecked");
		expect(row()?.ask?.raised, "the row was not raised anew").not.toBe(
			was?.ask?.raised,
		);
	});

	it("says nothing of a row that keeps its words where the call is the first", async () => {
		const { retires } = await hypha();

		const held = refusal(await retires());

		expect(held).toContain("The retire is held on a row in their launcher");
		expect(held).not.toContain("calling again");
	});
});

describe("a close held on a row, once a line they typed that was no yes ended it", () => {
	it("raises no row where it is tried again, and is told they wrote and that the hypha stays open", async () => {
		const { state, retires, types, row } = await hypha();
		await retires();

		types("what do you want me for?");
		const held = refusal(await retires("nobody wants it now"));

		expect(row(), "a second row rose for an ask they answered").toBeUndefined();
		expect(held).toContain(THEY_WROTE);
		expect(held).toContain(
			"Don't retire it or ask them another way, and carry on with its work.",
		);
		expect(held, "a row was promised").not.toContain(
			"on a row in their launcher",
		);
		expect(state.questStatus).toBe("active");
	});

	// The case of 17 December, whole: three retires and two lines.
	it("is one row from first to last, through each line and each retire after it", async () => {
		const { state, retires, types, row } = await hypha();
		await retires();
		expect(row(), "no row was raised").toBeDefined();

		types("what do you want me for?");
		await retires("it is spent, and its record says so");
		expect(row(), "a second row rose").toBeUndefined();
		types("you clear it");
		const held = refusal(await retires("the person asked to clear it"));

		expect(row(), "a third row rose").toBeUndefined();
		expect(held).toContain(THEY_WROTE);
		expect(state.questStatus).toBe("active");
	});

	it("says of a conclude that it goes on no word of theirs once nothing is open", async () => {
		const { concludes, plans, types, row } = await hypha();
		await plans("- [ ] open item");
		await concludes();

		types("not now");
		const held = refusal(await concludes());

		expect(row(), "a second row rose").toBeUndefined();
		expect(held).toContain(THEY_WROTE);
		expect(held).toContain(
			"Once nothing of it is open it concludes on no word of theirs.",
		);
	});

	it("is told the same where a conclude gives no reason after, or more stands open", async () => {
		const { concludes, plans, types, row } = await hypha();
		const write = await plans("- [ ] open item");
		await concludes();
		types("not now");

		expect(refusal(await concludes("")), "no reason").toContain(THEY_WROTE);
		write("- [ ] open item", "- [ ] another");
		expect(refusal(await concludes()), "more open").toContain(THEY_WROTE);
		expect(row(), "a row rose over their line").toBeUndefined();
	});

	it("is not taken by a yes they type after it: that yes answers nothing that waits", async () => {
		const { state, retires, types } = await hypha();
		await retires();

		types("what do you want me for?");
		types("yes", true);

		expect(refusal(await retires())).toContain(THEY_WROTE);
		expect(state.questStatus).toBe("active");
	});

	it("stays answered through a start of its session: no row, and the same word to the session", async () => {
		const { retires, types, startsAgain } = await hypha();
		await retires();
		types("what do you want me for?");

		const again = startsAgain();
		const held = refusal(await retires());

		expect(again.row(), "a start raised a row they answered").toBeUndefined();
		expect(held).toContain(THEY_WROTE);
	});

	it("is asked anew once it has waited half a day", async () => {
		const { state, retires, types, row } = await hypha();
		await retires();
		types("what do you want me for?");
		vi.spyOn(Date, "now").mockReturnValue(Date.now() + HALF_A_DAY_MS + 1);

		const held = refusal(await retires());

		expect(held).toContain("The retire is held on a row in their launcher");
		expect(row()?.ask?.choices.map((one) => one.label)).toEqual([
			"Regress It",
			"Keep It Open",
		]);
		expect(state.questStatus).toBe("active");
	});
});

describe("a close held on a row, and the answers that stand as they did", () => {
	it("goes on by the same call on a yes they type while its row stands", async () => {
		const { state, retires, types, row } = await hypha();
		await retires();

		types("yes", true);

		expect(row(), "a row stood for an act taken").toBeUndefined();
		expect(await retires()).toMatchObject({ ok: true });
		expect(state.questStatus).toBe("retired");
	});

	it("stays as they answered on its row through a line they type after: Keep It Open, and no row anew", async () => {
		const { retires, types, row, picks } = await hypha();
		await retires();
		expect(picks("Keep It Open"), "the pick was taken").toBe(true);

		types("carry on with the rest");
		const held = refusal(await retires("nobody wants it now"));

		expect(row(), "they were asked again inside the half day").toBeUndefined();
		expect(held).toContain('The person answered "Keep It Open" on the row');
	});
});
