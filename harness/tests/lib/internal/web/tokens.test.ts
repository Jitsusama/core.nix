import { describe, expect, it } from "vitest";
import type { ConfigLoadResult } from "../../../../lib/internal/config/loader.ts";
import {
	browserLending,
	lending,
	tokenRules,
} from "../../../../lib/internal/web/tokens.ts";

/** A config whose `web` section is `web`, as its loader answers it. */
const holding = (web: unknown) => async (): Promise<ConfigLoadResult> => ({
	ok: true,
	path: "/config.json",
	config: { version: 1, sections: { web } },
});

/** A config that is there and can't be read, as its loader answers it. */
const unreadable = async (): Promise<ConfigLoadResult> => ({
	ok: false,
	path: "/config.json",
	error: "Could not parse package config at /config.json: it isn't JSON",
	how: "parse",
});

const RULES = {
	tokens: [
		{ host: "pages.example", command: ["mint", "token", "pages.example"] },
		{ host: "data.example", cookie: "LET_IN", command: ["mint", "data"] },
	],
};

/** A mint that gives `token` and keeps each command it was asked. */
function minting(token: string | undefined) {
	const asked: (readonly string[])[] = [];
	return {
		asked,
		mint: async (command: readonly string[]) => {
			asked.push(command);
			return token;
		},
	};
}

describe("the token a read is lent", () => {
	it("is the rule's command's, as a bearer where no cookie is named", async () => {
		const { asked, mint } = minting("abc");
		const lent = lending(holding(RULES), mint);

		const sent = await lent.tokenFor("https://pages.example/a");

		expect(sent).toEqual({ token: "abc" });
		expect(asked).toEqual([["mint", "token", "pages.example"]]);
	});

	it("is sent as the cookie its rule names", async () => {
		const lent = lending(holding(RULES), minting("abc").mint);

		const sent = await lent.tokenFor("https://data.example/");

		expect(sent).toEqual({ token: "abc", cookie: "LET_IN" });
	});

	it("asks no command for a host no rule names", async () => {
		const { asked, mint } = minting("abc");
		const lent = lending(holding(RULES), mint);

		const sent = await lent.tokenFor("https://elsewhere.example/");

		expect(sent).toBeUndefined();
		expect(asked).toEqual([]);
		expect(await lent.said("the page")).toBe("the page");
	});

	it("says under the read's answer that the command gave none", async () => {
		const lent = lending(holding(RULES), minting(undefined).mint);

		const sent = await lent.tokenFor("https://pages.example/a");

		expect(sent).toBeUndefined();
		expect(await lent.said("the page")).toBe(
			"the page\n\nNote: pages.example is read with a token this machine hands out, and `mint` gave none, so the page was asked for without one. A sign-in page or a refusal below may be for want of it.",
		);
	});

	it("says at the read that the section can't be taken, and asks no command", async () => {
		const { asked, mint } = minting("abc");
		const lent = lending(holding({ tokens: "pages.example" }), mint);

		const sent = await lent.tokenFor("https://pages.example/a");

		expect(sent).toBeUndefined();
		expect(asked).toEqual([]);
		expect(await lent.said("the page")).toBe(
			"the page\n\nNote: Web read: web.tokens must be a list; no page is sent a token.",
		);
	});

	it("says under the read's answer that a token was sent", async () => {
		const lent = lending(holding(RULES), minting("abc").mint);

		await lent.tokenFor("https://pages.example/a");

		expect(await lent.said("the page")).toBe(
			"the page\n\nNote: pages.example was sent a token this machine hands out.",
		);
	});

	it("reads the config at each read, not once", async () => {
		let web: unknown = {};
		const lent = lending(async () => holding(web)(), minting("abc").mint);
		const before = await lent.tokenFor("https://pages.example/a");

		web = RULES;

		expect(before).toBeUndefined();
		expect(await lent.tokenFor("https://pages.example/a")).toEqual({
			token: "abc",
		});
	});
});

