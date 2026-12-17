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
 *
 * A kept answer is not the end of it, by a ruling of that night:
 * their typing stops nothing, and nothing of theirs closes without
 * their say. So the refusal has the session tell them a yes as
 * their next line closes it, and that line, where a plain yes,
 * takes the close with no row. And a close called again inside a
 * run a line of theirs began puts the row back as it was, with no
 * bell, for their press. Each such line of theirs is written whole
 * in the hypha's Journey, for the hour's count.
 */

import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { handle } from "../../../../extensions/quest-workflow/transitions.ts";
import {
	answerWanted,
	theirRunEnded,
} from "../../../../lib/guardian/wanted.ts";
import { forgetNoPerson } from "../../../../lib/internal/session/no-person.ts";
import { aHomeEachCase } from "../../support/held-rows.ts";
import { journeyOf, succeeded } from "../_helpers.ts";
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

/** What the refusal that arms their next line adds, at its end. */
const YES_NEXT =
	" Tell them in one plain line that it stays open and that a yes as their next line here closes it. If their next line says yes, make this same call again: that yes is their word for it.";

/** What a retire is told once its row is back for their press. */
const BACK =
	'The person wrote in this session, so the row that held this is back in their launcher as it was, with no bell, for their press. Tell them in one plain line that the entry is back and what each press does: "Regress It" regresses the hypha Calm Water and "Keep It Open" leaves it open. Don\'t ask them to type anything, and don\'t regress it again: you are told their answer at once.';

