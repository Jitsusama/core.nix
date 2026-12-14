import { describe, expect, it } from "vitest";
import { automatedText } from "../../../../lib/internal/automated.ts";
import {
	isPersonWords,
	personLastWroteAt,
	userTextOf,
} from "../../../../lib/internal/session/driven.ts";

const user = (content: unknown) => ({
	type: "message",
	message: { role: "user", content },
});

describe("userTextOf", () => {
	it("reads a user message's text, parts joined, and nothing else", () => {
		expect(userTextOf(user("hi"))).toBe("hi");
		expect(
			userTextOf(
				user([
					{ type: "text", text: "one" },
					{ type: "image", data: "…" },
					{ type: "text", text: "two" },
				]),
			),
		).toBe("one  two");
		expect(
			userTextOf({
				type: "message",
				message: { role: "assistant", content: "x" },
			}),
		).toBeUndefined();
		expect(
			userTextOf({ type: "custom_message", content: "hold" }),
		).toBeUndefined();
		expect(userTextOf("nonsense")).toBeUndefined();
	});
});

describe("isPersonWords", () => {
	it("counts what a person wrote, a lone dot included, and not what the harness said", () => {
		expect(isPersonWords(user("ship it")), "typed words").toBe(true);
		expect(isPersonWords(user(".")), "a lone dot").toBe(true);
		expect(
			isPersonWords(user(automatedText("background work", "j1 exited 0"))),
			"the harness's own turn",
		).toBe(false);
		expect(
			isPersonWords(
				user(
					"[Joel is asking from outside this window: answer first, in a line or two, then do what is asked.]\n\n[Automated message, no human input: the machine restarted, and this session was reopened.] Carry on.",
				),
			),
			"a program's line under the person's name",
		).toBe(false);
		expect(
			isPersonWords(
				user(
					"[Joel is asking from outside this window: answer first, in a line or two, then do what is asked.]\n\nwhat does the header mean?",
				),
			),
			"the person's own words from outside the window",
		).toBe(true);
		expect(
			isPersonWords({
				type: "custom_message",
				customType: "mesh",
				content: "hi",
			}),
			"a peer's message",
		).toBe(false);
	});
});

describe("personLastWroteAt", () => {
	const dated = (content: unknown, timestamp: unknown) => ({
		...user(content),
		timestamp,
	});
	const WROTE = "2026-12-11T09:30:00.000Z";

	it("is the date of the last line a person wrote, and nothing where none is dated", () => {
		const harness = automatedText("background work", "j1 exited 0");
		expect(
			personLastWroteAt([
				dated("first", "2026-12-11T08:00:00.000Z"),
				dated("second", WROTE),
				dated(harness, "2026-12-11T10:00:00.000Z"),
			]),
		).toBe(Date.parse(WROTE));
		expect(personLastWroteAt([dated(harness, WROTE)])).toBe(undefined);
		expect(personLastWroteAt([user("undated")]), "no date").toBe(undefined);
		expect(personLastWroteAt([dated("odd", "noon")]), "no date read").toBe(
			undefined,
		);
	});

	// An old log holds a peer's steer with no header over it, which reads
	// as a person's words and is none of the person's own.
	it("passes over a steer somebody else wrote, though no header says so", () => {
		const steer =
			"[ABC123 is asking from outside this window: answer first, in a line or two, then do what is asked.]\n\nwho holds the lock?";
		expect(
			personLastWroteAt([
				dated("mine", WROTE),
				dated(steer, "2026-12-11T11:00:00.000Z"),
			]),
		).toBe(Date.parse(WROTE));
	});

	it("reads a date as a count of milliseconds or a zoned time, and no other", () => {
		expect(personLastWroteAt([dated("x", Date.parse(WROTE))])).toBe(
			Date.parse(WROTE),
		);
		expect(
			personLastWroteAt([dated("x", "2026-12-11T09:30:00")]),
			"no zone",
		).toBe(undefined);
		expect(personLastWroteAt([dated("x", "0")]), "a bare count").toBe(
			undefined,
		);
		expect(personLastWroteAt([dated("x", Number.NaN)])).toBe(undefined);
	});
});