describe("what a read says of a token it was not lent", () => {
	it("says a config that can't be read, and asks no command", async () => {
		const { asked, mint } = minting("abc");
		const lent = lending(unreadable, mint);

		const sent = await lent.tokenFor("https://pages.example/a");

		expect(sent).toBeUndefined();
		expect(asked).toEqual([]);
		expect(await lent.said("the page")).toBe(
			"the page\n\nNote: Web read: Could not parse package config at /config.json: it isn't JSON; no page is sent a token.",
		);
	});

	it("says a section that can't be taken though the read failed before it asked", async () => {
		const lent = lending(holding({ tokens: "pages.example" }));

		expect(await lent.said("why none")).toBe(
			"why none\n\nNote: Web read: web.tokens must be a list; no page is sent a token.",
		);
	});

	it("says nothing of a read that failed before it asked, where the section is taken", async () => {
		const lent = lending(holding(RULES));

		expect(await lent.said("why none")).toBe("why none");
	});

	it("asks no command where the home folder can't be had, and blames no program", async () => {
		const { asked, mint } = minting("abc");
		const lent = lending(holding(RULES), mint, "read", () => false);

		const sent = await lent.tokenFor("https://pages.example/a");

		expect(sent).toBeUndefined();
		expect(asked).toEqual([]);
		expect(await lent.said("the page")).toBe(
			"the page\n\nNote: pages.example is read with a token this machine hands out, and `mint` could not be asked for one: this account's home folder, where it is run, can't be had. So the page was asked for without one. A sign-in page or a refusal below may be for want of it.",
		);
	});
});

describe("the token a browser is lent", () => {
	const OPEN = {
		tokens: [
			{ host: "open.example", browser: true, command: ["mint", "open"] },
			...RULES.tokens,
		],
	};

	it("is the command's of a rule that says a browser may be lent it", async () => {
		const { asked, mint } = minting("abc");
		const lent = browserLending(holding(OPEN), mint);

		const sent = await lent.tokenFor("https://open.example/a");

		expect(sent).toEqual({ token: "abc" });
		expect(asked).toEqual([["mint", "open"]]);
		expect(await lent.said("the page")).toBe(
			"the page\n\nNote: open.example was sent a token this machine hands out.",
		);
	});

	it("is none, with no command asked, where the host's rule lends to page reads alone", async () => {
		const { asked, mint } = minting("abc");
		const lent = browserLending(holding(OPEN), mint);

		const sent = await lent.tokenFor("https://pages.example/a");

		expect(sent).toBeUndefined();
		expect(asked).toEqual([]);
		expect(await lent.said("the page")).toBe(
			"the page\n\nNote: pages.example's token is lent to page reads alone on this machine, since its rule does not say `browser`, so the browser was sent there without one. A sign-in page or a refusal below may be for want of it.",
		);
	});

	it("says nothing of a host no rule names", async () => {
		const lent = browserLending(holding(OPEN), minting("abc").mint);

		await lent.tokenFor("https://elsewhere.example/");

		expect(await lent.said("the page")).toBe("the page");
	});
});

describe("the rules a machine's config holds", () => {
	it("are none, with the window told, where one can't be taken", async () => {
		const bad = {
			tokens: [...RULES.tokens, { host: "*.example", command: ["mint"] }],
		};

		const read = await tokenRules(holding(bad));

		expect(read.rules).toEqual([]);
		expect(read.warning).toBe(
			"Web read: web.tokens[2].host must be a host's name in lower case, with no port; no page is sent a token.",
		);
	});

	it("are none, with the window told, where the section is written beside `sections`", async () => {
		const read = await tokenRules(async () => ({
			ok: true,
			path: "/config.json",
			config: { version: 1, sections: {} },
			strays: ["web"],
		}));

		expect(read).toEqual({
			rules: [],
			warning:
				'Web read: web is written beside "sections" in /config.json, not in it, where nothing reads it; no page is sent a token.',
		});
	});

	it("are none, with each read told and no window, where the config can't be read", async () => {
		const read = await tokenRules(unreadable);

		expect(read).toEqual({
			rules: [],
			unread:
				"Web read: Could not parse package config at /config.json: it isn't JSON; no page is sent a token.",
		});
	});

	it("are the section's, with nothing said, where it is taken", async () => {
		const read = await tokenRules(holding(RULES));

		expect(read.rules).toHaveLength(2);
		expect(read.warning).toBeUndefined();
	});
});
