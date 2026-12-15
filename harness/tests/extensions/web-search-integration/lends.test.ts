import { createEventBus } from "@earendil-works/pi-coding-agent";
import { beforeEach, describe, expect, it, vi } from "vitest";

/**
 * web_read lends each read its token: what the lending asks reaches
 * the reader, what went unsent is said under every answer the tool
 * gives, a page or why none, and a section that can't be taken is
 * told to the window as a session starts.
 */

const reads = vi.hoisted(() => ({ readPage: vi.fn() }));
const lent = vi.hoisted(() => ({
	tokenFor: async () => undefined,
	rules: { rules: [] } as { rules: never[]; warning?: string },
}));

vi.mock("../../../lib/core/web/reader.ts", () => ({
	AuthSetupNeeded: class AuthSetupNeeded extends Error {},
	cleanupSessionBundles: vi.fn(),
	readPage: reads.readPage,
	reapAbandonedBundles: vi.fn(),
}));
vi.mock("../../../lib/core/web/search.ts", () => ({ webSearch: vi.fn() }));
vi.mock("../../../lib/core/web/browser.ts", () => ({
	closeBrowser: vi.fn(),
	killBrowserSync: vi.fn(),
}));
vi.mock("../../../lib/core/web/cookies/index.ts", () => ({
	hasCachedKey: () => false,
	KeyringSetupNeeded: class KeyringSetupNeeded extends Error {},
	StaleKeyError: class StaleKeyError extends Error {},
	setupChromeKey: vi.fn(),
}));
vi.mock("../../../extensions/web-search-integration/tokens.ts", () => ({
	lending: () => ({
		tokenFor: lent.tokenFor,
		said: (answer: string) => `${answer}\n\nNote: unsent`,
	}),
	tokenRules: async () => lent.rules,
}));

/** The failure that asks for a browser's cookies, as the tool knows it. */
const { AuthSetupNeeded } = (await import(
	"../../../lib/core/web/reader.ts"
)) as unknown as { AuthSetupNeeded: new (said: string) => Error };
const { default: webSearchIntegration } = await import(
	"../../../extensions/web-search-integration/index.ts"
);

type Answer = { content: { type: string; text: string }[] };
type Started = (event: unknown, ctx: unknown) => Promise<void>;

/** The calling conversation, as much of it as web_read reads. */
const CTX = {
	sessionManager: { getSessionId: () => `test-${process.pid}` },
	mode: "interactive",
};

/** The extension as registered: its web_read, and what it does at a start. */
function registered() {
	let read: ((...args: unknown[]) => Promise<Answer>) | undefined;
	const starts: Started[] = [];
	const pi = {
		events: createEventBus(),
		registerTool(tool: { name: string; execute: typeof read }) {
			if (tool.name === "web_read") read = tool.execute;
		},
		registerCommand() {},
		on(event: string, handler: Started) {
			if (event === "session_start") starts.push(handler);
		},
	};
	webSearchIntegration(pi as never);
	return {
		starts,
		read: async (): Promise<string | undefined> => {
			const answer = await read?.(
				"call",
				{ url: "https://pages.example/a" },
				new AbortController().signal,
				undefined,
				CTX,
			);
			return answer?.content[0]?.text;
		},
	};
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
		lent.rules = { rules: [] };
	});

	it("is handed what its lending asks a token of", async () => {
		reads.readPage.mockResolvedValue(PAGE);

		await registered().read();

		expect(reads.readPage.mock.calls[0]?.[3]).toBe(lent.tokenFor);
	});

	it("says what went unsent under the page it read", async () => {
		reads.readPage.mockResolvedValue(PAGE);

		const said = await registered().read();

		expect(said).toContain("A page");
		expect(said).toMatch(/\n\nNote: unsent$/);
	});

	it("says it under a failure that asks for a browser's cookies", async () => {
		reads.readPage.mockRejectedValue(new AuthSetupNeeded("sign in first"));

		expect(await registered().read()).toBe("sign in first\n\nNote: unsent");
	});

	it("says it under any other failure", async () => {
		reads.readPage.mockRejectedValue(new Error("net::ERR_FAILED"));

		expect(await registered().read()).toBe(
			"Failed to read page: net::ERR_FAILED\n\nNote: unsent",
		);
	});
});

describe("a section that can't be taken, as a session starts", () => {
	it("is told to the window as a warning, and nothing where it is taken", async () => {
		const notify = vi.fn();
		const ctx = { ui: { notify } };
		const { starts } = registered();
		const told = async () => {
			await Promise.allSettled(starts.map((start) => start({}, ctx)));
			return notify.mock.calls;
		};

		const taken = [...(await told())];
		lent.rules = {
			rules: [],
			warning: "Web read: no; no page is sent a token.",
		};

		expect(taken).toEqual([]);
		expect(await told()).toEqual([
			["Web read: no; no page is sent a token.", "warning"],
		]);
	});
});
