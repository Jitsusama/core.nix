/**
 * Where a real-model slice sends its requests and with which key, as a
 * machine's own config and the slice's environment tell it: read from
 * made-up configs, with no file, key or proxy.
 */
import { describe, expect, it } from "vitest";
import type { ConfigLoadResult } from "../../../../lib/internal/config/loader.ts";
import { STRAYED } from "../../../../lib/internal/workplace/own-config.ts";
import { STAND_IN_VARIABLE, upstreamOf } from "./soak-upstream.ts";

/** Where the made-up config says it lies. */
const PATH = "/home/tern/.config/pi/agentic-harness.pi/config.json";

/** That place as a pattern holds it, each dot its own. */
const PATH_HELD = PATH.replaceAll(".", "\\.");

/** A config that loaded, holding `sections` and `beside` them. */
function loaded(
	sections: Record<string, unknown>,
	beside: Record<string, unknown> = {},
): () => ConfigLoadResult {
	return () => ({
		ok: true,
		path: PATH,
		config: { version: 1, sections },
		...(Object.keys(beside).length === 0
			? {}
			: { strays: Object.keys(beside), strayValues: beside }),
	});
}

/** A config naming the proxy as `modelProxy`, and `host` as its host section. */
function naming(modelProxy: unknown, host?: unknown) {
	return loaded({
		workplace: { modelProxy },
		...(host === undefined ? {} : { host }),
	});
}

const BASE = "https://models.tideline.example/apis/anthropic";

/** A base of `characters` in all, in the shape read. */
const baseOf = (characters: number): string => {
	const opening = "https://models.tideline.example/";
	return `${opening}${"a".repeat(characters - opening.length)}`;
};

