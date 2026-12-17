import { describe, expect, it } from "vitest";
import { roleStartedUnder } from "../../../lib/ledger/index.ts";

const header = (over: Record<string, unknown> = {}) => ({
	type: "session",
	id: "s",
	timestamp: "2026-12-17T09:00:00.000Z",
	cwd: "/work",
	...over,
});

const changed = (provider: string, modelId: string) => ({
	type: "model_change",
	id: `${provider}-${modelId}`,
	provider,
	modelId,
});

const answer = { type: "message", id: "a1", message: { role: "assistant" } };

/** A log's lines, an entry a line. */
const lines = (...entries: unknown[]) =>
	entries.map((entry) => JSON.stringify(entry));

describe("the role a log says its session was started under", () => {
	it("is the role its first model change names", () => {
		const log = lines(
			header(),
			changed("role", "find"),
			changed("anthropic", "claude-opus-5-5"),
			answer,
		);

		expect(roleStartedUnder(log)).toBe("find");
	});

	it("is none where the session was started on a model by name, though it named a role later", () => {
		const log = lines(
			header(),
			changed("anthropic", "claude-opus-5-5"),
			changed("role", "find"),
		);

		expect(roleStartedUnder(log)).toBeNull();
	});

	it("is none where an answer comes before any model change", () => {
		const log = lines(header(), answer, changed("role", "find"));

		expect(roleStartedUnder(log)).toBeNull();
	});

	it("is not yet said by a log that holds neither a model change nor an answer", () => {
		const log = lines(header(), {
			type: "message",
			id: "u1",
			message: { role: "user" },
		});

		expect(roleStartedUnder(log)).toBeUndefined();
		expect(roleStartedUnder([])).toBeUndefined();
	});

	it("is the role its history was started under, in a log that continues another's", () => {
		// A rolled log and a fork open with the entries of the log they
		// continue, so the copy says that log's role, whatever the copy
		// itself was started on afterwards.
		const log = lines(
			header({ parentSession: "/logs/first.jsonl" }),
			changed("role", "find"),
			changed("anthropic", "claude-opus-5-5"),
			answer,
			changed("role", "build"),
		);

		expect(roleStartedUnder(log)).toBe("find");
	});

	it("is none where the word after the provider is not shaped as a name", () => {
		for (const word of ["Find", "find out", "", "x".repeat(33), "9lives"]) {
			expect(roleStartedUnder(lines(changed("role", word)))).toBeNull();
		}
		expect(
			roleStartedUnder(lines({ type: "model_change", provider: "role" })),
		).toBeNull();
	});

	it("reads past a line that is no entry", () => {
		const log = ["", "{cut short", "[1]", ...lines(changed("role", "watch"))];

		expect(roleStartedUnder(log)).toBe("watch");
	});

	it("reads no further than the line that says it", () => {
		let read = 0;
		function* counted() {
			for (const line of lines(header(), changed("role", "list"), answer)) {
				read += 1;
				yield line;
			}
		}

		expect(roleStartedUnder(counted())).toBe("list");
		expect(read).toBe(2);
	});
});
