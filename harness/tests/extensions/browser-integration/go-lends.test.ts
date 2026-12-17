/**
 * browser_go lends a browser its token where it sends one: what the
 * lending asks reaches the session with the address, under the call's
 * own stop, and what went unsent is said under the page it shows and
 * under the failure to arrive.
 */

import { beforeEach, describe, expect, it, vi } from "vitest";
import type { BrowserSession } from "../../../lib/core/web/session.ts";
import type { TokenFor } from "../../../lib/core/web/token.ts";
import { resultSession } from "../../support/result-session.ts";

const lent = vi.hoisted(() => ({
	asked: [] as { url: string; signal: AbortSignal | undefined }[],
	made: [] as string[],
}));

vi.mock("../../../lib/internal/web/tokens.ts", () => {
	const made = (asks: string) => () => {
		lent.made.push(asks);
		return {
			tokenFor: async (url: string, signal?: AbortSignal) => {
				lent.asked.push({ url, signal });
				return undefined;
			},
			said: (answer: string) => `${answer}\n\nNote: unsent`,
		};
	};
	return { lending: made("a read's"), browserLending: made("a browser's") };
});
vi.mock("../../../extensions/browser-integration/see.ts", () => ({
	pageView: async () => "the page",
}));

const { runGo } = await import("../../../extensions/browser-integration/go.ts");
const { createSessionRegistry } = await import(
	"../../../extensions/browser-integration/registry.ts"
);

/** A browser that arrives as `arrival` says, keeping what it was sent with. */
function browser(arrival: { status?: number; failure?: string }) {
	const sent: { url: string; token: TokenFor | undefined }[] = [];
	const session = {
		url: "about:blank",
		lastUsedAt: Date.now(),
		close: async () => undefined,
		navigate: async (url: string, token?: TokenFor) => {
			sent.push({ url, token });
			await token?.(url);
			return arrival;
		},
	} as unknown as BrowserSession;
	return {
		sent,
		registry: createSessionRegistry({ open: async () => session }),
	};
}

/** What browser_go answers a going to `url` with. */
async function went(
	registry: ReturnType<typeof createSessionRegistry>,
	url: string,
	signal?: AbortSignal,
): Promise<string | undefined> {
	const answer = await runGo(resultSession(), registry, { url }, signal);
	const first = answer.content[0];
	return first?.type === "text" ? first.text : undefined;
}

describe("a browser browser_go sends somewhere", () => {
	beforeEach(() => {
		lent.asked = [];
		lent.made = [];
	});

	it("is lent by a lending of its own, asked of the address under the call's stop", async () => {
		const { registry } = browser({ status: 200 });
		const stop = new AbortController();

		await went(registry, "https://pages.example/a", stop.signal);
		await went(registry, "https://pages.example/b", stop.signal);

		expect(lent.made).toEqual(["a browser's", "a browser's"]);
		expect(lent.asked).toEqual([
			{ url: "https://pages.example/a", signal: stop.signal },
			{ url: "https://pages.example/b", signal: stop.signal },
		]);
	});

	it("says what went unsent under the page it shows", async () => {
		const { registry } = browser({ status: 200 });

		const said = await went(registry, "https://pages.example/a");

		expect(said).toBe("the page\n\nNote: unsent");
	});

	it("says it under an answer that is the server's refusal", async () => {
		const { registry } = browser({ status: 403 });

		const said = await went(registry, "https://pages.example/a");

		expect(said).toMatch(/^The server answered 403\./);
		expect(said).toMatch(/the page\n\nNote: unsent$/);
	});

	it("says it under a page that never arrived", async () => {
		const { registry } = browser({ failure: "net::ERR_FAILED" });

		const said = await went(registry, "https://pages.example/a");

		expect(said).toMatch(/^The page did not arrive: net::ERR_FAILED\./);
		expect(said).toMatch(/\n\nNote: unsent$/);
	});
});
