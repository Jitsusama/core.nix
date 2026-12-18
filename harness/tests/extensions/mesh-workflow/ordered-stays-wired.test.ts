/**
 * A carry ordered of a session whose start said it stays, through a
 * whole session: the word reaches what holds the carry only through
 * the presence the session's state reads as it looks (peer/state.ts).
 * With it dropped there, every part still passes on its own, and the
 * session goes wherever its machine's node sends it.
 */

import { afterEach, describe, expect, it } from "vitest";
import { thisMachine } from "../../../lib/internal/machine/machine.ts";
import { sayStaysGiven } from "../../../lib/mesh/presence-stays.ts";
import { until } from "../../support/until.ts";
import { ownPresence, session } from "./support/mesh.ts";
import {
	refusedFor as refusedOff,
	viewedAndSeated as seated,
	viewedGone,
} from "./support/viewed.ts";

const QUEST = "QEST-20261218-STAYS1";

const WHY = "it asks root of the cloud machines by a key kept here";

const refusedFor = () => refusedOff(QUEST);

afterEach(() => viewedGone(QUEST));

/**
 * The session no window views, its seed having said it stays, and
 * what steers a carry to it as `by` would.
 */
async function stayingAndSeated() {
	const { told, steered, window, emit } = await seated(QUEST);
	window.open = false;
	sayStaysGiven({ emit }, session, { why: WHY, by: "5GV2AH" });
	// Said once the machine has answered who else stays here.
	await until(
		"its presence to say the word",
		() => ownPresence()?.stays?.why === WHY,
	);
	return {
		told,
		steered: (by: string) =>
			steered({
				act: "ordered-carry",
				why: "this machine sends its idle sessions away",
				by,
				from: by,
			}),
	};
}

// Given 30 s, so one that hangs says so soon: a session first looks at
// its inbox three seconds after it starts, as it does for a person.
describe("an ordered carry of a session whose start said it stays", () => {
	it("is refused where this machine's node chose it, saying who gave the word and why", async () => {
		const one = await stayingAndSeated();

		one.steered(`node@${thisMachine()}`);

		await until(
			"its carry to be refused",
			() => refusedFor() !== undefined,
			10_000,
		);
		expect(refusedFor()).toContain(
			`its start said it stays on this machine, and 5GV2AH gave the word, and why: ${WHY}`,
		);
	}, 30_000);

	it("is held by no such word where the session asked it of itself", async () => {
		const one = await stayingAndSeated();

		one.steered("7M6JKG");

		await until(
			"its carry to go or its refusal to be written",
			() =>
				one.told.some((text) => text.includes("Carried to")) ||
				refusedFor() !== undefined,
			10_000,
		);
		expect(refusedFor() ?? "").not.toContain("its start said it stays");
		expect(one.told.join("\n")).not.toContain("its start said it stays");
	}, 30_000);
});
