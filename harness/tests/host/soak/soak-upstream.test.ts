/**
 * Where a real-model slice sends its requests and with which key, as a
 * machine's own config and the slice's environment tell it: read from
 * made-up configs, with no file, key or proxy.
 */
import { describe, expect, it } from "vitest";
import type { ConfigLoadResult } from "../../../lib/internal/config/loader.ts";
import { STRAYED } from "../../../lib/internal/workplace/own-config.ts";
import { STAND_IN_VARIABLE, upstreamOf } from "./soak-upstream.ts";

/** Where the made-up config says it lies. */
const PATH = "/home/tern/.config/pi/agentic-harness.pi/config.json";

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
		["with a user", "https://osprey@models.tideline.example"],
		["with a query", "https://models.tideline.example/apis?to=shoal"],
		["with a fragment", "https://models.tideline.example/apis#shoal"],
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
			/^usage: --real can't tell where to send its requests: .*couldn't be read\. Mend it there, then run again\.$/u,
		);
	});
});

describe("the key a real-model slice sends", () => {
	it("is the first set of the variables the host section names, then the harness's own", () => {
		const own = naming(BASE, { keyVariables: ["SHOAL_KEY", "SKIFF_KEY"] });
		expect(
			upstreamOf(
				"kestrel",
				{ SKIFF_KEY: "skiff", PI_PROXY_API_KEY: "own" },
				own,
			).key,
		).toBe("skiff");
		expect(
			upstreamOf(
				"kestrel",
				{ SHOAL_KEY: "", SKIFF_KEY: "", PI_PROXY_API_KEY: "own" },
				own,
			).key,
		).toBe("own");
	});

	it("refuses, naming each variable it looked in, where none holds a key", () => {
		expect(() =>
			upstreamOf("kestrel", {}, naming(BASE, { keyVariables: ["SHOAL_KEY"] })),
		).toThrow(
			"usage: --real needs the key its requests carry, in SHOAL_KEY or PI_PROXY_API_KEY: release it to this command, never to a file",
		);
	});

	it("looks in the harness's own variable alone where the host section names none", () => {
		expect(() =>
			upstreamOf("kestrel", { SHOAL_KEY: "x" }, naming(BASE)),
		).toThrow("in PI_PROXY_API_KEY: release it");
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
