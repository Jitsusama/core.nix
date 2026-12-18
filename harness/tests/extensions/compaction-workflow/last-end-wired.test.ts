/**
 * The compaction workflow marks each request where the one before
 * ended ahead of keeping and warming it, so the summary written from
 * the kept request, and a warm, send it as it went; and it has a
 * request taken back from disk at a restart say where it ended, the
 * one kept for warming as the one kept for a summary.
 */

import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { describe, expect, it, vi } from "vitest";

const registerLastEnd = vi.fn();
const lastEndOfKept = vi.fn();
vi.mock("../../../extensions/compaction-workflow/last-end.ts", () => ({
	registerLastEnd,
	lastEndOfKept,
}));

const keeping = vi.fn();
vi.mock(
	"../../../extensions/compaction-workflow/conversation.ts",
	async (original) => {
		const real =
			await original<
				typeof import("../../../extensions/compaction-workflow/conversation.ts")
			>();
		return {
			...real,
			conversationProvider: (
				...given: Parameters<typeof real.conversationProvider>
			) => {
				keeping(given[1]);
				return real.conversationProvider(...given);
			},
		};
	},
);

const warmingWith = vi.fn();
vi.mock(
	"../../../extensions/compaction-workflow/warming.ts",
	async (original) => {
		const real =
			await original<
				typeof import("../../../extensions/compaction-workflow/warming.ts")
			>();
		return {
			...real,
			registerWarming: (...given: Parameters<typeof real.registerWarming>) => {
				warmingWith(given[1]);
				return real.registerWarming(...given);
			},
		};
	},
);

const { default: compactionWorkflow } = await import(
	"../../../extensions/compaction-workflow/index.ts"
);

/** A pi that takes what the workflow registers and does nothing. */
function quietPi(): ExtensionAPI {
	return {
		events: { on: () => () => {}, emit: () => {} },
		on: () => {},
		appendEntry: () => {},
		registerCommand: () => {},
		sendMessage: () => {},
		sendUserMessage: () => {},
	} as unknown as ExtensionAPI;
}

describe("the compaction workflow", () => {
	it("has a request taken back at a restart say where it ended", () => {
		compactionWorkflow(quietPi());

		expect(keeping).toHaveBeenLastCalledWith({ taken: lastEndOfKept });
	});

	it("has the request a park kept for warming say where it ended too", () => {
		compactionWorkflow(quietPi());

		expect(warmingWith).toHaveBeenLastCalledWith(
			expect.objectContaining({ taken: lastEndOfKept }),
		);
	});

	it("marks the last request's end before any request is kept or warmed", () => {
		const heard: string[] = [];
		const pi = {
			events: { on: () => () => {}, emit: () => {} },
			on: (name: string) => heard.push(name),
			appendEntry: () => {},
			registerCommand: () => {},
			sendMessage: () => {},
			sendUserMessage: () => {},
		};
		let requestsHeardBefore: string[] | undefined;
		registerLastEnd.mockImplementation(() => {
			requestsHeardBefore = heard.filter(
				(name) => name === "before_provider_request",
			);
		});

		compactionWorkflow(pi as unknown as ExtensionAPI);

		expect(registerLastEnd).toHaveBeenCalledWith(pi);
		expect(requestsHeardBefore, "the thinking trim's alone").toEqual([
			"before_provider_request",
		]);
		expect(
			heard.filter((name) => name === "before_provider_request").length,
			"the keeping and the warming after it",
		).toBeGreaterThan(1);
	});
});
