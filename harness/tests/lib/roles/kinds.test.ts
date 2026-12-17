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
		const folded = Object.fromEntries(
			WORK_KINDS.map((kind) => [kind, roleOfKind(kind)]),
		);

		expect(folded, "each kind's role").toEqual({
			build: "build",
			study: "build",
			find: "find",
			lead: "lead",
			chore: "config",
			report: "report",
			list: "list",
			watch: "watch",
		});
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

	it("words every kind where a caller picks one, each once", () => {
		for (const kind of WORK_KINDS) {
			expect(
				KIND_SAYS.split(` ${kind}: `).length - 1,
				`how often ${kind} is worded`,
			).toBe(1);
		}
	});
});
