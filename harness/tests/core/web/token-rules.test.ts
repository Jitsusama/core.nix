import { describe, expect, it } from "vitest";
import {
	parseWebSettings,
	ruleFor,
	type TokenRule,
} from "../../../lib/core/web/token-rules.ts";

const MINT = ["mint", "token", "pages.example"];

/** A rule that names a path of its host. */
const DOCS = { host: "docs.example", path: "/docs", command: MINT };

/** The rules a section as written parses to, or the error it gives. */
function taken(section: unknown): readonly TokenRule[] | string {
	const parsed = parseWebSettings(section);
	return parsed.ok ? parsed.value.tokens : parsed.error;
}

describe("the web section's token rules", () => {
	it("names none where the section, or its list, is absent", () => {
		expect(taken(undefined)).toEqual([]);
		expect(taken({})).toEqual([]);
	});

	it("takes a bearer rule and a cookie rule as written", () => {
		expect(
			taken({
				tokens: [
					{ host: "pages.example", under: true, command: MINT },
					{ host: "data.example", cookie: "LET_IN", command: ["mint"] },
				],
			}),
		).toEqual([
			{ host: "pages.example", under: true, command: MINT },
			{ host: "data.example", cookie: "LET_IN", command: ["mint"] },
		]);
	});

	it.each([
		["a host with a port", { host: "pages.example:8443", command: MINT }],
		["a host in upper case", { host: "Pages.Example", command: MINT }],
		["a host of one label", { host: "pages", command: MINT }],
		["a host that is a pattern", { host: "*.example", command: MINT }],
		["a command of no words", { host: "pages.example", command: [] }],
		["a command in one string", { host: "pages.example", command: "mint" }],
		["an empty word", { host: "pages.example", command: ["mint", ""] }],
		[
			"a cookie with a blank",
			{ host: "a.example", cookie: "A B", command: MINT },
		],
		[
			"a key it does not know",
			{ host: "a.example", header: "x", command: MINT },
		],
		[
			"an under that is a word",
			{ host: "a.example", under: "yes", command: MINT },
		],
		[
			"a program found from the folder a read runs in",
			{ host: "a.example", command: ["./mint", "token"] },
		],
		[
			"a program named by a path that starts nowhere",
			{ host: "a.example", command: ["bin/mint"] },
		],
		[
			"a word no command can be started with",
			{ host: "a.example", command: ["mint", "a\0b"] },
		],
		[
			"a browser that is a word",
			{ host: "a.example", browser: "yes", command: MINT },
		],
		["a path that starts nowhere", { ...DOCS, path: "docs" }],
		["a path that is the whole host", { ...DOCS, path: "/" }],
		["a path that climbs", { ...DOCS, path: "/docs/../all" }],
		["a path with a question in it", { ...DOCS, path: "/docs?all=1" }],
		["a path written in escapes", { ...DOCS, path: "/docs%2Fall" }],
		["a path that is no word", { ...DOCS, path: 7 }],
	])("leaves the whole section unread for %s", (_what, bad) => {
		const good = { host: "data.example", command: MINT };

		const read = taken({ tokens: [good, bad] });

		expect(read).toEqual(expect.stringContaining("web.tokens[1]"));
	});

	it("takes the path a rule names, with a slash that closes it off", () => {
		const read = taken({
			tokens: [DOCS, { ...DOCS, path: "/guides/first-steps/" }],
		});

		expect(read).toEqual([DOCS, { ...DOCS, path: "/guides/first-steps" }]);
	});

	it("takes a rule's word that a browser may be lent its token", () => {
		const rule = { host: "pages.example", browser: true, command: MINT };

		const read = taken({ tokens: [rule, { ...rule, browser: false }] });

		expect(read).toEqual([rule, { host: "pages.example", command: MINT }]);
	});

	it("takes a program by its name or by its whole path", () => {
		const rules = [
			{ host: "a.example", command: ["mint"] },
			{ host: "b.example", command: ["/opt/mint/bin/mint", "token"] },
		];

		expect(taken({ tokens: rules })).toEqual(rules);
	});

	it("leaves the section unread for a key of it that is not read", () => {
		expect(taken({ token: [] })).toBe("web.token is not a key of the section");
		expect(taken({ tokens: [], Tokens: [] })).toBe(
			"web.Tokens is not a key of the section",
		);
	});

	it("says a list that is no list", () => {
		expect(taken({ tokens: "pages.example" })).toBe(
			"web.tokens must be a list",
		);
	});
});

