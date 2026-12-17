/**
 * A quest the person asked for does not conclude on a merge: what it
 * merged that is not on a machine they work at is open, and holds the
 * conclude as anything open does.
 *
 * Joel, 14 December: «i don't have to state my approval of conclusion
 * when it is literally delivered, i just don't like undelivered things
 * being closed without me having a say». Until 16 December the seal
 * counted nothing of delivery, so a quest whose plan was checked and
 * whose changes were merged concluded with nothing of it on a machine
 * of theirs. The machine's node says what each of their machines is
 * built from, so the conclude asks it, and holds a change against the
 * point of trunk that build holds. A machine whose build holds none
 * of the change's repository is left out of that, and the conclude
 * names it, so «delivered» is never read as true of it.
 *
 * Where the merge is all that is open, the hold is said to the
 * session alone. Five times in ninety minutes on 16 December a
 * session on a machine lent for the work concluded its hypha on a
 * merge, and each time a row stood for the person and rang over a
 * question that was never theirs: nothing they answer puts a change
 * on a machine. So no row is raised for it, with a reason or without,
 * and a row that stood from before is lowered.
 */

import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import type { handle } from "../../../../extensions/quest-workflow/transitions.ts";
import { answerWanted } from "../../../../lib/guardian/wanted.ts";
import { stateDir } from "../../../../lib/internal/paths.ts";
import { ownChangesBeside } from "../../../../lib/mesh/looks/own-changes.ts";
import { keepStanding } from "../../../support/kept-changes.ts";
import { aHomeEachCase } from "../../support/held-rows.ts";
import { succeeded } from "../_helpers.ts";
import { aRootAndNodeEachCase } from "../support/kestrel-node.ts";
import { theirSession } from "../support/their-session.ts";

const NOON = Date.parse("2026-12-08T12:00:00Z");
const MINUTE = 60_000;

/** The address of the change the widgets number `number`. */
const pull = (number: number) =>
	`https://github.com/acme/widgets/pull/${number}`;

/** Why a session asks for their word. */
const WHY = "its machine takes an update tonight";

/** What a verb answered, as a refusal says it: nothing where it went. */
const refusal = (result: Awaited<ReturnType<typeof handle>>) =>
	result.ok ? "" : result.guidance;

aHomeEachCase("quest-undelivered-");

const place = aRootAndNodeEachCase("quest-undelivered-quests-", "und-");

/**
 * A node that says the machine kestrel is built from a commit whose
 * build holds the widgets' trunk as of `made`, reached as a worker
 * machine reaches its node.
 */
const kestrelHolds = (made: number, beside?: string) =>
	place.kestrelHolds(made, NOON, beside);

/**
 * A quest the person asked for, made and loaded in a session whose
 * rows are `shown` to them or not, with `changes` of its merged onto
 * main at `mergedAt`, numbered from 51. Its log holds a line of
 * theirs, after the words its start handed it, which a node doubts,
 * unless `wrote` says not. Each change is kept with what it `moves`,
 * where that is said.
 */