/**
 * A hypha of the person's, made and loaded in a session with a
 * window of theirs: its closes, the line they type there, a yes or
 * not, after which the run it began ends unless it is said to go
 * on, and the plan it is given, whose work is a line an item.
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
	const types = (text: string, yes = false, runGoesOn = false) => {
		answerWanted(ctx, yes, { text, at: Date.now() }, true);
		if (!runGoesOn) theirRunEnded(ctx, true);
	};
	const runEnds = (replied = true) => theirRunEnded(ctx, replied);
	const journey = () => journeyOf(state.questDir ?? "");
	const plans = async (...items: string[]) => {
		await act({ action: "think", kind: "plan", note: "scope" });
		await act({ action: "draft", title: "The plan" });
		const path = state.documentPath ?? "";
		const write = (...lines: string[]) =>
			writeFileSync(path, `# The plan\n\n## Work\n${lines.join("\n")}\n`);
		write(...items);
		return write;
	};
	return {
		state,
		retires,
		concludes,
		types,
		runEnds,
		plans,
		row,
		picks,
		startsAgain,
		journey,
	};
};

describe("a close held on a row, tried again while the row stands", () => {
	it("keeps its row, its start and its first words where a retire says another reason", async () => {
		const { retires, row } = await hypha();
		await retires();
		const was = row();

		const held = refusal(await retires("nobody wants it now"));

		expect(was?.asked).toContain(`: ${WHY}.`);
		expect(row(), "its start, its words or its count moved").toEqual(was);
		expect(held).toContain("The regress is held on a row in their launcher");
		expect(held).toContain(
			"It is the row raised when this was first asked, and it keeps the words it had then: calling again changes nothing on it. If it stops being wanted,",
		);
		expect(held).toContain('take it back with the away tool (withdraw: "');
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

		expect(held).toContain("The regress is held on a row in their launcher");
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
			"Don't regress it or ask them another way, and carry on with its work.",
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
			"Once nothing of it is open it autolyses on no word of theirs.",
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

	it("is not taken by a yes they type before its session was refused and told them: that yes answers nothing that waits", async () => {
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

		expect(held).toContain("The regress is held on a row in their launcher");
		expect(row()?.ask?.choices.map((one) => one.label)).toEqual([
			"Regress It",
			"Keep It Open",
		]);
		expect(state.questStatus).toBe("active");
	});
});

describe("a close they left, once its session was refused and told them so", () => {
	it("goes on by the same call where their very next line is a yes: no row, and both lines in its Journey", async () => {
		const { state, retires, types, runEnds, row, journey } = await hypha();
		await retires();
		types("what do you want me for?");

		const held = refusal(await retires());
		runEnds();
		types("yes", true);

		expect(held).toContain(THEY_WROTE);
		expect(held.endsWith(YES_NEXT), "it was not told of their next line").toBe(
			true,
		);
		expect(row(), "a row rose").toBeUndefined();
		expect(journey()).toContain("Typed, not a yes: what do you want me for?");
		expect(await retires()).toMatchObject({ ok: true });
		expect(state.questStatus).toBe("retired");
		expect(journey()).toContain("Closed on his typed yes: yes");
	});

	it("is spent by any other next line: a yes after that takes nothing, and no refusal promises one", async () => {
		const { state, retires, types, runEnds } = await hypha();
		await retires();
		types("what do you want me for?");
		await retires();
		runEnds();

		types("let me think");
		types("yes", true);
		const held = refusal(await retires());

		expect(held).toContain(THEY_WROTE);
		expect(held, "a yes was promised again").not.toContain(
			"a yes as their next line",
		);
		expect(state.questStatus).toBe("active");
	});

	it("goes on the same way after Keep It Open on its row", async () => {
		const { state, retires, types, runEnds, picks } = await hypha();
		await retires();
		expect(picks("Keep It Open"), "the pick was taken").toBe(true);

		const held = refusal(await retires());
		runEnds();
		types("do it", true);

		expect(held).toContain('The person answered "Keep It Open" on the row');
		expect(held.endsWith(YES_NEXT), "it was not told of their next line").toBe(
			true,
		);
		expect(await retires()).toMatchObject({ ok: true });
		expect(state.questStatus).toBe("retired");
	});

	it("is not theirs by a yes typed into the run that refused it, before they were told: that yes was for something else", async () => {
		const { state, retires, types, runEnds, picks } = await hypha();
		await retires();
		expect(picks("Keep It Open"), "the pick was taken").toBe(true);
		await retires();

		types("ok", true, true);
		const held = refusal(await retires());

		expect(held).toContain('The person answered "Keep It Open" on the row');
		expect(state.questStatus).toBe("active");
		runEnds();
		types("yes", true);
		expect(await retires(), "that line spent it").toMatchObject({ ok: true });
	});

	it("is not theirs by a yes after a run that was stopped or failed: no reply told them, and that yes was for something else", async () => {
		const { state, retires, types, runEnds, picks } = await hypha();
		await retires();
		expect(picks("Keep It Open"), "the pick was taken").toBe(true);
		await retires();

		runEnds(false);
		types("go ahead", true);
		const held = refusal(await retires());

		expect(held).toContain('The person answered "Keep It Open" on the row');
		expect(held, "a yes was promised again").not.toContain(
			"a yes as their next line",
		);
		expect(state.questStatus).toBe("active");
	});
});

describe("a close they left by a line, called again inside the run that line began", () => {
	it("is back on its row as it was, its start and its count with it, and its session is told it is for their press", async () => {
		const { state, retires, types, row, journey } = await hypha();
		await retires();
		const was = row();

		types("what do you want me for?", false, true);
		expect(row(), "their line left the row standing").toBeUndefined();
		const held = refusal(await retires("nobody wants it now"));

		expect(row(), "its start, its words or its count moved").toEqual(was);
		expect(held).toContain(BACK);
		expect(journey()).toContain(
			"Back for his press after his line: what do you want me for?",
		);
		expect(state.questStatus).toBe("active");
	});

	it("is theirs by a press of the row that came back", async () => {
		const { state, retires, types, picks } = await hypha();
		await retires();
		types("you clear it", false, true);
		await retires();

		expect(picks("Regress It"), "the pick was taken").toBe(true);

		expect(await retires()).toMatchObject({ ok: true });
		expect(state.questStatus).toBe("retired");
	});

	it("is theirs by a yes as their next line, as a row that stands is", async () => {
		const { state, retires, types, row } = await hypha();
		await retires();
		types("what do you want me for?", false, true);
		await retires();

		types("yes", true);

		expect(row(), "a row stood for an act taken").toBeUndefined();
		expect(await retires()).toMatchObject({ ok: true });
		expect(state.questStatus).toBe("retired");
	});

	it("stays down where the call comes in a run no line of theirs began", async () => {
		const { retires, types, row } = await hypha();
		await retires();
		types("what do you want me for?");

		const held = refusal(await retires());

		expect(row(), "a row rose in a run not theirs").toBeUndefined();
		expect(held).not.toContain("is back in their launcher");
	});

	it("stays answered where they pressed Keep It Open: no row comes back for a line after", async () => {
		const { retires, types, row, picks } = await hypha();
		await retires();
		expect(picks("Keep It Open"), "the pick was taken").toBe(true);

		types("carry on with the rest", false, true);
		const held = refusal(await retires());

		expect(row(), "an answered row came back").toBeUndefined();
		expect(held).toContain('The person answered "Keep It Open" on the row');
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
