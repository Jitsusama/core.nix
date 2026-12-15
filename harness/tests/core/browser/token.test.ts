/**
 * A token goes to the page's own origin and nowhere else.
 *
 * What a header was sent with is the server's to say, so two servers
 * keep what each request carried and a real Chrome makes them: the
 * page's own requests, what it loads from another origin, and the hop
 * a redirect makes there.
 */

import { createServer, type Server } from "node:http";
import type { AddressInfo } from "node:net";
import { afterAll, beforeAll, describe, expect, it, vi } from "vitest";
import { closeBrowser, withTab } from "../../../lib/core/web/browser.ts";
import { type Sent, sendToken } from "../../../lib/core/web/token.ts";

vi.setConfig({ testTimeout: 60_000, hookTimeout: 60_000 });

/** A server that keeps what each request carried, by its path. */
interface Kept {
	readonly port: number;
	/** The `authorization` header a path was asked with, if any. */
	bearer(path: string): string | undefined;
	/** The `cookie` header a path was asked with, if any. */
	cookie(path: string): string | undefined;
	close(): Promise<void>;
}

/** Serve `answer`'s pages on a loopback port, keeping each request's headers. */
async function keeping(
	answer: (path: string) => {
		status: number;
		headers: Record<string, string>;
		body: string;
	},
): Promise<Kept> {
	const asked = new Map<string, { bearer?: string; cookie?: string }>();
	const server: Server = createServer((request, response) => {
		const path = (request.url ?? "/").split("?")[0] ?? "/";
		asked.set(path, {
			bearer: request.headers.authorization,
			cookie: request.headers.cookie,
		});
		const { status, headers, body } = answer(path);
		response.writeHead(status, headers);
		response.end(body);
	});
	await new Promise<void>((resolve) => server.listen(0, "127.0.0.1", resolve));
	return {
		port: (server.address() as AddressInfo).port,
		bearer: (path) => asked.get(path)?.bearer,
		cookie: (path) => asked.get(path)?.cookie,
		close: () =>
			new Promise<void>((resolve) => {
				server.close(() => resolve());
			}),
	};
}

const HTML: Record<string, string> = {
	"content-type": "text/html; charset=utf-8",
};

let own: Kept;
let other: Kept;

/** Go to `path` of the page's own server, with `sent` sent as a read sends it. */
async function read(path: string, sent: Sent): Promise<void> {
	const url = `http://127.0.0.1:${own.port}${path}`;
	await withTab({ wallMs: 30_000, what: `reading ${url}` }, async (page) => {
		await sendToken(page, url, sent);
		await page.goto(url, { waitUntil: "networkidle0" });
	});
}

describe("a token a read sends, in a real browser", () => {
	beforeAll(async () => {
		// The other origin is another host's name for the same machine, so
		// a cookie kept for the page's host is not kept for it.
		other = await keeping(() => ({ status: 200, headers: HTML, body: "ok" }));
		own = await keeping((path) =>
			path === "/hop"
				? {
						status: 302,
						headers: { location: `http://localhost:${other.port}/landed` },
						body: "",
					}
				: {
						status: 200,
						headers:
							path === "/keeps" ? { ...HTML, "set-cookie": "seen=1" } : HTML,
						body: `<main><h1>Own</h1><img alt="" src="/own.png"><img alt="" src="http://localhost:${other.port}/theirs.png"></main>`,
					},
		);
	});

	afterAll(async () => {
		await closeBrowser();
		await own?.close();
		await other?.close();
	});

	it("goes as a bearer header with the page and what it loads of its own", async () => {
		await read("/page", { token: "tok-1" });

		expect(own.bearer("/page")).toBe("Bearer tok-1");
		expect(own.bearer("/own.png")).toBe("Bearer tok-1");
	});

	it("goes with nothing the page loads from another origin", async () => {
		await read("/page", { token: "tok-2" });

		expect(other.cookie("/theirs.png")).toBeUndefined();
		expect(other.bearer("/theirs.png")).toBeUndefined();
		expect(own.bearer("/page")).toBe("Bearer tok-2");
	});

	it("stays behind where the page's own origin sends the read elsewhere", async () => {
		await read("/hop", { token: "tok-3" });

		expect(own.bearer("/hop")).toBe("Bearer tok-3");
		expect(other.bearer("/landed")).toBeUndefined();
	});

	it("goes as the named cookie to the page's host and no other", async () => {
		await read("/page", { token: "tok-4", cookie: "LET_IN" });

		expect(own.cookie("/page")).toBe("LET_IN=tok-4");
		expect(own.bearer("/page")).toBeUndefined();
		expect(other.cookie("/theirs.png")).toBeUndefined();
	});

	it("goes beside the cookies the host set itself, not in their place", async () => {
		await read("/keeps", { token: "tok-6", cookie: "LET_IN" });

		expect(own.cookie("/own.png")?.split("; ").sort()).toEqual([
			"LET_IN=tok-6",
			"seen=1",
		]);
	});

	it("is gone with the read: the next tab sends none", async () => {
		await read("/page", { token: "tok-5", cookie: "LET_IN" });
		const url = `http://127.0.0.1:${own.port}/after`;

		await withTab({ wallMs: 30_000, what: `reading ${url}` }, async (page) => {
			await page.goto(url, { waitUntil: "networkidle0" });
		});

		expect(own.cookie("/after") ?? "").not.toContain("LET_IN");
		expect(own.bearer("/after")).toBeUndefined();
	});
});
