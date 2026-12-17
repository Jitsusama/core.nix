/**
 * The compaction workflow cuts each request's standing text before
 * the session's folder, after the thinking is trimmed and the last
 * end marked, so its marker takes only the room those left.
 */

import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { describe, expect, it } from "vitest";
import { registerAsItGoes } from "../../../extensions/compaction-workflow/as-it-goes.ts";

const MARK = { type: "ephemeral", ttl: "1h" };
const STANDING =
	"Every session's words.\n\n<cwd>\n/work/kestrel\n</cwd>\n\nMore.";

type Handler = (event: unknown, ctx: unknown) => unknown;

/** What the workflow's three changes register for a request, in order. */
function requestHandlers(): Handler[] {
	const heard: Handler[] = [];
	const pi = {
		on: (name: string, fn: Handler) => {
			if (name === "before_provider_request") heard.push(fn);
		},
	} as unknown as ExtensionAPI;
	registerAsItGoes(pi);
	return heard;
}

const ctx = {
	sessionManager: { getSessionId: () => "s1" },
	model: { api: "anthropic-messages" },
};

const request = (system: unknown) => ({
	model: "m",
	system,
	messages: [{ role: "user", content: [{ type: "text", text: "go" }] }],
});

describe("a request as it goes", () => {
	it("has its standing text cut before the folder, last of the three changes", () => {
		const marked = [{ type: "text", text: STANDING, cache_control: MARK }];

		const made = requestHandlers().map(
			(fn) => fn({ payload: request(marked) }, ctx) as { system: unknown[] },
		);

		expect(made.length).toBeGreaterThan(1);
		expect(made.slice(0, -1)).toEqual(made.slice(0, -1).map(() => undefined));
		expect(made.at(-1)?.system).toEqual([
			{
				type: "text",
				text: "Every session's words.",
				cache_control: MARK,
			},
			{
				type: "text",
				text: "\n\n<cwd>\n/work/kestrel\n</cwd>\n\nMore.",
				cache_control: MARK,
			},
		]);
	});

	it("goes as it is where its standing text is a string", () => {
		expect(
			requestHandlers().map((fn) => fn({ payload: request(STANDING) }, ctx)),
		).toEqual(requestHandlers().map(() => undefined));
	});
});
