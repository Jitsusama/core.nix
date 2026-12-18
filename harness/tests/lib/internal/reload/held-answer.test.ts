import { describe, expect, it } from "vitest";
import { heldAnswerIn } from "../../../../lib/internal/reload/held-answer.ts";

const COMMAND = ["pi-carry", "arrive", "QEST-1", "--parked"];

const line = (record: Record<string, unknown>): string =>
	JSON.stringify({
		Ok: { HeldOwn: { id: "h1", command: COMMAND, ...record } },
	});

describe("what a node's record says of the hold a process runs in", () => {
	it("reads the command the hold starts with", () => {
		expect(heldAnswerIn(line({}))).toEqual({ ok: true, command: COMMAND });
	});

	it("reads the hold's own session where the node says one", () => {
		expect(heldAnswerIn(line({ own_session: "s-1" }))).toEqual({
			ok: true,
			command: COMMAND,
			ownSession: "s-1",
		});
		expect(heldAnswerIn(line({ own_session: 7 }))).toEqual({
			ok: true,
			command: COMMAND,
		});
	});

	it("takes the two machines as made alike only on the node's true", () => {
		expect(heldAnswerIn(line({ from_made_alike: true }))).toEqual({
			ok: true,
			command: COMMAND,
			madeAlike: true,
		});
		for (const other of [false, "true", 1, null, {}]) {
			expect(heldAnswerIn(line({ from_made_alike: other }))).toEqual({
				ok: true,
				command: COMMAND,
			});
		}
	});

	it("gives the node's refusal in its own words", () => {
		expect(heldAnswerIn(JSON.stringify({ Err: "holds no such hold" }))).toEqual(
			{ ok: false, why: "holds no such hold" },
		);
	});

	it("reads nothing from a line that is no record of a hold", () => {
		const unread = { ok: false, why: "its node answered what doesn't read" };
		for (const said of [
			"not json",
			JSON.stringify({ Ok: "Parked" }),
			JSON.stringify({ Ok: { HeldOwn: { command: "pi" } } }),
			JSON.stringify({ Ok: { HeldOwn: { command: ["pi", 3] } } }),
			JSON.stringify({ Err: 5 }),
			"null",
		]) {
			expect(heldAnswerIn(said)).toEqual(unread);
		}
	});
});
