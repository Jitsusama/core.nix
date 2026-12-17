/**
 * An ask of the person's that holds a carry, through a whole session:
 * what the session waits on reaches what holds the carry only through
 * the wants its state heard on the bus and hands its ordering
 * (peer/state.ts). With that dropped there, every part still passes on
 * its own.
 */

import { afterEach, describe, expect, it } from "vitest";
import { SESSION_WANTS } from "../../../lib/internal/session/wants.ts";
import { until } from "../../support/until.ts";
import {
	refusedFor as refusedOff,
	viewedAndSeated as seated,
	viewedGone,
} from "./support/viewed.ts";

const QUEST = "QEST-20261217-A5K3D0";

/** What the session refuses a carry for while a guard's row stands on it. */
const ASKED =
	"skiff would not ask again what this session waits on the person for (an approval), so the carry goes once the person has answered";

const refusedFor = () => refusedOff(QUEST);

afterEach(() => viewedGone(QUEST));

// Given 30 s, so one that hangs says so soon: a session first looks at
// its inbox three seconds after it starts, as it does for a person.
describe("an ordered carry of a session that waits on its person", () => {
	it("is refused for the row a guard laid, though the session asked it of itself", async () => {
		const one = await seated(QUEST);
		one.emit(SESSION_WANTS, {
			kind: "approval",
			since: "2026-12-17T09:00:00.000Z",
			said: "Held for your word: merge the change",
			ask: {
				choices: [
					{ value: "yes:0a1b2c3d4e5f", label: "Merge it" },
					{ value: "leave:0a1b2c3d4e5f", label: "Leave it" },
				],
			},
		});

		// Its own asking, which no window holds.
		one.steered({
			act: "ordered-carry",
			why: "its hypha moves",
			by: "7M6JKG",
			from: "7M6JKG",
		});

		await until(
			"its carry to be refused",
			() => refusedFor() !== undefined,
			10_000,
		);
		expect(refusedFor()).toContain(ASKED);
	}, 30_000);

	it("is held by no ask once the person has answered it", async () => {
		const one = await seated(QUEST);
		one.emit(SESSION_WANTS, {
			kind: "approval",
			since: "2026-12-17T09:00:00.000Z",
			said: "Held for your word: merge the change",
			ask: { choices: [{ value: "yes:0a1b2c3d4e5f", label: "Merge it" }] },
		});
		one.emit(SESSION_WANTS, { kind: "approval", said: null });

		one.steered({
			act: "ordered-carry",
			why: "its hypha moves",
			by: "7M6JKG",
			from: "7M6JKG",
		});

		// Its screen is told of a refusal before the refusal is written,
		// so the file is waited for, and both are read.
		await until(
			"its carry to go or its refusal to be written",
			() =>
				one.told.some((text) => text.includes("Carried to")) ||
				refusedFor() !== undefined,
			10_000,
		);
		expect(refusedFor() ?? "").not.toContain("would not ask again");
		expect(one.told.join("\n")).not.toContain("would not ask again");
	}, 30_000);
});
