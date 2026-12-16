/**
 * The made-up log kept for every reader of a lean record
 * (`contract/`), and the lines kept beside it as what the record's
 * reader says of it: held here to be one and the same, so the other
 * program that reads those lines is held to what this one writes.
 */

import { readFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { following, pageLine } from "../../../../lib/internal/logs/record.ts";

const CONTRACT = join(import.meta.dirname, "contract");

/** What the portal asks for first: a record's newest entries, lean. */
const NEWEST = { last: 300, lean: true } as const;

/** Each line the program prints of the kept log, asked for `window`. */
function printed(window: typeof NEWEST): string[] {
	const lines: unknown[] = [pageLine(window)];
	const record = following(
		() => join(CONTRACT, "session.jsonl"),
		undefined,
		{},
		window,
	);
	while (record.more((line) => lines.push(line)));
	return lines.map((line) => JSON.stringify(line));
}

describe("the made-up log kept for a lean record's readers", () => {
	it("is said lean, line for line, as the lines kept beside it", () => {
		const kept = readFileSync(join(CONTRACT, "lean.jsonl"), "utf8");

		expect(printed(NEWEST)).toEqual(kept.trimEnd().split("\n"));
	});

	it("holds an entry of each kind a lean record tells apart", () => {
		const log = readFileSync(join(CONTRACT, "session.jsonl"), "utf8");
		const kinds = new Set(
			log
				.trimEnd()
				.split("\n")
				.map((line): string => {
					const entry = JSON.parse(line);
					return entry.type === "message"
						? `message ${entry.message.role}`
						: entry.type;
				}),
		);

		expect([...kinds].sort()).toEqual([
			"compaction",
			"custom",
			"custom_message",
			"message assistant",
			"message bashExecution",
			"message toolResult",
			"message user",
			"model_change",
			"session",
			"session_info",
			"thinking_level_change",
		]);
	});
});
