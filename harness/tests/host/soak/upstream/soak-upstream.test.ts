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
	])("refuses a base written %s, saying the shape", (_how, written) => {
		expect(() =>
			upstreamOf("kestrel", { PI_PROXY_API_KEY: "the-key" }, naming(written)),
		).toThrow(
			/^usage: --real can't tell where to send its requests: the workplace section of .*config\.json isn't in the shape read, where modelProxy, spelt so, is .*Mend it there, then run again\.$/u,
		);
	});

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
	it("says a variable the host section names that the host won't take", () => {
		expect(() =>
			keyOf({ SHOAL: "shoal" }, naming(BASE, { keyVariables: ["SHOAL"] })),
		).toThrow(
			new RegExp(
				`never to a file\\. The host section of ${PATH_HELD} names "SHOAL" in keyVariables, which doesn't say by its name that it holds a credential.*, so it isn't looked in: mend it there\\.$`,
				"u",
			),
		);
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