describe("where a real-model slice sends its requests", () => {
	it("is the base this machine's own config names, as it is written", () => {
		expect(
			upstreamOf("kestrel", { PI_PROXY_API_KEY: "the-key" }, naming(BASE)),
		).toEqual({ baseUrl: BASE, key: "the-key", model: "kestrel" });
		expect(
			upstreamOf(
				"kestrel",
				{ PI_PROXY_API_KEY: "the-key" },
				naming("https://models.tideline.example"),
			).baseUrl,
		).toBe("https://models.tideline.example");
		expect(
			upstreamOf(
				"kestrel",
				{ PI_PROXY_API_KEY: "the-key" },
				naming(baseOf(2048)),
			).baseUrl,
			"the longest base taken is taken",
		).toHaveLength(2048);
	});

	it("refuses, naming the setting and the file, where the config names none", () => {
		expect(() =>
			upstreamOf("kestrel", { PI_PROXY_API_KEY: "the-key" }, loaded({})),
		).toThrow(
			`usage: --real needs the base it sends each request to, and ${PATH} names none: set sections.workplace.modelProxy there`,
		);
	});

	it.each([
		["over plain http", "http://models.tideline.example"],
		["with a port", "https://models.tideline.example:8443"],
		// Each of the next three reads back letter for letter, so only
		// the rule that names it refuses it.
		["with a port and a path", "https://models.tideline.example:8443/apis"],
		["with a user", "https://osprey@models.tideline.example/apis"],
		["with a user's key", "https://osprey:skiff@models.tideline.example/apis"],
		["with a key and no user", "https://:skiff@models.tideline.example/apis"],
		["one character past the longest taken", baseOf(2049)],
		["with a query", "https://models.tideline.example/apis?to=shoal"],
		["with a fragment", "https://models.tideline.example/apis#shoal"],
		// A closing ? or # parses as none at all, and would be sent on
		// before the path each request adds.
		["with an empty query", "https://models.tideline.example/apis?"],
		["with an empty fragment", "https://models.tideline.example/apis#"],
		["with an empty query and no path", "https://models.tideline.example?"],
		["with a closing slash", "https://models.tideline.example/apis/"],
		["with a closing slash and no path", "https://models.tideline.example/"],
		["with its host in capitals", "https://Models.Tideline.Example"],
		["climbing back up its path", "https://models.tideline.example/a/../b"],
		["with no host", "https://"],
		["as a list", [BASE]],
	])(
		"refuses a base written %s, saying the shape and none of it",
		(_how, written) => {
			let refusal = "a base was taken";
			try {
				upstreamOf("kestrel", { PI_PROXY_API_KEY: "the-key" }, naming(written));
			} catch (error) {
				refusal = error instanceof Error ? error.message : String(error);
			}

			expect(refusal).toMatch(
				/^usage: --real can't tell where to send its requests: the workplace section of .*config\.json isn't in the shape read, where modelProxy, spelt so, is .*Mend it there, then run again\.$/u,
			);
			// Two rows hold a key, and each a host: the shape is said in
			// fixed words, with nothing of what was written.
			expect(refusal).not.toMatch(/skiff|osprey|tideline/iu);
		},
	);

	it("refuses a key spelt another way rather than read a machine told none", () => {
		expect(() =>
			upstreamOf(
				"kestrel",
				{ PI_PROXY_API_KEY: "the-key" },
				loaded({ workplace: { ModelProxy: BASE } }),
			),
		).toThrow(/isn't in the shape read, where modelProxy, spelt so, is/u);
	});

	it("refuses a section written beside sections, where nothing reads it", () => {
		expect(() =>
			upstreamOf(
				"kestrel",
				{ PI_PROXY_API_KEY: "the-key" },
				loaded({}, { workplace: { modelProxy: BASE } }),
			),
		).toThrow(/workplace is written beside "sections" in .*, not in it/u);
	});

	it("refuses a config reached out of the home's settings, in that reader's words", () => {
		expect(() =>
			upstreamOf("kestrel", { PI_PROXY_API_KEY: "the-key" }, () => ({
				ok: false,
				path: PATH,
				how: "read",
				error: STRAYED,
			})),
		).toThrow(
			`usage: --real can't tell where to send its requests: ${STRAYED}`,
		);
	});

	it("refuses a config that didn't load without quoting it", () => {
		expect(() =>
			upstreamOf("kestrel", { PI_PROXY_API_KEY: "the-key" }, () => ({
				ok: false,
				path: PATH,
				how: "parse",
				error: "Unexpected token s in JSON: sk-osprey",
			})),
		).toThrow(
			new RegExp(
				`^usage: --real can't tell where to send its requests: ${PATH_HELD} couldn't be read\\. Mend it there, then run again\\.$`,
				"u",
			),
		);
	});
});

describe("the key a real-model slice sends", () => {
	const own = naming(BASE, { keyVariables: ["SHOAL_KEY", "SKIFF_KEY"] });

	/** The key a slice with `env` sends on the machine `config` describes. */
	const keyOf = (env: Record<string, string>, config = own) =>
		upstreamOf("kestrel", env, config).key;

	/** What a slice with `env` is refused by, on the machine `config` describes. */
	const refusalOf = (
		env: Record<string, string>,
		config: () => ConfigLoadResult,
	): string => {
		try {
			keyOf(env, config);
		} catch (error) {
			return error instanceof Error ? error.message : String(error);
		}
		return "a key was taken";
	};

	// The host renews its own and a launcher's may have gone stale, so
	// a slice that took the launcher's first would send a key the host
	// under test never would.
	it("is the harness's own where that is set, as the machine's host takes it", () => {
		expect(
			keyOf({
				SHOAL_KEY: "shoal",
				SKIFF_KEY: "skiff",
				PI_PROXY_API_KEY: "own",
			}),
		).toBe("own");
	});

	it("is then the bearer in the header the host renews, ahead of a launcher's", () => {
		expect(
			keyOf({ PI_PROXY_AUTH_HEADER: "Bearer tern", SHOAL_KEY: "shoal" }),
		).toBe("tern");
	});

	it("is then the first set of the variables the host section names, in their order", () => {
		expect(keyOf({ SHOAL_KEY: "shoal", SKIFF_KEY: "skiff" })).toBe("shoal");
		expect(keyOf({ SHOAL_KEY: "", SKIFF_KEY: " skiff " })).toBe("skiff");
	});

	// pi takes a value opening with ! as a command to run for a key:
	// sent on as the key, a person's command line would leave the
	// machine.
	it("is never a command for a key", () => {
		expect(
			keyOf({ PI_PROXY_API_KEY: "!osprey --print-key", SKIFF_KEY: "skiff" }),
		).toBe("skiff");
		expect(() => keyOf({ PI_PROXY_API_KEY: "!osprey --print-key" })).toThrow(
			"as the key itself and not a command for one",
		);
		expect(
			refusalOf({ PI_PROXY_API_KEY: "!osprey --print-key" }, own),
		).not.toContain("osprey");
	});

	// fetch refuses a header's value that holds a line break, a
	// carriage return or a NUL in words that say the value, and those
	// words would reach the slice's log: such a key is refused here
	// first, and none of it said. A space or a letter of another
	// script fetch would send, and is refused as a slip all the same.
	it.each([
		["a line break inside it", "sk-osprey\nkestrel"],
		["a carriage return inside it", "sk-osprey\rkestrel"],
		["a NUL inside it", "sk-osprey\u0000kestrel"],
		["a space inside it", "sk-osprey kestrel"],
		["a character no key holds", "sk-osprey\u00e9kestrel"],
	])(
		"refuses a key with %s, saying where it was held and none of it",
		(_how, key) => {
			const refusal = refusalOf({ PI_PROXY_API_KEY: key }, own);

			expect(refusal).toBe(
				"usage: --real holds a key, in the first of PI_PROXY_API_KEY or a bearer in PI_PROXY_AUTH_HEADER or SHOAL_KEY or SKIFF_KEY to hold one, that is no single line of plain characters: a line break, a space or a character no key holds is inside it, as when more than the key was released. Release the key alone there, as one line.",
			);
		},
	);

	// The rule refuses by shape, and one drawn too narrow would refuse
	// every key a gateway gives: each mark a key is written with is
	// taken.
	it.each([
		["dashes and underscores", "tern-Kestrel_osprey-9"],
		["the marks of a base64 value", "c2tpZmY+b3NwcmV5/dGVybg=="],
		["dots, as a signed token has", "eyJ0ZXJu.eyJza2lmZg.c2hvYWw"],
		["marks from either end of the plain characters", "#skiff~"],
	])("takes a key written with %s whole", (_how, key) => {
		expect(keyOf({ SKIFF_KEY: key })).toBe(key);
	});

	it("refuses, naming each place it looked in, where none holds a key", () => {
		expect(() => keyOf({})).toThrow(
			"usage: --real needs the key its requests carry, in PI_PROXY_API_KEY or a bearer in PI_PROXY_AUTH_HEADER or SHOAL_KEY or SKIFF_KEY, as the key itself and not a command for one: release it to this command, never to a file.",
		);
	});

	it("looks in none of a launcher's variables where the host section names none", () => {
		expect(() => keyOf({ SHOAL_KEY: "x" }, naming(BASE))).toThrow(
			"in PI_PROXY_API_KEY or a bearer in PI_PROXY_AUTH_HEADER, as the key itself",
		);
	});

	// A slip in the host section would otherwise read as a machine that
	// named no variable, and send its reader to release a key it holds.
	// The likeliest slip is a key written where its variable's name
	// goes, so what was written is counted and never said.
	it("says how many variables the host section names that the host won't take, never what was written", () => {
		const refusal = refusalOf(
			{ SHOAL: "shoal" },
			naming(BASE, { keyVariables: ["SKIFF_KEY", "sk-osprey-kestrel"] }),
		);

		expect(refusal).toMatch(
			new RegExp(
				`never to a file\\. The host section of ${PATH_HELD} names 1 in keyVariables that the host won't take, so it isn't looked in: each name there is to be a variable's, not one of the harness's own, which start PI_, and to say it holds a credential, as one ending _KEY or TOKEN does, never a key itself\\. Mend it there\\.$`,
				"u",
			),
		);
		expect(refusal).not.toContain("sk-osprey-kestrel");
	});

	// The host refuses a name three ways, each here once: one of the
	// harness's own, one that is no variable's name and one that
	// doesn't say it holds a credential. A name of the harness's own,
	// ending as a credential's does, is one a reader told only the
	// last would find nothing to mend in. An entry that is no name
	// at all is counted with them.
	it("counts each name the host won't take, one of the harness's own among them", () => {
		expect(
			refusalOf(
				{},
				naming(BASE, {
					keyVariables: ["SKIFF_KEY", "PI_SHOAL_KEY", "kestrel key", "TERN", 7],
				}),
			),
		).toContain(
			"names 4 in keyVariables that the host won't take, so they aren't looked in: each name there is to be a variable's, not one of the harness's own, which start PI_,",
		);
	});

	it.each([
		["a word", "shoal"],
		["a list", ["SHOAL_KEY"]],
		["nothing", null],
	])(
		"says a host section written as %s is no object, naming none of it",
		(_how, host) => {
			const refusal = refusalOf({}, naming(BASE, host));

			expect(refusal).toMatch(
				new RegExp(
					`never to a file\\. The host section of ${PATH_HELD} is written as no object, the one shape the host reads it in, so no variable it names is looked in\\. Mend it there\\.$`,
					"u",
				),
			);
			expect(refusal).not.toMatch(/shoal/iu);
		},
	);

	it("says a list of key variables in no shape the host reads", () => {
		expect(
			refusalOf({}, naming(BASE, { keyVariables: "sk-osprey-kestrel" })),
		).toMatch(
			new RegExp(
				`never to a file\\. The host section of ${PATH_HELD} names its keyVariables in no shape the host reads, a list of variables' names, so none of them is looked in\\. Mend it there\\.$`,
				"u",
			),
		);
	});

	// A host with no key held runs the launcher's command for one, so
	// a machine that names one is told where its key comes from.
	it("says a machine's key command is where a key comes from, never the command", () => {
		const refusal = refusalOf(
			{},
			loaded({
				workplace: { modelProxy: BASE, tokenCommand: ["skiff", "print-key"] },
			}),
		);

		expect(refusal).toMatch(
			new RegExp(
				`never to a file\\. A host on this machine gets one by the command sections\\.workplace\\.tokenCommand names in ${PATH_HELD}\\.$`,
				"u",
			),
		);
		expect(refusal).not.toContain("skiff");
	});

	// The host's own reader refuses a command in another shape, and
	// one with a second spelling beside it: a reader sent to a command
	// nothing runs is sent nowhere.
	it.each([
		["as one line", { tokenCommand: "skiff print-key" }],
		["as nothing", { tokenCommand: null }],
		["by a path from where it stands", { tokenCommand: ["./skiff"] }],
		[
			"beside a second spelling",
			{ tokenCommand: ["skiff"], tokenCommands: ["skiff"] },
		],
	])(
		"says nothing of a key command written %s, which the host won't run",
		(_how, told) => {
			expect(
				refusalOf({}, loaded({ workplace: { modelProxy: BASE, ...told } })),
			).toMatch(/never to a file\.$/u);
		},
	);

	// A slip elsewhere in the host section hides no key variable, and
	// one named twice, or the harness's own named again, is no slip.
	it("says nothing of a host section whose key variables the host takes whole", () => {
		expect(
			refusalOf(
				{},
				naming(BASE, {
					keyVariables: ["SHOAL_KEY", "SHOAL_KEY", "PI_PROXY_API_KEY"],
					launchSettingsVariable: "SHOAL_KEY",
					collectWhenQuiet: "no",
				}),
			),
		).toMatch(/never to a file\.$/u);
	});
});

describe("a stand-in for the upstream, on this machine", () => {
	/** A config whose reading fails the case: a stand-in asks nothing of it. */
	const unread = (): ConfigLoadResult => {
		throw new Error("the machine's config was read for a stand-in");
	};

	it("takes every request, with a made-up key and never the environment's", () => {
		expect(
			upstreamOf(
				"kestrel",
				{
					[STAND_IN_VARIABLE]: "http://127.0.0.1:4000",
					PI_PROXY_API_KEY: "own",
				},
				unread,
			),
		).toEqual({
			baseUrl: "http://127.0.0.1:4000",
			key: "stand-in-key",
			model: "kestrel",
		});
	});

	it.each([
		["another machine", "http://tideline.example:4000"],
		[
			"a name that only starts as this machine's",
			"http://127.0.0.1.tideline.example:4000",
		],
		["https", "https://127.0.0.1:4000"],
		["no port", "http://127.0.0.1"],
		["a path", "http://127.0.0.1:4000/apis"],
		["nothing", ""],
	])(
		"refuses one naming %s rather than send anything there",
		(_what, named) => {
			expect(() =>
				upstreamOf(
					"kestrel",
					{ [STAND_IN_VARIABLE]: named, PI_PROXY_API_KEY: "own" },
					naming(BASE),
				),
			).toThrow(
				`usage: ${STAND_IN_VARIABLE} names a stand-in only as http://127.0.0.1:PORT: name it so, or unset it`,
			);
		},
	);
});
