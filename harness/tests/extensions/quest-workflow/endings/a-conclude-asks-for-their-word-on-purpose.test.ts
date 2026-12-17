/**
 * A row is raised for the person only where a session asks for their
 * word on purpose, and what it reworded to close is said.
 *
 * On 16 December two sessions concluded a quest of theirs with items
 * of its plan unchecked, were refused, and had a row raised and the
 * bell judged in that same call. Each then settled what was open and
 * concluded, once 28 seconds on: a row had stood for the person over
 * a thing that never needed them. One of the two settled it by
 * rewriting three unchecked items as prose, which the count of boxes
 * let through and nothing said.
 *
 * So the first refusal raises nothing and says the two ways: close
 * what is open, or conclude by the same call with a `reason`, which
 * raises the row, saying what is open and that reason: its line is
 * cut to its width, so the whole is read in what it asks. And a seal
 * that follows a refusal counts, in its Journey line, the items that
 * left the plan by an edit and not a tick.
 */

import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { handle } from "../../../../extensions/quest-workflow/transitions.ts";
import { answerWanted } from "../../../../lib/guardian/wanted.ts";
import { forgetNoPerson } from "../../../../lib/internal/session/no-person.ts";
import { aHomeEachCase } from "../../support/held-rows.ts";
import { journeyOf, succeeded } from "../_helpers.ts";
import { theirSession } from "../support/their-session.ts";

/** What a verb answered, as a refusal says it: nothing where it went. */
const refusal = (result: Awaited<ReturnType<typeof handle>>) =>
	result.ok ? "" : result.guidance;

/** Why a session asks for their word, as it says it. */
const WHY = "the last item is another team's and may take a week";

aHomeEachCase("quest-on-purpose-");
afterEach(() => {
	forgetNoPerson();
	vi.restoreAllMocks();
});

let root: string;

beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "quest-on-purpose-quests-"));
	vi.stubEnv("XDG_CACHE_HOME", join(root, "cache"));
});

afterEach(() => {
	rmSync(root, { recursive: true, force: true });
});

/**
 * A quest of the person's, made and loaded in a session, with a plan
 * whose work is `items`, a line each.
 */
const quest = async (...items: string[]) => {
	const { state, ctx, act, row, picks } = theirSession(
		root,
		["make it so"],
		true,
	);
	succeeded(await act({ action: "create", title: "Calm Water" }));
	await act({ action: "think", kind: "plan", note: "scope" });
	await act({ action: "draft", title: "The plan" });
	const path = state.documentPath ?? "";
	/** Write the plan's work anew as `lines`. */
	const write = (...lines: string[]) =>
		writeFileSync(path, `# The plan\n\n## Work\n${lines.join("\n")}\n`);
	write(...items);
	const id = state.questId ?? "";
	const dir = state.questDir ?? "";
	const concludes = (reason?: string) =>
		act({ action: "conclude", id, ...(reason ? { reason } : {}) });
	return { state, ctx, concludes, write, row, picks, dir };
};

describe("a conclude of their hypha with something open, and no reason given", () => {
	it("is refused with the two ways, and raises no row", async () => {
		const { state, concludes, row } = await quest("- [ ] open item");

		const held = refusal(await concludes());

		expect(held).toContain(
			"it has 1 item of its plan unchecked, so this session's word alone doesn't conclude it.",
		);
		expect(held).toContain("No row is raised for them by this call.");
		expect(held).toContain(
			"Close what is open and conclude again, which needs no word of theirs",
		);
		expect(held).toContain("conclude by the same call with a `reason`");
		expect(row(), "a row was raised nobody asked for").toBeUndefined();
		expect(state.questStatus).toBe("active");
	});

	// Told only that a reason raises a row, a cell gave one and rang the
	// person over a hypha a cell had asked for.
	it("is told that the row a reason raises rings them and what it is for, and the cell's road", async () => {
		const { concludes } = await quest("- [ ] open item");

		const held = refusal(await concludes());

		expect(held).toContain(
			"raises a row in their launcher, which rings them with what is open and your reason: it is for work they asked for or took up that should close with that open.",
		);
		expect(held).toContain(
			"Where a cell asked for this hypha and its record doesn't say so, say your reason to that cell and leave the hypha open, raising no row.",
		);
		expect(held).not.toContain("or, where it should close with that open");
	});

	it("concludes on a yes they type in its window, with no row raised", async () => {
		const { state, ctx, concludes, row } = await quest("- [ ] open item");
		(ctx as { hasUI: boolean }).hasUI = true;
		await concludes();

		answerWanted(
			ctx,
			true,
			{ text: "yes, conclude it", at: Date.now() },
			false,
		);

		expect(await concludes()).toMatchObject({ ok: true });
		expect(state.questStatus).toBe("concluded");
		expect(row(), "a row was raised nobody asked for").toBeUndefined();
	});

	it("is not taken by a yes typed where no window stands", async () => {
		const { state, ctx, concludes } = await quest("- [ ] open item");
		await concludes();

		answerWanted(ctx, true, { text: "yes", at: Date.now() }, false);

		expect(await concludes()).toMatchObject({ ok: false });
		expect(state.questStatus).toBe("active");
	});
});

