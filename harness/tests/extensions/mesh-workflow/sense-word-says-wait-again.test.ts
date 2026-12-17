/**
 * A wait for word ends at the first word it hands over: its job is
 * done, and nothing wakes the cell for the next change of a unit until
 * it waits again. A cell that read the word as the sense still waking
 * it slept through the next reading (TU3UN7: a mail sense missed one).
 * So the word says the wait has ended and that the senses still stand,
 * as the time passing with no word already says, and the tool's own
 * words say a wait ends at its first word. A refused want's way on
 * still closes the word (sense-found-by-words.test.ts).
 */
import { describe, expect, it } from "vitest";
import { SENSE_SAYS } from "../../../extensions/mesh-workflow/tools/sense-words.ts";
import { until } from "../../support/until.ts";
import {
	cell,
	holding,
	QUIET,
	record,
	UNIT,
	useCells,
} from "./support/sense.ts";

useCells();

/** What the word of a wait closes on. */
const WAIT_AGAIN =
	"This wait has ended; its senses still stand: wait again with mesh_sense to be told of the next word.";

describe("a wait's word", () => {
	it("says the wait has ended and how to be told of the next", async () => {
		const one = cell({
			reads: [QUIET, QUIET],
			waits: [holding(record({ seq: 8 }))],
		});
		await one.call({ action: "want", said: UNIT });
		await one.call({ action: "wait", seconds: 600 });
		await until("the wait's word", () => one.finished.length > 0);

		const said = one.finished[0]?.summary ?? "";
		expect(said, "the word itself").toContain("checks=passing");
		expect(said.endsWith(`\n\n${WAIT_AGAIN}`), said).toBe(true);
	});

	it("says it before a refused want's way on, which closes the word", async () => {
		const one = cell({
			reads: [QUIET, QUIET],
			waits: [holding(record({ seq: 8, state: "refused" }))],
		});
		await one.call({ action: "want", said: UNIT });
		await one.call({ action: "wait", seconds: 600 });
		await until("the wait's word", () => one.finished.length > 0);

		const said = one.finished[0]?.summary ?? "";
		expect(
			said.endsWith(
				`\n\n${WAIT_AGAIN}\n\nA refused want may be watched all the same: action read says how.`,
			),
			said,
		).toBe(true);
	});
});

it("says in the tool's own words that a wait ends at its first word", () => {
	expect(SENSE_SAYS.description).toContain(
		"arrives as a message of its own and ends it, so a cell that wants the next word waits again.",
	);
});
