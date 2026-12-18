/**
 * A steer of words that says `"no_turn": true` asks no turn: it is
 * read as the machine's, whomever its file claims, marked so the
 * session hands the words over with no turn, and it wakes no parked
 * peer. Only as true, and only on words with no act; a harness from
 * before the field reads the words as a talk.
 */
import { describe, expect, it } from "vitest";
import { steerWakes, wakingSteers } from "../../../lib/mesh/parked.ts";
import { isPersonsTalk, steerFrom } from "../../../lib/mesh/steer.ts";
import { heldAfter } from "../../../lib/mesh/steer-held.ts";
import { asksVouch } from "../../../lib/mesh/steer-vouch.ts";

const AT = "2026-12-18T06:40:00.000Z";
const WORD = "The person put this off; it stands in his Later.";

/** A steer as `said`, read as the inbox reads a file. */
const read = (said: Record<string, unknown>) =>
	steerFrom(JSON.stringify({ at: AT, ...said }), "f");

describe("a steer of words that says no_turn", () => {
	it("is read as the machine's words, marked as asking no turn", () => {
		expect(read({ text: WORD, from: "machine", no_turn: true })).toEqual({
			text: WORD,
			at: AT,
			from: "machine",
			noTurn: true,
			file: "f",
		});
	});

	it("keeps the talk it opens, where its writer gave an id", () => {
		const steer = read({
			text: WORD,
			from: "machine",
			id: "t1",
			no_turn: true,
		});

		expect(steer?.id).toBe("t1");
		expect(steer?.noTurn, "marked as asking no turn").toBe(true);
	});

	it("is the machine's though its file claims the person or nobody", () => {
		for (const from of ["joel", "person", undefined]) {
			const steer = read({ text: WORD, from, no_turn: true });
			expect(steer?.from, `signed by ${from}`).toBe("machine");
			expect(steer?.noTurn, `signed by ${from}`).toBe(true);
			expect(
				steer !== undefined && isPersonsTalk(steer),
				`signed by ${from}: a talk of the person's`,
			).toBe(false);
			expect(
				steer !== undefined && asksVouch(steer),
				`signed by ${from}: asked of the node as his`,
			).toBe(false);
		}
	});

	it("stays a cell's where a cell signed it, and still asks no turn", () => {
		const steer = read({ text: WORD, from: "85PKB2", no_turn: true });

		expect(steer?.from).toBe("85PKB2");
		expect(steer?.noTurn, "marked as asking no turn").toBe(true);
	});

	it("is said only as true", () => {
		for (const said of [false, "true", 1, null]) {
			const steer = read({ text: WORD, from: "joel", no_turn: said });
			expect(steer?.noTurn, `no_turn ${String(said)}`).toBeUndefined();
			expect(steer?.from, `no_turn ${String(said)}`).toBe("joel");
		}
	});

	it("is said only by words: an act beside it is taken as it was", () => {
		const close = read({ act: "close", from: "joel", no_turn: true });
		expect(close?.act, "the person's close").toBe("close");
		expect(close?.from, "the person's close").toBe("joel");
		expect(close?.noTurn, "the person's close").toBeUndefined();

		const resume = read({
			act: "resume",
			text: WORD,
			from: "joel",
			no_turn: true,
		});
		expect(resume?.act, "a resume with words").toBe("resume");
		expect(resume?.noTurn, "a resume with words").toBeUndefined();
	});

	it("is no steer with no words, since it brings nothing", () => {
		expect(read({ from: "machine", no_turn: true })).toBeUndefined();
	});

	it("wakes no parked peer, held or not", () => {
		const steer = read({ text: WORD, from: "machine", no_turn: true });
		if (steer === undefined) throw new Error("read as no steer");

		expect(steerWakes(steer), "a peer nobody holds").toBe(false);
		expect(steerWakes(steer, true), "a peer its person holds").toBe(false);
		expect(wakingSteers([steer], undefined), "among what waits").toEqual([]);
	});

	it("lifts no hold, a cell's or the person's", () => {
		const steer = read({ text: WORD, from: "machine", no_turn: true });
		if (steer === undefined) throw new Error("read as no steer");

		expect(heldAfter(steer, "cell")).toBe("cell");
		expect(heldAfter(steer, "person")).toBe("person");
		expect(
			heldAfter(read({ text: WORD, from: "machine" }) ?? {}, "cell"),
		).toBeUndefined();
	});

	// Pins: what stood before, and stands beside it.
	it("leaves the machine's words without it waking a parked peer", () => {
		const steer = read({ text: WORD, from: "machine" });
		if (steer === undefined) throw new Error("read as no steer");

		expect(steer.noTurn).toBeUndefined();
		expect(steerWakes(steer), "a talk wakes it").toBe(true);
	});
});
