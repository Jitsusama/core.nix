/**
 * A token goes to the page's own origin, with what that origin's own
 * page asks, and nowhere else.
 *
 * What a header was sent with is the server's to say, so two servers
 * keep what each request carried and a real Chrome makes them: the
 * page's own requests, what it loads from another origin, the hop a
 * redirect makes there and back, and what a frame inside the page
 * asks.
 */

import { createServer, type Server } from "node:http";
import type { AddressInfo } from "node:net";
import { afterAll, beforeAll, describe, expect, it, vi } from "vitest";
import { closeBrowser, withTab } from "../../../lib/core/web/browser.ts";
import { readPage } from "../../../lib/core/web/reader.ts";
import { type Sent, sendToken } from "../../../lib/core/web/token.ts";

vi.setConfig({ testTimeout: 60_000, hookTimeout: 60_000 });

/** A server that keeps what each request carried, by its path. */
interface Kept {
	readonly port: number;
	/** Each path asked for, in the order it was. */
	paths(): string[];
	/** The `authorization` header a path was asked with, if any. */
	bearer(path: string): string | undefined;
	/** The `cookie` header a path was asked with, if any. */
	cookie(path: string): string | undefined;
	/** Forget what was asked, so a read is judged by its own asks alone. */
	forget(): void;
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
		paths: () => [...asked.keys()],
		bearer: (path) => asked.get(path)?.bearer,
		cookie: (path) => asked.get(path)?.cookie,
		forget: () => asked.clear(),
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

/** A page of `body`, setting `cookie` where one is named. */
const shown = (body: string, cookie?: string) => ({
	status: 200,
	headers: cookie === undefined ? HTML : { ...HTML, "set-cookie": cookie },
	body,
});

/** A redirect to `location`. */
const hop = (location: string) => ({
	status: 302,
	headers: { location },
	body: "",
});

/**
 * Go to `path` of the page's own server, with `sent` sent as a read
 * sends it, judged by what this read asks alone. The tab stays until
 * the page's own server was asked `last`, where a page moves the tab
 * on after it has loaded.
 */
async function read(path: string, sent: Sent, last?: string): Promise<void> {
	const url = `http://127.0.0.1:${own.port}${path}`;
	own.forget();
	other.forget();
	await withTab({ wallMs: 30_000, what: `reading ${url}` }, async (page) => {
		await sendToken(page, url, sent);
		const answered =
			last === undefined
				? undefined
				: page.waitForResponse(
						(response) => new URL(response.url()).pathname === last,
					);
		await page.goto(url, { waitUntil: "networkidle0" });
		await answered;
	});
}

describe("a token a read sends, in a real browser", () => {
	beforeAll(async () => {
		// The other server is asked by two names: another host's name for
		// the same machine, and the page's own host at another port.
		other = await keeping((path) => {
			if (path === "/back")
				return hop(`http://127.0.0.1:${own.port}/came-back`);
			if (path === "/back-for-page")
				return hop(`http://127.0.0.1:${own.port}/came-back-for-page`);
			if (path === "/back-to-page")
				return hop(`http://127.0.0.1:${own.port}/landed-back`);
			if (path === "/returns") {
				return shown(
					`<script>location = "http://127.0.0.1:${own.port}/returned";</script>`,
				);
			}
			if (path === "/frame") {
				return shown(
					`<p>Theirs</p><img alt="" src="http://127.0.0.1:${own.port}/for-frame.png">`,
				);
			}
			if (path === "/landed") {
				return shown(
					`<p>Theirs</p><img alt="" src="http://127.0.0.1:${own.port}/for-landed.png">`,
				);
			}
			return shown("ok");
		});
		own = await keeping((path) => {
			const theirs = `http://localhost:${other.port}`;
			if (path === "/hop") return hop(`${theirs}/landed`);
			if (path === "/hop-back") return hop(`${theirs}/back`);
			if (path === "/hop-own") return hop("/page");
			if (path === "/hop-return") return hop(`${theirs}/returns`);
			if (path === "/hop-to-page") return hop(`${theirs}/back-to-page`);
			if (path === "/returned")
				return shown('<h1>Own</h1><img alt="" src="/after-return.png">');
			if (path === "/landed-back")
				return shown('<h1>Own</h1><img alt="" src="/after-back.png">');
			if (path === "/loads-back") {
				return shown(`<h1>Own</h1><img alt="" src="${theirs}/back-for-page">`);
			}
			if (path === "/framed") {
				return shown(
					`<h1>Own</h1><iframe src="${theirs}/frame"></iframe><iframe src="/inner"></iframe>`,
				);
			}
			if (path === "/frame-first") {
				return shown(
					`<h1>Own</h1><iframe src="${theirs}/frame" onload="document.body.append(Object.assign(new Image(), { src: '/after-frame.png' }))"></iframe>`,
				);
			}
			if (path === "/theirs-first") {
				const after =
					"document.body.append(Object.assign(new Image(), { src: '/after-theirs.png' }))";
				return shown(
					`<h1>Own</h1><img alt="" src="${theirs}/first.png" onload="${after}" onerror="${after}">`,
				);
			}
			if (path === "/asks") {
				return shown(
					'<h1>Own</h1><script>fetch("/api", { headers: { authorization: "Bearer page-own" } });</script>',
				);
			}
			const body = `<main><h1>Own</h1><img alt="" src="/own.png"><img alt="" src="${theirs}/theirs.png"><img alt="" src="http://127.0.0.1:${other.port}/same-host.png"></main>`;
			if (path === "/keeps") return shown(body, "seen=1");
			if (path === "/handed") return shown(body, "KEPT_IN=old");
			return shown(body);
		});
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

		expect(other.paths()).toContain("/theirs.png");
		expect(other.cookie("/theirs.png")).toBeUndefined();
		expect(other.bearer("/theirs.png")).toBeUndefined();
		expect(own.bearer("/page")).toBe("Bearer tok-2");
	});

	it("goes to no other port of the page's own host, as header or cookie", async () => {
		await read("/page", { token: "tok-2b" });
		const header = other.bearer("/same-host.png");
		await read("/page", { token: "tok-2c", cookie: "LET_IN" });

		expect(other.paths()).toContain("/same-host.png");
		expect(header).toBeUndefined();
		expect(other.cookie("/same-host.png") ?? "").not.toContain("LET_IN");
	});

	it("stays behind where the page's own origin sends the read elsewhere", async () => {
		await read("/hop", { token: "tok-3" });

		expect(own.bearer("/hop")).toBe("Bearer tok-3");
		expect(other.paths()).toContain("/landed");
		expect(other.bearer("/landed")).toBeUndefined();
	});

	it("goes with nothing the page it was sent to asks of the origin", async () => {
		await read("/hop", { token: "tok-3a" });

		expect(own.paths()).toContain("/for-landed.png");
		expect(own.bearer("/for-landed.png")).toBeUndefined();
	});

	it("stays behind as a cookie too where the read is sent elsewhere", async () => {
		await read("/hop", { token: "tok-3b", cookie: "LET_IN" });

		expect(own.cookie("/hop") ?? "").toContain("LET_IN=tok-3b");
		expect(other.paths()).toContain("/landed");
		expect(other.cookie("/landed")).toBeUndefined();
	});

	it("goes on with a hop the origin makes to itself", async () => {
		await read("/hop-own", { token: "tok-3c" });

		expect(own.bearer("/hop-own")).toBe("Bearer tok-3c");
		expect(own.bearer("/page")).toBe("Bearer tok-3c");
	});

	it("goes with no way back to the origin that another origin sent the read", async () => {
		await read("/hop-back", { token: "tok-3d" });

		expect(own.bearer("/hop-back")).toBe("Bearer tok-3d");
		expect(own.paths()).toContain("/came-back");
		expect(own.bearer("/came-back")).toBeUndefined();
	});

	it("goes with no way back another origin sends what the page loads", async () => {
		await read("/loads-back", { token: "tok-3f" });

		expect(own.bearer("/loads-back")).toBe("Bearer tok-3f");
		expect(own.paths()).toContain("/came-back-for-page");
		expect(own.bearer("/came-back-for-page")).toBeUndefined();
	});

	it("is spent for a page of the origin that another origin sent the read to", async () => {
		await read("/hop-to-page", { token: "tok-3g" });

		expect(own.bearer("/hop-to-page")).toBe("Bearer tok-3g");
		expect(own.paths()).toContain("/after-back.png");
		expect(own.bearer("/after-back.png")).toBeUndefined();
	});

	it("is spent once the tab has been on another origin's page", async () => {
		await read("/hop-return", { token: "tok-3h" }, "/after-return.png");

		expect(own.bearer("/hop-return")).toBe("Bearer tok-3h");
		expect(own.bearer("/returned")).toBeUndefined();
		expect(own.bearer("/after-return.png")).toBeUndefined();
	});

	it("goes with nothing a frame inside the page asks of the origin", async () => {
		await read("/framed", { token: "tok-3e" });

		expect(own.bearer("/framed")).toBe("Bearer tok-3e");
		expect(own.paths()).toEqual(
			expect.arrayContaining(["/for-frame.png", "/inner"]),
		);
		expect(own.bearer("/for-frame.png"), "another origin's frame").toBe(
			undefined,
		);
		expect(own.bearer("/inner"), "the origin's own frame").toBeUndefined();
	});

	it("goes still with what the page asks once a frame of it is elsewhere", async () => {
		await read("/frame-first", { token: "tok-3i" }, "/after-frame.png");

		expect(other.paths()).toContain("/frame");
		expect(own.bearer("/after-frame.png")).toBe("Bearer tok-3i");
	});

	it("goes still with what the page asks once it has loaded from elsewhere", async () => {
		await read("/theirs-first", { token: "tok-3j" }, "/after-theirs.png");

		expect(other.paths()).toContain("/first.png");
		expect(own.bearer("/after-theirs.png")).toBe("Bearer tok-3j");
	});

	it("leaves a bearer header the page set itself as it is", async () => {
		await read("/asks", { token: "tok-3f" });

		expect(own.bearer("/asks")).toBe("Bearer tok-3f");
		expect(own.bearer("/api")).toBe("Bearer page-own");
	});

	it("goes as the named cookie to the page's host and no other", async () => {
		await read("/page", { token: "tok-4", cookie: "LET_IN" });

		expect(own.cookie("/page") ?? "").toContain("LET_IN=tok-4");
		expect(own.bearer("/page")).toBeUndefined();
		expect(other.paths()).toContain("/theirs.png");
		expect(other.cookie("/theirs.png")).toBeUndefined();
	});

	it("is sent by a read that is lent one", async () => {
		const url = `http://127.0.0.1:${own.port}/lent`;

		const bundle = await readPage(url, undefined, undefined, async (asked) =>
			asked === url ? { token: "tok-8" } : undefined,
		);

		expect(bundle.title).toBe("");
		expect(own.bearer("/lent")).toBe("Bearer tok-8");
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

	// Last, since the cookie the host hands back here stays in the jar.
	it("goes in the place of a cookie of its name the host handed back", async () => {
		await read("/handed", { token: "tok-7", cookie: "KEPT_IN" });

		const named = own
			.cookie("/own.png")
			?.split("; ")
			.filter((one) => one.startsWith("KEPT_IN="));
		expect(named).toEqual(["KEPT_IN=tok-7"]);
	});
});
