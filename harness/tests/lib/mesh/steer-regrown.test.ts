/**
 * A node's word that it regrew a session is read as words the machine
 * said, marked so whoever holds the session's own word of what was cut
 * off can say the two as one. It is no act: a harness from before this
 * reads the words alone.
 */
import { describe, expect, it } from "vitest";
import { steerFrom } from "../../../lib/mesh/steer.ts";

const AT = "2026-12-16T20:41:56.000Z";
const WORD = "This machine's node regrew you at 20:41:56Z.";

/** A steer as `said`, read as the inbox reads a file. */
const read = (said: Record<string, unknown>) =>
	steerFrom(JSON.stringify({ at: AT, ...said }), "f");

describe("a node's word that it regrew a session", () => {
	it("is read as the machine's words, marked as of a regrow", () => {
		expect(
			read({
				act: "regrown",
				text: WORD,
				from: "machine",
				by: "kestrel",
				now: "c406b6a3",
				other: "b29e6226",
			}),
		).toEqual({
			text: WORD,
			at: AT,
			from: "machine",
			by: "kestrel",
			regrown: true,
			file: "f",
		});
	});

	it("is marked for nobody but the machine", () => {
		for (const from of ["85PKB2", "joel", undefined]) {
			const steer = read({ act: "regrown", text: WORD, from });
			expect(steer?.text, `words signed by ${from}`).toBe(WORD);
			expect(steer?.regrown, `a regrow signed by ${from}`).toBeUndefined();
		}
	});

	it("is no steer with no words, since it asks nothing", () => {
		expect(read({ act: "regrown", from: "machine" })).toBeUndefined();
	});

	it("marks no other of the machine's words", () => {
		const steer = read({ text: WORD, from: "machine" });
		expect(steer?.regrown, "plain words").toBeUndefined();
	});
});