describe("the rule a read goes by", () => {
	const rules: readonly TokenRule[] = [
		{ host: "pages.example", under: true, command: MINT },
		{ host: "data.example", cookie: "LET_IN", command: ["mint"] },
	];

	it("is the rule that names the host", () => {
		expect(ruleFor(rules, "https://data.example/a?b=c")).toBe(rules[1]);
		expect(ruleFor(rules, "https://PAGES.example/")).toBe(rules[0]);
	});

	it("is a host's rule for the hosts under it only where it says so", () => {
		expect(ruleFor(rules, "https://one.pages.example/x")).toBe(rules[0]);
		expect(ruleFor(rules, "https://one.data.example/x")).toBeUndefined();
	});

	it("is none for a host that only ends in the rule's letters", () => {
		expect(ruleFor(rules, "https://notpages.example/")).toBeUndefined();
		expect(ruleFor(rules, "https://pages.example.evil.test/")).toBeUndefined();
	});

	it("is none in the clear, on another port, or for what is no URL", () => {
		expect(ruleFor(rules, "http://pages.example/")).toBeUndefined();
		expect(ruleFor(rules, "https://pages.example:8443/")).toBeUndefined();
		expect(ruleFor(rules, "pages.example")).toBeUndefined();
	});

	describe("where it names a path", () => {
		const pathed: readonly TokenRule[] = [DOCS, ...rules];
		const at = (address: string) =>
			ruleFor(pathed, `https://docs.example${address}`);

		it("is the rule for that path and what is under it", () => {
			expect(at("/docs")).toBe(DOCS);
			expect(at("/docs/")).toBe(DOCS);
			expect(at("/docs/a/b?c=d#e")).toBe(DOCS);
		});

		it("is none for the rest of the host", () => {
			expect(at("/")).toBeUndefined();
			expect(at("/doc")).toBeUndefined();
			expect(at("/docsall")).toBeUndefined();
			expect(at("/all/docs")).toBeUndefined();
			expect(at("/Docs")).toBeUndefined();
		});

		it("is none for an address that climbs out, plainly or in escapes", () => {
			expect(at("/docs/../all")).toBeUndefined();
			expect(at("/docs/%2e%2e/all")).toBeUndefined();
			expect(at("/docs/..%2Fall")).toBeUndefined();
			expect(at("/docs/a%5C..%5Call")).toBeUndefined();
			expect(at("/docs\\..\\all")).toBeUndefined();
		});

		it("gives way to a later rule that names the host whole", () => {
			const whole = { host: "docs.example", command: ["whole"] };

			const rule = ruleFor([DOCS, whole], "https://docs.example/all");

			expect(rule).toBe(whole);
		});
	});

	describe("where a browser asks", () => {
		const open: TokenRule = {
			host: "open.example",
			browser: true,
			command: MINT,
		};
		const lent: readonly TokenRule[] = [open, ...rules];

		it("is a rule that says a browser may be lent its token", () => {
			expect(ruleFor(lent, "https://open.example/a", "browser")).toBe(open);
		});

		it("is none for a rule that doesn't say so, which a read still goes by", () => {
			const address = "https://data.example/a";

			expect(ruleFor(lent, address, "browser")).toBeUndefined();
			expect(ruleFor(lent, address, "read")).toBe(rules[1]);
			expect(ruleFor(lent, address)).toBe(rules[1]);
		});

		it("passes over a rule that doesn't say so for a later one that does", () => {
			const reads: TokenRule = { host: "open.example", command: ["reads"] };
			const address = "https://open.example/a";

			expect(ruleFor([reads, open], address, "browser")).toBe(open);
			expect(ruleFor([reads, open], address)).toBe(reads);
		});
	});

	it("is the first where two name the host", () => {
		const two: readonly TokenRule[] = [
			{ host: "pages.example", command: ["first"] },
			...rules,
		];

		expect(ruleFor(two, "https://pages.example/")?.command).toEqual(["first"]);
	});
});
