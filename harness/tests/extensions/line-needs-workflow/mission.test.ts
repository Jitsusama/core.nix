/**
 * What a line is judged against: the mission of the session it was
 * typed to, read from its quest's README as the line arrives, and the
 * end of what the session last said.
 */

import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	lastSaid,
	missionOf,
	questOf,
} from "../../../extensions/line-needs-workflow/mission.ts";
import { BEFORE_CHARS } from "../../../lib/mesh/line-judge.ts";

const QUEST = "QEST-20261216-SKIFF1";

let root = "";
beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "line-needs-mission-"));
});
afterEach(() => {
	rmSync(root, { recursive: true, force: true });
});

/** Write the quest's README, its front matter as `front` gives it. */
function readme(front: string, body: string): void {
	mkdirSync(join(root, QUEST), { recursive: true });
	writeFileSync(
		join(root, QUEST, "README.md"),
		`---\n${front}\n---\n\n${body}`,
	);
}

const FRONT = `id: ${QUEST}\nkind: quest\nstatus: active\npriority: active`;
const BODY =
	"# Mend the Skiff's Rudder\n\n## 📋 Summary\n\nThe rudder sticks at full lock.\nFit a new pin.\n\n## 🧭 Journey\n\n- cut the pin\n";

describe("the quest a session has loaded", () => {
	const record = (text: string) =>
		writeFileSync(join(root, "session-a.json"), text);

	it("is the one its record names", () => {
		record(JSON.stringify({ quest: QUEST }));

		expect(questOf("session-a", root)).toEqual({ quest: QUEST });
	});

	it("is none where it has no record, or its record names none", () => {
		expect(questOf("session-a", root)).toEqual({});
		record(JSON.stringify({ focus: null }));
		expect(questOf("session-a", root)).toEqual({});
	});

	// Such a record may be a kept-home quest's: nothing says it is not.
	it.each([
		["is half written", '{"quest": "QEST-2026'],
		["is no record", '"QEST-20261216-SKIFF1"'],
	])("can't be told where its record %s", (_how, text) => {
		record(text);

		expect(questOf("session-a", root)).toBe("unreadable");
	});

	it("can't be told where its record is there and won't open", () => {
		mkdirSync(join(root, "session-a.json"));

		expect(questOf("session-a", root)).toBe("unreadable");
	});
});

describe("the mission of the session a line was typed to", () => {
	it("is its quest's title and summary", () => {
		readme(FRONT, BODY);

		expect(missionOf(QUEST, root, "a session in /srv")).toEqual({
			title: "Mend the Skiff's Rudder",
			summary: "The rudder sticks at full lock.\nFit a new pin.",
			home: false,
		});
	});

	it("is how the session names itself where it has no quest", () => {
		expect(missionOf(undefined, root, "a session in /srv")).toEqual({
			title: "a session in /srv",
			home: false,
		});
	});

	it("keeps home a quest whose README can't be read", () => {
		expect(missionOf(QUEST, root, "a session in /srv")).toEqual({
			title: QUEST,
			home: true,
		});
	});

	it("has no summary where the quest wrote none", () => {
		readme(FRONT, "# Mend the Skiff's Rudder\n\n## 🧭 Journey\n");

		expect(missionOf(QUEST, root, "x")).toEqual({
			title: "Mend the Skiff's Rudder",
			home: false,
		});
	});

	it("says a quest that keeps its documents home does", () => {
		readme(`${FRONT}\ndocuments: home`, BODY);

		expect(missionOf(QUEST, root, "x")).toMatchObject({ home: true });
	});
});

describe("what the session last said", () => {
	const said = (text: string) => ({
		type: "message",
		message: { role: "assistant", content: [{ type: "text", text }] },
	});
	const called = {
		type: "message",
		message: {
			role: "assistant",
			content: [{ type: "toolCall", name: "bash", arguments: {} }],
		},
	};
	const typed = {
		type: "message",
		message: { role: "user", content: "fit it" },
	};

	it("is the newest words it said, past turns that only called tools", () => {
		const branch = [
			said("Cut the pin."),
			typed,
			said("Shall I fit it?"),
			called,
		];

		expect(lastSaid(branch)).toBe("Shall I fit it?");
	});

	it("is the end of them where they run long", () => {
		const long = `${"a".repeat(BEFORE_CHARS)}Shall I fit it?`;

		const end = lastSaid([said(long)]);

		expect(end).toHaveLength(BEFORE_CHARS);
		expect(end).toMatch(/Shall I fit it\?$/);
	});

	it("is nothing where it has said nothing", () => {
		expect(lastSaid([typed, called, "not an entry", null])).toBeUndefined();
	});
});
