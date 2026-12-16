/**
 * A quest the person asked for does not conclude on a merge: what it
 * merged that is not on a machine they work at is open, and holds the
 * conclude for their word as anything open does.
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
 */

import { describe, expect, it } from "vitest";
import { stateDir } from "../../../../lib/internal/paths.ts";
import { ownChangesBeside } from "../../../../lib/mesh/looks/own-changes.ts";
import { keepStanding } from "../../../support/kept-changes.ts";
import { aHomeEachCase } from "../../support/held-rows.ts";
import { succeeded } from "../_helpers.ts";
import { aRootAndNodeEachCase } from "../support/kestrel-node.ts";
import { theirSession } from "../support/their-session.ts";

const NOON = Date.parse("2026-12-08T12:00:00Z");
const MINUTE = 60_000;
const PULL = "https://github.com/acme/widgets/pull/51";

/** Why a session asks for their word. */
const WHY = "its machine takes an update tonight";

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
 * rows are `shown` to them or not, with a change of its merged onto
 * main at `mergedAt`.
 */
const quest = async (mergedAt: number, shown = true) => {
	const { state, act, row } = theirSession(place.root(), ["make it so"], shown);
	succeeded(await act({ action: "create", title: "Calm Water" }));
	const id = state.questId ?? "";
	keepStanding(ownChangesBeside(stateDir("looks")), id, PULL, {
		state: "merged",
		mergedAt,
		onTrunk: true,
		base: "main",
		readAt: NOON,
	});
	// It says why, which is what raises its row.
	const concludes = () => act({ action: "conclude", id, reason: WHY });
	return { state, concludes, row };
};

describe("concluding a quest of theirs that merged a change", () => {
	it("is held where the change is not on their machine, named with the machine", async () => {
		await kestrelHolds(NOON - 5 * MINUTE);
		const { state, concludes, row } = await quest(NOON - MINUTE);

		const held = await concludes();

		expect(held).toMatchObject({ ok: false });
		expect(state.questStatus).toBe("active");
		expect(row()).toMatchObject({
			said: expect.stringContaining(
				"Held for your word: concluding the quest Calm Water, with 1 change merged and not yet on kestrel (widgets#51); its ses",
			),
		});
	});

	it("concludes on no word of theirs once their machine's build holds the merge", async () => {
		await kestrelHolds(NOON);
		const { state, concludes, row } = await quest(NOON - MINUTE);

		const sealed = succeeded(await concludes());

		expect(state.questStatus).toBe("concluded");
		expect(sealed.message).not.toContain("merged");
		expect(sealed.message).toContain("Reach is read on kestrel.");
		expect(row(), "a row was raised for a quest delivered").toBeUndefined();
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

describe("concluding a quest that merged a change, where nothing holds it", () => {
	it("concludes, saying what it merged that is not delivered", async () => {
		await kestrelHolds(NOON - 5 * MINUTE);
		const { state, concludes } = await quest(NOON - MINUTE, false);

		const sealed = succeeded(await concludes());

		expect(state.questStatus).toBe("concluded");
		expect(sealed.message).toContain(
			"It concluded with 1 change merged and not yet on kestrel (widgets#51): merged, not delivered.",
		);
	});
});
