import { createEventBus } from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { HomeReadRefused } from "../../../lib/core/web/at-home.ts";

/**
 * web_read hands each read the way to the person's own machine, never
 * a strict session's, and says a refusal from there in its own words.
 */

const reads = vi.hoisted(() => ({ readPage: vi.fn() }));
const home = vi.hoisted(() => ({ asks: async () => undefined }));

vi.mock("../../../lib/core/web/reader.ts", () => ({
	AuthSetupNeeded: class AuthSetupNeeded extends Error {},
	cleanupSessionBundles: vi.fn(),
	readPage: reads.readPage,
	reapAbandonedBundles: vi.fn(),
}));
vi.mock("../../../lib/core/web/search.ts", () => ({ webSearch: vi.fn() }));
vi.mock("../../../lib/core/web/cookies/index.ts", () => ({
	hasCachedKey: () => false,
	KeyringSetupNeeded: class KeyringSetupNeeded extends Error {},
	StaleKeyError: class StaleKeyError extends Error {},
	setupChromeKey: vi.fn(),
}));
vi.mock("../../../lib/internal/web/tokens.ts", () => ({
	lending: () => ({
		tokenFor: async () => undefined,
		said: async (answer: string) => answer,
	}),
	tokenRules: async () => ({ rules: [] }),
}));
vi.mock("../../../lib/internal/web/home.ts", async (original) => ({
	...(await original<typeof import("../../../lib/internal/web/home.ts")>()),
	homeRoad: () => ({ home: async () => "kestrel", acts: home.asks }),
}));

const { default: webSearchIntegration } = await import(
	"../../../extensions/web-search-integration/index.ts"
);

type Answer = {
	content: { type: string; text: string }[];
	details?: Record<string, unknown>;
	isError?: boolean;
};

/** web_read as registered, read once. */
async function read(): Promise<Answer | undefined> {
	let execute: ((...args: unknown[]) => Promise<Answer>) | undefined;
	const pi = {
		events: createEventBus(),
		registerTool(tool: { name: string; execute: typeof execute }) {
			if (tool.name === "web_read") execute = tool.execute;
		},
		registerCommand() {},
		on() {},
	};
	webSearchIntegration(pi as never);
	return await execute?.(
		"call",
		{ url: "https://pages.example/a" },
		new AbortController().signal,
		undefined,
		{
			sessionManager: { getSessionId: () => `test-${process.pid}` },
			mode: "interactive",
		},
	);
}

const PAGE = {
	title: "A page",
	url: "https://pages.example/a",
	excerpt: "",
	dir: "/tmp/pi-web-read/abc",
	domPath: "/tmp/pi-web-read/abc/dom.html",
	screenshotPaths: [],
	truncated: false,
};

describe("a read web_read makes", () => {
	beforeEach(() => {
		reads.readPage.mockReset();
		reads.readPage.mockResolvedValue(PAGE);
		vi.stubEnv("PI_SANDBOX", "");
	});
	afterEach(() => vi.unstubAllEnvs());

	it("is handed the way to the person's own machine", async () => {
		await read();

		expect(reads.readPage.mock.calls[0]?.[4]).toBeTypeOf("function");
	});

	it("is handed none in a strict session, the kind that reads a stranger's text", async () => {
		vi.stubEnv("PI_SANDBOX", "strict");

		await read();

		expect(reads.readPage.mock.calls[0]?.[4]).toBeUndefined();
	});

	it("says a refusal from there in its words, as an error that names its kind", async () => {
		reads.readPage.mockRejectedValue(
			new HomeReadRefused("unlisted", "not on the list"),
		);

		const answer = await read();

		expect(answer?.content[0]?.text).toBe("not on the list");
		expect(answer?.isError, "said as an error").toBe(true);
		expect(answer?.details).toEqual({ error: true, homeRead: "unlisted" });
	});
});
