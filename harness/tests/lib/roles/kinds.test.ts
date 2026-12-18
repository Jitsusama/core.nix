/**
 * The kinds of work a session hands over as, and the role each folds
 * to: every kind lands on a role a machine's table may name.
 */

import { createHash } from "node:crypto";
import { describe, expect, it } from "vitest";
import {
	isWorkKind,
	isWorkRole,
	KIND_SAYS,
	KINDS_MEAN,
	roleOfKind,
	WORK_KINDS,
} from "../../../lib/roles/index.ts";

describe("the kinds a session hands work over as", () => {
	it("says the eight kinds in the order the declaration words them", () => {
		expect(WORK_KINDS, "the kinds").toEqual([
			"build",
			"study",
			"find",
			"lead",
			"chore",
			"report",
			"list",
			"watch",
		]);
	});

	it("folds each kind to its role, research to building and a chore to config", () => {
		const folded = WORK_KINDS.map((kind) => `${kind} to ${roleOfKind(kind)}`);

		expect(folded.join(", "), "each kind's role").toBe(
			"build to build, study to build, find to find, lead to lead, chore to config, report to report, list to list, watch to watch",
		);
		for (const kind of WORK_KINDS) {
			expect(isWorkRole(roleOfKind(kind)), `${kind} folds to a role`).toBe(
				true,
			);
		}
	});

	it("knows a kind from a role's own word, another word and no word", () => {
		const said = ["find", "config", "study", "watch", "", "toString", 7];

		expect(said.filter(isWorkKind), "the kinds among them").toEqual([
			"find",
			"study",
			"watch",
		]);
		expect(isWorkKind(undefined), "nothing said").toBe(false);
	});

	// The words are the ones a trial of starts measured, and a session
	// picks a kind by them: a change to any of them is a new measure's.
	it("says the kinds in the words that were measured, to the letter", () => {
		const said = createHash("sha256").update(KIND_SAYS).digest("hex");

		expect(said, "the hash of the words").toBe(
			"903a2aa0eb82608f3059713c159634bb0893108f420ef825690527fa25b6dca9",
		);
	});

	// A compaction's summary is asked the kind of its work in the words
	// a replay of real compactions measured, which are a start's own
	// less what it says of a new session.
	it("says what each kind means apart, in the words a start says them in", () => {
		const said = createHash("sha256").update(KINDS_MEAN).digest("hex");

		expect(said, "the hash of the words").toBe(
			"f05e96c5f6efe9b06ff31730365755cb54514721914661c7cf41cd1316e0875e",
		);
		expect(KIND_SAYS.endsWith(` ${KINDS_MEAN}`), "a start ends on them").toBe(
			true,
		);
		expect(KINDS_MEAN.startsWith("build: "), "they open on a kind").toBe(true);
	});

	it("words every kind where a caller picks one, each once", () => {
		for (const kind of WORK_KINDS) {
			expect(
				KIND_SAYS.split(` ${kind}: `).length - 1,
				`how often ${kind} is worded`,
			).toBe(1);
		}
	});
});