describe("a conclude of their hypha with something open, and a reason given", () => {
	it("raises a row that says what is open and the reason", async () => {
		const { state, concludes, row, picks } = await quest("- [ ] open item");
		await concludes();

		const held = refusal(await concludes(WHY));

		expect(held).toContain("The conclude is held on a row in their launcher");
		expect(row()?.said).toContain(
			"Held for your word: autolysing the hypha Calm Water, with 1 item of its plan unchecked; its session says: ",
		);
		expect(row()?.asked).toContain(
			`since you asked for this hypha: autolysing the hypha Calm Water, with 1 item of its plan unchecked; its session says: ${WHY}. "Autolyse It" is your word for it`,
		);
		expect(state.questStatus).toBe("active");
		expect(picks("Autolyse It"), "the pick was taken").toBe(true);
		expect(await concludes()).toMatchObject({ ok: true });
		expect(state.questStatus).toBe("concluded");
	});

	// A later reason once took the first one's place, and the row put
	// back rang them again: a-held-close-is-one-ask.test.ts has the rest.
	it("keeps the reason first said on its row where a later call says another", async () => {
		const { concludes, row } = await quest("- [ ] open item");
		await concludes(WHY);

		await concludes("it waits on a vendor");

		expect(row()?.asked).toContain(`; its session says: ${WHY}.`);
	});

	it("keeps the row as it stands where a call gives no reason after", async () => {
		const { concludes, row } = await quest("- [ ] open item");
		await concludes(WHY);

		const held = refusal(await concludes());

		expect(held).toContain("No row is raised for them by this call.");
		expect(row()?.asked).toContain(`; its session says: ${WHY}.`);
	});

	it("raises no row anew for another reason once they answered Keep It Open", async () => {
		const { concludes, row, picks } = await quest("- [ ] open item");
		await concludes(WHY);
		expect(picks("Keep It Open"), "the pick was taken").toBe(true);

		const held = refusal(await concludes("it waits on a vendor"));

		expect(held).toContain("Keep It Open");
		expect(row(), "they were asked again inside the half day").toBeUndefined();
	});
});

describe("a seal that follows a refused conclude", () => {
	it("counts in its Journey line the items that left the plan by an edit and not a tick", async () => {
		const { state, concludes, write, dir } = await quest(
			"- [x] done item",
			"- [ ] first open item",
			"- [ ] second open item",
			"- [ ] third open item",
		);
		await concludes();
		write(
			"- [x] done item",
			"- [x] first open item",
			"Carried: the second and third, as notes.",
		);

		const sealed = succeeded(await concludes());

		expect(state.questStatus).toBe("concluded");
		expect(journeyOf(dir)).toContain(
			"Autolysed the hypha, with 2 items of its plan reworded, not ticked.",
		);
		expect(sealed.message).toContain(
			"2 items of its plan were reworded, not ticked, since its conclude was refused.",
		);
	});

	it("counts an item whose words changed as it was ticked", async () => {
		const { concludes, write, dir } = await quest("- [ ] open item");
		await concludes();
		write("- [x] open item, carried as a note");

		succeeded(await concludes());

		expect(journeyOf(dir)).toContain(
			"Autolysed the hypha, with 1 item of its plan reworded, not ticked.",
		);
	});

	it("counts none where each item was ticked", async () => {
		const { concludes, write, dir } = await quest("- [ ] open item");
		await concludes();
		write("- [x] open item");

		const sealed = succeeded(await concludes());

		expect(journeyOf(dir)).toContain("Autolysed the hypha.");
		expect(sealed.message).not.toContain("reworded");
	});

	it("counts none where no conclude was refused", async () => {
		const { concludes, dir } = await quest("- [x] done item");

		succeeded(await concludes());

		expect(journeyOf(dir)).toContain("Autolysed the hypha.");
	});
});
