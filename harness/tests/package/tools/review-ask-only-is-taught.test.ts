/**
 * That `only` names who a round asks, and `who` leaves nobody out, is
 * said wherever a session reads how to ask a round.
 *
 * Twice a session meant a round of two reviewers, named them in `who`
 * with nothing to change and paid for the four its roster had: `who`'s
 * words said it overrides the roster, and nothing said it leaves nobody
 * out. The refusals are driven where they are made
 * (`tests/core/review/ask/asks-only-whom-it-names.test.ts` and
 * `tests/extensions/review-integration/rounds/round-asks-only-whom-it-names.test.ts`);
 * the tool's words and the guide are read by a session, not by a run of
 * the changed tests, so they are held here, where every gate runs them.
 */

import { readFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { askFunctions } from "../../extensions/review-integration/rounds/ask-source.ts";

const ROOT = join(import.meta.dirname, "..", "..", "..");

/** A file's words on one line, as a session reads them. */
const said = (path: string) =>
	readFileSync(join(ROOT, path), "utf8").replace(/\s+/g, " ");

const TOOL = said("extensions/review-integration/tools/ask-tool.ts");
const GUIDE = said("skills/review-guide/SKILL.md");

describe("that only names who a round asks", () => {
	it.each([
		[
			"the tool's description",
			"A council asks every reviewer its roster has unless only names the ones to ask.",
		],
		[
			"only's description",
			"For council and start: the ids of the roster's reviewers this round asks, leaving out the rest,",
		],
		[
			"who's description",
			"It changes settings and leaves nobody out, so an entry that sets nothing is refused: only names who is asked.",
		],
	])("is said in %s", (_where, sentence) => {
		expect(TOOL).toContain(sentence);
	});

	it.each([
		[
			"what only does",
			"`only` names the roster's reviewers one council or one start asks, and leaves out the rest:",
		],
		[
			"that who leaves nobody out",
			"`who` changes how a participant is asked, never whether, so an entry that sets nothing, as an empty object does, is refused and not passed over",
		],
		["a call to copy", "`review_ask council only:[id,id]`"],
	])("is said in the guide: %s", (_what, sentence) => {
		expect(GUIDE).toContain(sentence);
	});

	it("is refused on an action that reads none before a change is bound", () => {
		const call = askFunctions().get("runAsk") ?? "";
		const refused = call.indexOf("onlyRefused(action, params.only)");

		expect(refused, "runAsk no longer asks onlyRefused").toBeGreaterThan(-1);
		expect(refused).toBeLessThan(call.indexOf("await boundFor("));
	});
});
