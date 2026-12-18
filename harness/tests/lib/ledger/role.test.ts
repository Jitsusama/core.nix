import { describe, expect, it } from "vitest";
import { keptView } from "../../../lib/internal/session/rollover.ts";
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

/** The entry a session's move writes of the role it was started under. */
const kept = (data: unknown) => ({
	type: "custom",
	id: "kept",
	customType: "started-on-role",
	data,
});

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
			answer,
		);

		expect(roleStartedUnder(log)).toBeNull();
	});

	it("is the role the entry of its start names, where a kind of work was handed it and it named no model", () => {
		// Such a log opens on what its machine starts any session on, is
		// moved, and says the role in the entry its move writes.
		const log = lines(
			header(),
			changed("anthropic", "claude-opus-5-5"),
			changed("osprey", "kestrel-large"),
			kept({ role: "find", kind: "find", rank: 0 }),
			answer,
		);

		expect(roleStartedUnder(log)).toBe("find");
	});

	it("is the role of a kind this machine had no model for, which left the session where it started", () => {
		const log = lines(
			header(),
			changed("anthropic", "claude-opus-5-5"),
			kept({ role: "watch", kind: "watch", rank: -1 }),
			answer,
		);

		expect(roleStartedUnder(log)).toBe("watch");
	});

	it("is not yet said by a log started on a model that holds no answer yet, which may still say the entry", () => {
		const log = lines(header(), changed("anthropic", "claude-opus-5-5"));

		expect(roleStartedUnder(log)).toBeUndefined();
	});

	it("is none where the entry of a start comes after an answer, or names no role", () => {
		const started = [header(), changed("anthropic", "claude-opus-5-5")];

		expect(
			roleStartedUnder(
				lines(...started, answer, kept({ role: "find", kind: "find" })),
			),
		).toBeNull();
		for (const data of [
			{ role: "Find out", kind: "find" },
			{ role: 7, kind: "find" },
			{ kind: "find" },
			"find",
			null,
		]) {
			expect(
				roleStartedUnder(lines(...started, kept(data), answer)),
			).toBeNull();
		}
	});

	// A start on a role writes the entry too, saying no kind, and a
	// session taken up again on a role may write it after its answers: a
	// roll then carries it ahead of them, into a log started under none.
	it("is none where the entry says no kind, as one a start on a role writes", () => {
		const log = lines(
			header({ parentSession: "/logs/first.jsonl" }),
			changed("anthropic", "claude-opus-5-5"),
			kept({ role: "find", rank: 0 }),
			answer,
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

	it("is the role its history was started under, in the log a roll writes of it", () => {
		// The roll's own choice of what a fresh log keeps: the answers
		// before the compaction go, the model changes stay in their order.
		const branch = [
			changed("role", "find"),
			changed("anthropic", "claude-opus-5-5"),
			{ type: "message", id: "a1", message: { role: "assistant" } },
			{ type: "message", id: "a2", message: { role: "assistant" } },
			{ type: "compaction", id: "c1", firstKeptEntryId: "a2" },
		].map((entry, at, all) => ({
			...entry,
			parentId: all[at - 1]?.id ?? null,
		}));

		const rolled = keptView(branch, new Set())?.entries ?? [];

		expect(rolled.map((entry) => entry.id)).not.toContain("a1");
		expect(
			roleStartedUnder(
				lines(header({ parentSession: "/logs/first.jsonl" }), ...rolled),
			),
		).toBe("find");
	});

	it("is the role the entry of its start names, in the log a roll writes of it", () => {
		// A roll keeps every entry a load wrote that no load says to leave
		// behind, so the entry of the start goes with the model changes.
		const branch = [
			changed("anthropic", "claude-opus-5-5"),
			changed("osprey", "kestrel-large"),
			kept({ role: "find", kind: "find", rank: 0 }),
			{ type: "message", id: "a1", message: { role: "assistant" } },
			{ type: "message", id: "a2", message: { role: "assistant" } },
			{ type: "compaction", id: "c1", firstKeptEntryId: "a2" },
		].map((entry, at, all) => ({
			...entry,
			parentId: all[at - 1]?.id ?? null,
		}));

		const rolled = keptView(branch, new Set())?.entries ?? [];

		expect(rolled.map((entry) => entry.id)).not.toContain("a1");
		expect(
			roleStartedUnder(
				lines(header({ parentSession: "/logs/first.jsonl" }), ...rolled),
			),
		).toBe("find");
	});

	it("is a role this harness does not know, where the word is shaped as a name", () => {
		// Kept once, so a pass of an older harness must not say none of a
		// role named since.
		expect(roleStartedUnder(lines(changed("role", "triage-2")))).toBe(
			"triage-2",
		);
	});

	it("is none where the word after the provider is not shaped as a name", () => {
		for (const word of ["Find", "find out", "", "x".repeat(33), "9lives"]) {
			expect(roleStartedUnder(lines(changed("role", word)))).toBeNull();
		}
		expect(
			roleStartedUnder(lines({ type: "model_change", provider: "role" })),
		).toBeNull();
	});

	it("reads past an empty line", () => {
		const log = ["", "  ", ...lines(changed("role", "watch"))];

		expect(roleStartedUnder(log)).toBe("watch");
	});

	it("is not said where a line before it will not read, which may have been the start", () => {
		// The model change after a start on a role names a model: read
		// on, it would say none of a session started on one.
		for (const unread of ["{cut short", "[1]"]) {
			const log = [
				...lines(header()),
				unread,
				...lines(changed("anthropic", "claude-opus-5-5"), answer),
			];

			expect(roleStartedUnder(log)).toBeUndefined();
		}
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