const quest = async (
	mergedAt: number,
	shown = true,
	changes = 1,
	wrote = true,
	moves?: "code",
) => {
	const { state, ctx, act, row, picks, startsAgain } = theirSession(
		place.root(),
		wrote ? ["You are started for calm water.", "make it so"] : [],
		shown,
	);
	succeeded(await act({ action: "create", title: "Calm Water" }));
	const id = state.questId ?? "";
	const kept = ownChangesBeside(stateDir("looks"));
	for (let number = 51; number < 51 + changes; number += 1) {
		keepStanding(kept, id, pull(number), {
			state: "merged",
			mergedAt,
			onTrunk: true,
			base: "main",
			readAt: NOON,
			...(moves ? { moves } : {}),
		});
	}
	// It says why unless told not to, which is what raises a row.
	const concludes = (reason: string | undefined = WHY) =>
		act({ action: "conclude", id, ...(reason ? { reason } : {}) });
	const retires = () =>
		act({ action: "retire", id, reason: "no longer wanted" });
	/**
	 * Keep that it proposed the widgets' change 70, last read on its
	 * host as `stood`: one read open holds the conclude beside the
	 * merge, since nothing here answers for its host.
	 */
	const proposed = (stood: "open" | "closed") =>
		keepStanding(kept, id, pull(70), { state: stood, readAt: NOON });
	/** Have its record say a cell asked for it, and not the person. */
	const becomesACells = () => {
		const readme = join(state.questDir ?? "", "README.md");
		const kept = readFileSync(readme, "utf8");
		writeFileSync(
			readme,
			/^asker: /mu.test(kept)
				? kept.replace(/^asker: .*$/mu, "asker: K7RNQD")
				: kept.replace(/^id: /mu, "asker: K7RNQD\nid: "),
		);
	};
	return {
		state,
		ctx,
		concludes,
		retires,
		proposed,
		becomesACells,
		row,
		picks,
		startsAgain,
	};
};

describe("concluding a hypha of theirs that merged a change, with nothing else open", () => {
	it("is refused to its session alone, naming the change and the machine, though it gives a reason", async () => {
		await kestrelHolds(NOON - 5 * MINUTE);
		const { state, concludes, row } = await quest(NOON - MINUTE);

		const held = refusal(await concludes());

		expect(held).toContain(
			"all that is open of it is 1 change merged and not yet on kestrel (widgets#51)",
		);
		expect(held).toContain(
			"No row is raised for the person and nothing is asked of them",
		);
		expect(held).toContain(
			"autolyse by the same call, which asks their machines afresh each time, once each change is on every machine named with it: that needs no word of theirs.",
		);
		expect(held, "it was told a reason would ask them").not.toContain("reason");
		expect(row(), "a row was raised over a merge").toBeUndefined();
		expect(state.questStatus).toBe("active");
	});

	it("is refused the same where it gives no reason", async () => {
		await kestrelHolds(NOON - 5 * MINUTE);
		const { state, concludes, row } = await quest(NOON - MINUTE);

		const held = refusal(await concludes(""));

		expect(held).toContain(
			"all that is open of it is 1 change merged and not yet on kestrel (widgets#51)",
		);
		expect(row(), "a row was raised over a merge").toBeUndefined();
		expect(state.questStatus).toBe("active");
	});

	it("names every change, past the count a row would stop at", async () => {
		await kestrelHolds(NOON - 5 * MINUTE);
		const { concludes } = await quest(NOON - MINUTE, true, 10);

		const held = refusal(await concludes());

		expect(held).toContain(
			"10 changes merged and not yet on kestrel (widgets#51, widgets#52, widgets#53, widgets#54, widgets#55, widgets#56, widgets#57, widgets#58, widgets#59, widgets#60)",
		);
	});

	it("is not taken by a yes they type in its window, which was asked nothing", async () => {
		await kestrelHolds(NOON - 5 * MINUTE);
		const { state, ctx, concludes } = await quest(NOON - MINUTE);
		(ctx as { hasUI: boolean }).hasUI = true;
		expect(await concludes()).toMatchObject({ ok: false });
		const typed = { text: "yes", at: Date.now() };

		answerWanted(ctx, true, typed, false);

		expect(await concludes()).toMatchObject({ ok: false });
		expect(state.questStatus).toBe("active");
	});

	it("autolyses on no word of theirs once their machine's build holds the merge", async () => {
		await kestrelHolds(NOON);
		const { state, concludes, row } = await quest(NOON - MINUTE);

		const sealed = succeeded(await concludes());

		expect(state.questStatus).toBe("concluded");
		expect(sealed.message).not.toContain("merged");
		expect(sealed.message).toContain("Reach is read on kestrel.");
		expect(row(), "a row was raised for a hypha delivered").toBeUndefined();
	});

	it("concludes naming the machine its merge could not be held against, where another's build holds it", async () => {
		await kestrelHolds(NOON, "tern");
		const { state, concludes, row } = await quest(NOON - MINUTE);

		const sealed = succeeded(await concludes());

		expect(state.questStatus).toBe("concluded");
		expect(sealed.message).toContain(
			"Reach is read on kestrel; not known on tern.",
		);
		expect(row(), "a row was raised for a machine left out").toBeUndefined();
	});

	it("concludes where no node answers, saying the merge is all that is known", async () => {
		const { state, concludes, row } = await quest(NOON - MINUTE);

		const sealed = succeeded(await concludes());

		expect(state.questStatus).toBe("concluded");
		expect(sealed.message).toContain(
			"Whether 1 change it merged is on a machine of the person's could not be read here",
		);
		expect(row(), "a row was raised nothing could close").toBeUndefined();
	});
});

