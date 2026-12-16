/**
 * A browser that is sent somewhere is lent the token of where it was
 * sent, for its stay there and no longer.
 *
 * A read's tab is gone with the read; a browser's stays, is sent
 * elsewhere, steps back and is asked for what it has seen. So what
 * each request carried is the server's to say here too, and what the
 * browser kept of its requests is read back beside it: two servers
 * keep what they were asked with, and a real Chrome asks them.
 */

import { readFileSync } from "node:fs";
import { afterAll, beforeAll, describe, expect, it, vi } from "vitest";
import { BrowserSession } from "../../../lib/core/web/session.ts";
import type { Sent, TokenFor } from "../../../lib/core/web/token.ts";
import { until } from "../../support/until.ts";
import { type Kept, keeping, shown } from "./_kept.ts";

vi.setConfig({ testTimeout: 60_000, hookTimeout: 60_000 });

let own: Kept;
let other: Kept;
let session: BrowserSession;

/** A page of the browser's own server. */
const mine = (path: string): string => `http://127.0.0.1:${own.port}${path}`;

/** What lends `sent` to whatever URL asks, keeping each that did. */
function lends(sent: Sent | undefined): TokenFor & { asked: string[] } {
	const asked: string[] = [];
	return Object.assign(
		async (url: string) => {
			asked.push(url);
			return sent;
		},
		{ asked },
	);
}

/** Send the browser to `path` lent `sent`, judged by this going's asks alone. */
async function go(path: string, sent: Sent | undefined): Promise<void> {
	own.forget();
	other.forget();
	await session.navigate(mine(path), lends(sent));
}

/** Have the page ask its own origin for `path`, and wait for the asking. */
async function pageAsks(path: string): Promise<void> {
	await session.evaluate(`void fetch(${JSON.stringify(path)})`);
	await until(`the page asking for ${path}`, () => own.paths().includes(path));
}

describe("a token a browser is lent where it is sent, in a real browser", () => {
	beforeAll(async () => {
		other = await keeping(() => shown("<p>Theirs</p>"));
		own = await keeping(() =>
			shown(
				`<main><h1>Own</h1><img alt="" src="/own.png"><img alt="" src="http://localhost:${other.port}/theirs.png"></main>`,
			),
		);
		session = await BrowserSession.open("token-contract");
	});

	afterAll(async () => {
		await session?.close();
		await own?.close();
		await other?.close();
	});

	it("is asked for the address the browser is sent to", async () => {
		const lent = lends(undefined);

		await session.navigate(mine("/asked"), lent);

		expect(lent.asked).toEqual([mine("/asked")]);
	});

	it("goes with the page and what it loads of its own, and nowhere else", async () => {
		await go("/page", { token: "tok-1" });

		expect(own.bearer("/page")).toBe("Bearer tok-1");
		expect(own.bearer("/own.png")).toBe("Bearer tok-1");
		expect(other.paths()).toContain("/theirs.png");
		expect(other.bearer("/theirs.png")).toBeUndefined();
	});

	it("goes with what the page asks of its origin for the rest of the stay", async () => {
		await go("/page", { token: "tok-2" });

		await pageAsks("/later");

		expect(own.bearer("/later")).toBe("Bearer tok-2");
	});

	it("goes with the page asked for again", async () => {
		await go("/page", { token: "tok-3" });
		own.forget();

		await session.reload();

		expect(own.bearer("/page")).toBe("Bearer tok-3");
	});

	it("goes as the named cookie where its rule names one", async () => {
		await go("/page", { token: "tok-4", cookie: "LET_IN" });

		expect(own.cookie("/own.png") ?? "").toContain("LET_IN=tok-4");
		expect(own.bearer("/own.png")).toBeUndefined();
	});

	it("gives way to the one the browser is lent where it is sent next", async () => {
		await go("/page", { token: "tok-5" });

		await go("/next", { token: "tok-6" });

		expect(own.bearer("/next")).toBe("Bearer tok-6");
		expect(own.bearer("/own.png")).toBe("Bearer tok-6");
	});

	it("goes no further once the browser is sent somewhere it is lent none", async () => {
		await go("/page", { token: "tok-7" });

		await go("/bare", undefined);
		await pageAsks("/later-bare");

		expect(own.bearer("/bare")).toBeUndefined();
		expect(own.bearer("/later-bare")).toBeUndefined();
	});

	it("is spent once the tab is on another origin's page, though it steps back", async () => {
		await go("/page", { token: "tok-8" });
		await session.evaluate(
			`void (location.href = "http://localhost:${other.port}/landed")`,
		);
		await until("the tab landing elsewhere", () =>
			other.paths().includes("/landed"),
		);
		await session.settlePage();
		own.forget();

		await session.step("back");
		await pageAsks("/after-back");

		expect(other.bearer("/landed")).toBeUndefined();
		expect(own.bearer("/after-back")).toBeUndefined();
		expect(own.bearer("/page")).toBeUndefined();
	});

	it("is in nothing the browser kept of what it asked, nor its archive", async () => {
		await go("/page", { token: "tok-secret-9" });
		await pageAsks("/kept");

		const asked = session.requests();
		const archive = readFileSync(await session.exportHar(asked), "utf8");

		expect(own.bearer("/kept")).toBe("Bearer tok-secret-9");
		expect(asked.map((one) => new URL(one.url).pathname)).toContain("/kept");
		expect(JSON.stringify(asked)).not.toContain("tok-secret-9");
		expect(archive).toContain("/kept");
		expect(archive).not.toContain("tok-secret-9");
	});

	it("is in nothing the browser kept where it goes as a cookie", async () => {
		await go("/page", { token: "tok-secret-10", cookie: "LET_IN" });
		await pageAsks("/kept-cookie");

		const asked = session.requests();
		const archive = readFileSync(await session.exportHar(asked), "utf8");
		const jar = await session.storage({ cookies: true });

		expect(own.cookie("/kept-cookie") ?? "").toContain("LET_IN=tok-secret-10");
		expect(JSON.stringify(asked)).not.toContain("tok-secret-10");
		expect(archive).not.toContain("tok-secret-10");
		expect(JSON.stringify(jar)).not.toContain("tok-secret-10");
	});

	it("goes beside a rule that bends the browser's network", async () => {
		await session.shape({
			rules: [{ pattern: "*/mocked", action: "mock", body: "bent" }],
		});
		try {
			await go("/page", { token: "tok-11" });
			const mocked = await session.evaluate(
				'fetch("/mocked").then((answer) => answer.text())',
			);
			await pageAsks("/unbent");

			expect(JSON.stringify(mocked)).toContain("bent");
			expect(own.paths()).not.toContain("/mocked");
			expect(own.bearer("/page")).toBe("Bearer tok-11");
			expect(own.bearer("/unbent")).toBe("Bearer tok-11");
		} finally {
			await session.shape({ clear: true });
		}
	});
});
