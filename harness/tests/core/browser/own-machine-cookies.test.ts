/**
 * Whether a browser a session drives can be taken for the person's own
 * by a server on the person's machine.
 *
 * Such a server may keep a word in a cookie of the person's browser
 * and let a page act as the person only where the browser says it.
 * The person's Chrome cookies are copied into a driven browser for the
 * page it is sent to, so the word went with them, and the session's
 * own browser was a proven one. Checked where it matters: in the
 * request the server is sent, by both roads a session opens a page,
 * the browser tool's with the person's cookies asked for and a page
 * read's, against a server here that proves a browser as that one does.
 */

import * as fs from "node:fs";
import { createServer, type Server } from "node:http";
import type { AddressInfo } from "node:net";
import { afterAll, beforeAll, describe, expect, it, vi } from "vitest";
import { closeBrowser, withTab } from "../../../lib/core/web/browser.ts";
import { injectCookies } from "../../../lib/core/web/cookies/index.ts";
import { readPage } from "../../../lib/core/web/reader.ts";
import { BrowserSession } from "../../../lib/core/web/session.ts";
import {
	type ChromeProfile,
	chromeProfile,
} from "../web/cookies/support/chrome-profile.ts";
import { page } from "./_harness.ts";

vi.setConfig({ testTimeout: 60_000, hookTimeout: 60_000 });

/** The word the server keeps, which the person's own browser holds. */
const WORD = "5ca1ab1e".repeat(8);

/** The name a page that may act is served under. */
const ACTING = "live.localhost";

/** What the server said of each browser that asked it a page, in order. */
const said: { host: string; proven: boolean }[] = [];

let server: Server;
let port: number;
let profile: ChromeProfile;

/** A server that tells a proven browser from any other by its cookie. */
function proving(): Server {
	return createServer((request, response) => {
		const cookies = (request.headers.cookie ?? "").split(";");
		const proven = cookies.some((one) => one.trim() === `proven=${WORD}`);
		said.push({ host: request.headers.host ?? "", proven });
		response.writeHead(200, { "content-type": "text/html; charset=utf-8" });
		response.end(
			page("Map", `<main><p>${proven ? "may act" : "unproven"}</p></main>`),
		);
	});
}

/** What the server said of the last browser that asked by `host`. */
function lastSaid(host: string): boolean | undefined {
	return said.filter((one) => one.host === `${host}:${port}`).at(-1)?.proven;
}

describe("a browser a session drives, sent to a page the person's own machine serves", () => {
	beforeAll(async () => {
		server = proving();
		await new Promise<void>((up) => server.listen(0, "127.0.0.1", up));
		port = (server.address() as AddressInfo).port;
		profile = await chromeProfile([
			{ host: ACTING, name: "proven", value: WORD },
			{ host: "127.0.0.1", name: "proven", value: WORD },
			{ host: "203.0.113.7", name: "session", value: "signed-in-there" },
		]);
	});

	afterAll(async () => {
		await closeBrowser();
		profile?.restore();
		await new Promise<void>((down) => server.close(() => down()));
	});

	it("is unproven on the acting name though the person's cookies were asked for", async () => {
		const session = await BrowserSession.open("own-machine", { cookies: true });
		try {
			await session.navigate(`http://${ACTING}:${port}/`);
			await session.navigate(`http://127.0.0.1:${port}/`);
		} finally {
			await session.close();
		}

		expect(lastSaid(ACTING), "the acting name").toBe(false);
		expect(lastSaid("127.0.0.1"), "the loopback address").toBe(false);
	});

	it("is unproven on the acting name when a page read opens it", async () => {
		const bundle = await readPage(`http://${ACTING}:${port}/`);

		const text = bundle.innerTextPath
			? fs.readFileSync(bundle.innerTextPath, "utf8")
			: "";
		expect(text).toContain("unproven");
		expect(lastSaid(ACTING), "what the server said of it").toBe(false);
	});

	it("still carries the person's cookie for a site elsewhere", async () => {
		const carried = await withTab(
			{ wallMs: 30_000, what: "carrying a cookie" },
			async (tab) => {
				await injectCookies(tab, "http://203.0.113.7/");
				return tab.browserContext().cookies();
			},
		);

		expect(carried.map((cookie) => cookie.name)).toContain("session");
	});
});