// MJ1XJC, 17 December: with their laptop shut or every session there
// parked, a conclude went on, and a row of theirs was dropped, over a
// change to the harness nobody could say was live.
describe("concluding a hypha of theirs that merged a change to the harness, where no living session on their machine says its code", () => {
	it("is held as a merge not delivered is, with no row, saying the machine, the cause and the way on", async () => {
		await kestrelHolds(NOON);
		const { state, concludes, row } = await quest(
			NOON - MINUTE,
			true,
			1,
			true,
			"code",
		);

		const held = refusal(await concludes());

		expect(held, "it named no change as not known yet").toContain(
			"all that is open of it is 1 change merged and not known yet on kestrel (widgets#51)",
		);
		expect(held, "it said no cause, or no way on").toContain(
			"On kestrel no living session says the code it runs, so whether 1 change to the harness is live there is not known yet: ask again once a session runs there.",
		);
		expect(row(), "a row was raised over a merge").toBeUndefined();
		expect(state.questStatus, "it closed on a change not known live").toBe(
			"active",
		);
	});

	it("leaves a row they answered by keeping the hypha open", async () => {
		await kestrelHolds(NOON);
		const { state, concludes, proposed, row, picks } = await quest(
			NOON - MINUTE,
			true,
			1,
			true,
			"code",
		);
		proposed("open");
		await concludes();
		expect(picks("Keep It Open"), "the pick was taken").toBe(true);
		proposed("closed");

		const held = refusal(await concludes());

		expect(held, "the conclude went on").toContain("not known yet on kestrel");
		expect(state.questStatus, "it closed over their answer").toBe("active");
		proposed("open");
		expect(
			refusal(await concludes("it waits on a vendor")),
			"their answer was dropped with the row",
		).toContain("Keep It Open");
		expect(row(), "they were asked again inside the half day").toBeUndefined();
	});
});

describe("concluding a hypha of theirs with more open than its merge", () => {
	it("is held on a row where it gives a reason, which says both", async () => {
		await kestrelHolds(NOON - 5 * MINUTE);
		const { state, concludes, proposed, row } = await quest(NOON - MINUTE);
		proposed("open");

		const held = refusal(await concludes());

		expect(held).toContain("The autolyse is held on a row in their launcher");
		expect(row()?.asked).toContain(
			`with 1 change it proposed whose host gave no answer (widgets#70) and 1 change merged and not yet on kestrel (widgets#51); its session says: ${WHY}.`,
		);
		expect(state.questStatus).toBe("active");
	});
});

describe("a row that stands from before, over a hypha of theirs", () => {
	it("is lowered by a conclude that finds its merge alone still open", async () => {
		await kestrelHolds(NOON - 5 * MINUTE);
		const { state, concludes, proposed, row } = await quest(NOON - MINUTE);
		proposed("open");
		await concludes();
		expect(row(), "no row stood to be lowered").toBeDefined();
		proposed("closed");

		const held = refusal(await concludes());

		expect(held).toContain("all that is open of it is 1 change merged");
		expect(row(), "a row stood on over a merge").toBeUndefined();
		expect(state.questStatus).toBe("active");
	});

	it("is lowered the same where it held a retire", async () => {
		await kestrelHolds(NOON - 5 * MINUTE);
		const { retires, concludes, row } = await quest(NOON - MINUTE);
		await retires();
		expect(row(), "no row stood to be lowered").toBeDefined();

		const held = refusal(await concludes());

		expect(held).toContain("all that is open of it is 1 change merged");
		expect(row(), "a retire's row stood on over a merge").toBeUndefined();
	});

	it("stays answered where they kept the hypha open, and is not raised again inside the half day", async () => {
		await kestrelHolds(NOON - 5 * MINUTE);
		const { concludes, proposed, row, picks } = await quest(NOON - MINUTE);
		proposed("open");
		await concludes();
		expect(picks("Keep It Open"), "the pick was taken").toBe(true);
		proposed("closed");
		expect(refusal(await concludes())).toContain("all that is open of it is");
		proposed("open");

		const held = refusal(await concludes("it waits on a vendor"));

		expect(held).toContain("Keep It Open");
		expect(row(), "they were asked again inside the half day").toBeUndefined();
	});

	it("stays answered the same where they kept it open at a retire", async () => {
		await kestrelHolds(NOON - 5 * MINUTE);
		const { retires, concludes, row, picks } = await quest(NOON - MINUTE);
		await retires();
		expect(picks("Keep It Open"), "the pick was taken").toBe(true);
		expect(refusal(await concludes())).toContain("all that is open of it is");

		const held = refusal(await retires());

		expect(held).toContain("Keep It Open");
		expect(row(), "they were asked again inside the half day").toBeUndefined();
	});

	// Its session holds a line of theirs, so naming a cell frees nothing:
	// the cases after it are of a session they wrote nothing in.
	it("stands on where its record comes to name a cell, since they wrote in its session", async () => {
		const { state, concludes, proposed, becomesACells, row } = await quest(
			NOON - MINUTE,
		);
		proposed("open");
		await concludes();
		expect(row(), "no row stood to be lowered").toBeDefined();
		becomesACells();

		const held = await concludes();

		expect(held.ok, "it concluded on the session's word").toBe(false);
		expect(state.questStatus).not.toBe("concluded");
		expect(row(), "the row was lowered").toBeDefined();
	});

	it("is lowered by a retire that goes on since a cell asked for the hypha", async () => {
		const { state, retires, becomesACells, row } = await quest(
			NOON - MINUTE,
			true,
			1,
			false,
		);
		await retires();
		expect(row(), "no row stood to be lowered").toBeDefined();
		becomesACells();

		succeeded(await retires());

		expect(state.questStatus).toBe("retired");
		expect(row(), "a retire's row stood on").toBeUndefined();
	});

	it.each(["conclude", "retire"] as const)(
		"is raised by no later start of its session once a %s went on for a cell's hypha",
		async (verb) => {
			const asked = await quest(NOON - MINUTE, true, 1, false);
			if (verb === "conclude") asked.proposed("open");
			const ends = verb === "conclude" ? asked.concludes : asked.retires;
			await ends();
			asked.becomesACells();
			succeeded(await ends());

			const next = asked.startsAgain();

			expect(
				next.row(),
				"a start raised a row the seal lowered",
			).toBeUndefined();
		},
	);
});

describe("concluding a quest that merged a change, where nothing holds it", () => {
	it("concludes, saying what it merged that is not delivered", async () => {
		await kestrelHolds(NOON - 5 * MINUTE);
		const { state, concludes } = await quest(NOON - MINUTE, false);

		const sealed = succeeded(await concludes());

		expect(state.questStatus).toBe("concluded");
		expect(sealed.message).toContain(
			"It autolysed with 1 change merged and not yet on kestrel (widgets#51): merged, not delivered.",
		);
	});
});
