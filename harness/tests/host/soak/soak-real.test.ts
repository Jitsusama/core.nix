/**
 * The real-model slice's pass-through, against a local server standing
 * in for the upstream: what goes on, what comes back, what counts as a
 * refusal, and how its records compare by shape. No key and no model.
 */
import { createServer, type IncomingHttpHeaders, type Server } from "node:http";
import { afterEach, describe, expect, it, vi } from "vitest";
import { isRecord } from "../../../lib/internal/record.ts";
import { firstAskOf, soakProvider } from "./soak-provider.ts";
import {
	ANSWER_CUT_OFF,
	CUT_OFF,
	KEY_SAID_BACK,
	keyless,
	passOn,
	READ_CHARACTERS,
	type Refusal,
	SOAK_RULES,
	shapeOf,
	throughBody,
	throughHeaders,
	UNTRIED,
	type Upstream,
	usageOf,
	whyUnsent,
} from "./soak-real.ts";

/** What the stand-in proxy saw of one request. */
interface Seen {
	readonly headers: IncomingHttpHeaders;
	readonly body: unknown;
}

const servers: Server[] = [];

afterEach(async () => {
	vi.unstubAllGlobals();
	for (const server of servers.splice(0)) {
		server.closeAllConnections();
		await new Promise((done) => server.close(done));
	}
});

/** Listen on a free port with `handler`, returning its base. */
async function listening(
	handler: Parameters<typeof createServer>[1],
): Promise<string> {
	const server = createServer(handler);
	servers.push(server);
	await new Promise<void>((done) => server.listen(0, "127.0.0.1", done));
	const address = server.address();
	if (address === null || typeof address === "string")
		throw new Error("The stand-in has no port");
	return `http://127.0.0.1:${address.port}`;
}

/** A stand-in proxy answering every request with `status` and `body`, recording what it saw. */
async function proxy(
	status: number,
	body: string,
): Promise<{ readonly base: string; readonly seen: Seen[] }> {
	const seen: Seen[] = [];
	const base = await listening(async (request, response) => {
		let raw = "";
		for await (const chunk of request) raw += String(chunk);
		seen.push({ headers: request.headers, body: JSON.parse(raw) });
		response.writeHead(status, { "content-type": "text/event-stream" });
		response.end(body);
	});
	return { base, seen };
}

/** The soak's side: every request passed on to `upstream`, each refusal kept. */
async function soakSide(
	upstream: Upstream,
): Promise<{ readonly base: string; readonly refusals: Refusal[] }> {
	const refusals: Refusal[] = [];
	const base = await listening(async (request, response) => {
		let raw = "";
		for await (const chunk of request) raw += String(chunk);
		const refused = await passOn(
			JSON.parse(raw),
			request.headers,
			upstream,
			response,
			"c0-t1",
		);
		if (refused) refusals.push(refused);
	});
	return { base, refusals };
}

/** Ask the soak's side as pi would, with the soak's own stand-in key. */
function asked(base: string, signal?: AbortSignal): Promise<Response> {
	return fetch(`${base}/v1/messages`, {
		method: "POST",
		headers: {
			"x-api-key": "local-soak-no-secret",
			"anthropic-version": "2023-06-01",
			authorization: "Bearer local-soak-no-secret",
		},
		body: JSON.stringify({
			model: "mock",
			system: "pi's own",
			messages: [{ role: "user", content: "soak c0-t1 echo, please" }],
		}),
		signal,
	});
}

describe("a real-model request, as it goes on", () => {
	it("goes as the slice's model, with the soak's rules after pi's system prompt", () => {
		const messages = [{ role: "user", content: "soak c0-t1 echo, please" }];
		const rules = { type: "text", text: SOAK_RULES };
		expect(
			throughBody({ model: "mock", system: "pi's", messages }, "haiku"),
		).toEqual({
			model: "haiku",
			system: [{ type: "text", text: "pi's" }, rules],
			messages,
		});
		const cached = { type: "text", text: "pi's", cache_control: {} };
		expect(throughBody({ system: [cached] }, "haiku").system).toEqual([
			cached,
			rules,
		]);
		expect(throughBody({}, "haiku").system).toEqual([rules]);
	});

	it("carries pi's version and betas, and the upstream's key in place of the soak's", () => {
		expect(
			throughHeaders(
				{
					"x-api-key": "local-soak-no-secret",
					authorization: "Bearer local-soak-no-secret",
					"anthropic-version": "2023-06-01",
					"anthropic-beta": "fine-grained-tool-streaming",
					host: "127.0.0.1",
				},
				"the-key",
			),
		).toEqual({
			"content-type": "application/json",
			"x-api-key": "the-key",
			"anthropic-version": "2023-06-01",
			"anthropic-beta": "fine-grained-tool-streaming",
		});
	});
});

describe("a real-model answer, as it comes back", () => {
	it("streams the upstream's answer back as it came", async () => {
		const events = "event: message_stop\ndata: {}\n\n";
		const upstream = await proxy(200, events);
		const side = await soakSide({
			baseUrl: upstream.base,
			key: "the-key",
			model: "haiku",
		});
		const answer = await asked(side.base);
		expect(await answer.text()).toBe(events);
		expect(side.refusals).toEqual([]);
		const [seen] = upstream.seen;
		expect(seen?.headers["x-api-key"]).toBe("the-key");
		expect(seen?.headers.authorization).toBeUndefined();
		expect(isRecord(seen?.body) ? seen.body.model : undefined).toBe("haiku");
	});

	it("counts what the upstream refused, with the start of what it said", async () => {
		const said = '{"error":{"message":"tool_result without tool_use"}}';
		const upstream = await proxy(400, said);
		const side = await soakSide({
			baseUrl: upstream.base,
			key: "the-key",
			model: "haiku",
		});
		const answer = await asked(side.base);
		expect(answer.status, "pi sees the refusal as it came").toBe(400);
		expect(side.refusals).toEqual([{ tag: "c0-t1", status: 400, said }]);
	});

	// A gateway may say back the key it refused. What it said goes to
	// the slice's log and report, and to the conversation pi keeps.
	it("keeps a key the upstream says back out of the refusal and out of what pi is handed", async () => {
		const key = "sk-osprey-kestrel";
		const upstream = await proxy(
			401,
			`{"error":{"message":"no such key: ${key}, sent as ${key}"}}`,
		);
		const side = await soakSide({
			baseUrl: upstream.base,
			key,
			model: "haiku",
		});

		const answer = await asked(side.base);

		const kept = `{"error":{"message":"no such key: ${KEY_SAID_BACK}, sent as ${KEY_SAID_BACK}"}}`;
		expect(answer.status).toBe(401);
		expect(await answer.text(), "what pi is handed").toBe(kept);
		expect(side.refusals).toEqual([{ tag: "c0-t1", status: 401, said: kept }]);
	});

	// The refusal is cut to its start: a key lying across the cut is
	// taken out whole first, and no part of it is left.
	it("takes a key said back out before it cuts the refusal to its start", async () => {
		const key = "sk-osprey-kestrel";
		const upstream = await proxy(401, `${"x".repeat(495)}${key} tern`);
		const side = await soakSide({
			baseUrl: upstream.base,
			key,
			model: "haiku",
		});

		await asked(side.base);

		expect(side.refusals[0]?.said).toBe(
			`${"x".repeat(495)}${KEY_SAID_BACK}`.slice(0, 500),
		);
		expect(side.refusals[0]?.said).not.toContain("sk-os");
	});

	// A gateway that answers in JSON escapes a quote, a backslash or a
	// slash of the key it says back, and pi reads the escapes back to
	// the key itself.
	it("keeps a key a JSON refusal spells with escapes out of what pi reads back", async () => {
		const key = 'tern"osprey\\kestrel/9';
		const upstream = await proxy(
			401,
			// The marks outside the key are escaped too, and are handed on
			// as they were spelt, or pi reads other words than were said.
			JSON.stringify({ error: { message: `no "such" key\\: ${key}` } }),
		);
		const side = await soakSide({
			baseUrl: upstream.base,
			key,
			model: "haiku",
		});

		const answer = await asked(side.base);

		const handed: unknown = JSON.parse(await answer.text());
		expect(handed).toEqual({
			error: { message: `no "such" key\\: ${KEY_SAID_BACK}` },
		});
		expect(side.refusals[0]?.said).not.toContain("osprey");
	});

	// Each row is a way a gateway says a key back; the last three are
	// what the scrub leaves, so its reach is held from both sides. The
	// rows before those, from the percent on, are keys whose own
	// characters spell an escape, and the places a row may begin and
	// end: each is read whole only where a character may be read
	// either way, as it stands or as its escape spells it.
	it.each([
		[
			"a slash behind a backslash",
			"tern/osprey/kestrel",
			"key tern\\/osprey\\/kestrel.",
			`key ${KEY_SAID_BACK}.`,
		],
		[
			"a mark by its code, in small digits",
			"tern<osprey&kestrel",
			"key tern\\u003cosprey\\u0026kestrel.",
			`key ${KEY_SAID_BACK}.`,
		],
		[
			"a mark by its code, in capitals",
			"tern+osprey'kestrel",
			"key tern\\u002Bosprey\\u0027kestrel.",
			`key ${KEY_SAID_BACK}.`,
		],
		[
			"a URL's spelling",
			"tern+osprey/kestrel=9",
			"key=tern%2Bosprey%2fkestrel%3D9&as=skiff",
			`key=${KEY_SAID_BACK}&as=skiff`,
		],
		[
			"its opening and its end, the middle left out",
			"tern-osprey-kestrel-shoal",
			"key tern-osp...el-shoal refused",
			`key ${KEY_SAID_BACK}...${KEY_SAID_BACK} refused`,
		],
		[
			"a percent and two digits that are the key's own",
			"tern%41osprey",
			"key tern%41osprey.",
			`key ${KEY_SAID_BACK}.`,
		],
		[
			"a percent and two digits of its own, a long row after them",
			"tern%41osprey-kestrel",
			"key tern%41osprey-kestrel.",
			`key ${KEY_SAID_BACK}.`,
		],
		[
			"two such of its own with a slash behind a backslash between",
			"ab%41cd/e%42gh",
			'{"error":"no key ab%41cd\\/e%42gh"}',
			`{"error":"no key ${KEY_SAID_BACK}"}`,
		],
		[
			"one such of its own beside a quote behind a backslash",
			'ab%41cd"ef',
			'{"error":"no key ab%41cd\\"ef"}',
			`{"error":"no key ${KEY_SAID_BACK}"}`,
		],
		// The walk stands at two places after the percent, and each of
		// these two needs the other one.
		[
			"a percent's own code after it, as it stands",
			"a%25bcdefg",
			"key a%25bcdefg.",
			`key ${KEY_SAID_BACK}.`,
		],
		[
			"a percent's own code after it, the percent spelt by it",
			"a%25bcdefg",
			"key a%2525bcdefg.",
			`key ${KEY_SAID_BACK}.`,
		],
		[
			"its first character behind a backslash, none of which is left",
			"/osprey-tern",
			"key \\/osprey-tern.",
			`key ${KEY_SAID_BACK}.`,
		],
		[
			"its last character an escaped backslash, both halves taken",
			"osprey-tern\\",
			"key osprey-tern\\\\ refused",
			`key ${KEY_SAID_BACK} refused`,
		],
		[
			"an escaped backslash just before it, which stays a pair",
			"(osprey-tern",
			'{"error":"no key \\\\(osprey-tern"}',
			`{"error":"no key \\\\${KEY_SAID_BACK}"}`,
		],
		[
			"an escaped backslash whole before it, which gains no third",
			"u0041-osprey",
			"no key \\\\u0041-osprey.",
			`no key \\\\${KEY_SAID_BACK}.`,
		],
		[
			"seven of its characters, which are left",
			"tern-osprey-kestrel-shoal",
			"key tern-os... refused",
			"key tern-os... refused",
		],
		[
			"a part of a key shorter than eight, which is left",
			"osprey",
			"key ospre refused, osprey sent",
			`key ospre refused, ${KEY_SAID_BACK} sent`,
		],
		["no key at all", "", "key refused", "key refused"],
	])(
		"keeps a key from a refusal that says it back by %s",
		(_how, key, said, kept) => {
			expect(keyless(said, key)).toBe(kept);
		},
	);

	// A gateway that sends a refusal's head and hangs up mid-words
	// would otherwise end the soak, some way into a paid run.
	it("counts a refusal cut off before its end, in fixed words", async () => {
		const baseUrl = await listening(async (request, response) => {
			for await (const _chunk of request) {
				// Read to its end, so the close below is a clean one.
			}
			response.writeHead(502, { "content-length": "400" });
			response.write("the shoal is ", () => response.destroy());
		});
		const side = await soakSide({ baseUrl, key: "the-key", model: "haiku" });

		const answer = await asked(side.base);

		expect(answer.status).toBe(502);
		expect(await answer.text(), "what pi is handed").toBe(CUT_OFF);
		expect(side.refusals).toEqual([
			{ tag: "c0-t1", status: 502, said: CUT_OFF },
		]);
	});

	// A gateway's error page is no API's refusal, and every character
	// read is weighed against the key's on the soak's one loop.
	it("reads no more of a refusal for a key than its bound, and hands on no more", async () => {
		const key = "tern-osprey-kestrel";
		const page = `${"s".repeat(READ_CHARACTERS - 4)}${key} and the shoal`;
		const upstream = await proxy(502, page);
		const side = await soakSide({
			baseUrl: upstream.base,
			key,
			model: "haiku",
		});

		const answer = await asked(side.base);

		// Four of the key's characters stand before the bound: fewer
		// than the eight that are taken out, so they are handed on.
		expect(await answer.text(), "what pi is handed").toBe(
			`${"s".repeat(READ_CHARACTERS - 4)}tern`,
		);
	});

	// The upstream holds its port and hangs up on what it is sent, so
	// no other test's server can answer in its place. A port fetch
	// itself won't try, as port 1 is, never reaches the network. It
	// reads the request to its end first; a socket closed over words
	// unread is reset, and either is the network's own word.
	it("counts an upstream that gave no answer as a refusal of no status, in the network's words", async () => {
		const baseUrl = await listening(async (request) => {
			for await (const _chunk of request) {
				// Read to its end before the hang-up.
			}
			request.socket.destroy();
		});
		const side = await soakSide({ baseUrl, key: "the-key", model: "haiku" });

		const answer = await asked(side.base);

		expect(answer.status).toBe(502);
		expect(side.refusals).toEqual([
			{
				tag: "c0-t1",
				status: 0,
				said: expect.stringMatching(
					/^fetch failed: (other side closed|read ECONNRESET)$/u,
				),
			},
		]);
	});

	// No cause of fetch's is known to quote a header's value once the
	// request is tried; one that did would be kept from the log too.
	it("keeps a key the network's own words hold out of a request tried and unanswered", async () => {
		const key = "sk-osprey-kestrel";
		const real = globalThis.fetch;
		vi.stubGlobal("fetch", (...told: Parameters<typeof fetch>) =>
			String(told[0]).startsWith("http://tern.invalid")
				? Promise.reject(
						new TypeError("fetch failed", {
							cause: new Error(`no route for ${key}`),
						}),
					)
				: real(...told),
		);
		const side = await soakSide({
			baseUrl: "http://tern.invalid",
			key,
			model: "haiku",
		});

		await asked(side.base);

		expect(side.refusals).toEqual([
			{
				tag: "c0-t1",
				status: 0,
				said: `fetch failed: no route for ${KEY_SAID_BACK}`,
			},
		]);
	});

	// fetch refuses a header's value with a line break inside it, and
	// says the value as it does: a refusal is written to the slice's
	// log and its report, where the key never goes.
	it("counts a request fetch wouldn't try in fixed words, saying none of the key", async () => {
		const upstream = await proxy(200, "event: message_stop\ndata: {}\n\n");
		const side = await soakSide({
			baseUrl: upstream.base,
			key: "sk-osprey\nkestrel",
			model: "haiku",
		});

		const answer = await asked(side.base);

		expect(answer.status).toBe(502);
		expect(side.refusals).toEqual([{ tag: "c0-t1", status: 0, said: UNTRIED }]);
		expect(upstream.seen, "nothing was sent").toEqual([]);
	});

	// A host of two addresses fails with a cause of no words that
	// holds each try's, and a cause may hold a code alone.
	it.each([
		[
			"each try's words where the cause made several",
			new AggregateError(
				[
					new Error("connect ECONNREFUSED ::1:4000"),
					new Error("connect ECONNREFUSED 127.0.0.1:4000"),
				],
				"",
			),
			"fetch failed: connect ECONNREFUSED ::1:4000; connect ECONNREFUSED 127.0.0.1:4000",
		],
		[
			"the words of the tries that have some, where one has none",
			new AggregateError(
				[new Error(""), new Error("connect ECONNREFUSED 127.0.0.1:4000")],
				"",
			),
			"fetch failed: connect ECONNREFUSED 127.0.0.1:4000",
		],
		[
			"its code where it has no words",
			Object.assign(new Error(""), { code: "ECONNRESET" }),
			"fetch failed: ECONNRESET",
		],
		[
			"that it says nothing where it has neither",
			new AggregateError([], ""),
			"fetch failed: and its cause says nothing more",
		],
		[
			"that it says nothing where there is none",
			undefined,
			"fetch failed: and its cause says nothing more",
		],
	] as const)(
		"says of a request tried and unanswered %s",
		(_what, cause, said) => {
			expect(whyUnsent(new TypeError("fetch failed", { cause }))).toBe(said);
		},
	);

	it("says fixed words of anything thrown that isn't fetch's own failed try", () => {
		expect(
			whyUnsent(new TypeError('Headers.append: "osprey" is no value')),
		).toBe(UNTRIED);
		expect(whyUnsent("osprey")).toBe(UNTRIED);
	});

	// The key goes where the machine named and nowhere the upstream
	// points: a request followed there would carry it on.
	it("counts a redirect as a refusal, sending nothing where it points", async () => {
		const elsewhere = await proxy(200, "event: message_stop\ndata: {}\n\n");
		const pointing = await listening((_request, response) => {
			response.writeHead(307, { location: `${elsewhere.base}/v1/messages` });
			response.end();
		});
		const side = await soakSide({
			baseUrl: pointing,
			key: "the-key",
			model: "haiku",
		});

		const answer = await asked(side.base);

		expect(answer.status).toBe(502);
		expect(side.refusals).toMatchObject([{ tag: "c0-t1", status: 0 }]);
		expect(
			side.refusals[0]?.said,
			"a base that points elsewhere must not read as a network that is down",
		).toMatch(/^fetch failed: .*redirect/u);
		expect(elsewhere.seen, "nothing may reach where it pointed").toEqual([]);
	});

	it("lets the upstream go when pi aborts, counting nothing", async () => {
		let upstreamGone = () => {};
		const gone = new Promise<void>((done) => {
			upstreamGone = done;
		});
		const base = await listening((request, response) => {
			response.writeHead(200, { "content-type": "text/event-stream" });
			response.write("event: ping\ndata: {}\n\n");
			request.on("close", upstreamGone);
		});
		const side = await soakSide({
			baseUrl: base,
			key: "the-key",
			model: "haiku",
		});
		const abort = new AbortController();
		const answer = await asked(side.base, abort.signal);
		const reader = answer.body?.getReader();
		await reader?.read();
		abort.abort();
		await gone;
		expect(side.refusals).toEqual([]);
	});

	// The soak aborts turns on purpose, and one aborted while a
	// refusal's words still come is no fault of the upstream's.
	it("lets the upstream go when pi aborts as a refusal is read, counting nothing", async () => {
		let upstreamGone = () => {};
		const gone = new Promise<void>((done) => {
			upstreamGone = done;
		});
		const base = await listening((request, response) => {
			response.writeHead(401, { "content-length": "400" });
			response.write("the shoal is ");
			request.on("close", upstreamGone);
		});
		// The soak's side has the refusal's head once its own request to
		// the upstream is answered, and reads its words from then on.
		let headRead = () => {};
		const read = new Promise<void>((done) => {
			headRead = done;
		});
		const real = globalThis.fetch;
		vi.stubGlobal("fetch", async (...told: Parameters<typeof fetch>) => {
			const answer = await real(...told);
			if (String(told[0]).startsWith(base)) headRead();
			return answer;
		});
		const side = await soakSide({
			baseUrl: base,
			key: "the-key",
			model: "haiku",
		});
		const abort = new AbortController();
		const answer = asked(side.base, abort.signal).catch(() => undefined);
		await read;
		abort.abort();
		await gone;
		expect(await answer, "pi's own request ends with its abort").toBe(
			undefined,
		);
		expect(side.refusals).toEqual([]);
	});

	// An answer is on the wire far longer than a refusal, so a gateway
	// that hangs up is likelier to do it here, some way into a paid run.
	it("counts an answer cut off before its end, in fixed words, cutting pi's side too", async () => {
		const baseUrl = await listening(async (request, response) => {
			for await (const _chunk of request) {
				// Read to its end, so the close below is a clean one.
			}
			response.writeHead(200, {
				"content-type": "text/event-stream",
				"content-length": "400",
			});
			response.write("event: ping\ndata: {}\n\n", () => response.destroy());
		});
		const side = await soakSide({ baseUrl, key: "the-key", model: "haiku" });

		const answer = await asked(side.base);

		await expect(
			answer.text(),
			"pi's side ends as the upstream's did, so no half answer reads as a whole one",
		).rejects.toThrow();
		// The failure's own words follow: the network's, held in the next case.
		expect(side.refusals).toEqual([
			{
				tag: "c0-t1",
				status: 200,
				said: expect.stringContaining(
					`${ANSWER_CUT_OFF} Its stream ended saying: `,
				),
			},
		]);
	});

	// The network's words are no place a key is known to lie: the failure's
	// and its cause's are both said, scrubbed and then cut, as a refusal's
	// are. The key is longer than what stands for it and the cause's begins
	// five characters short of the cut, so cut first its start is handed on.
	it("keeps the key from a cut answer's failure and its cause, and hands on their start alone", async () => {
		const key = "tern-osprey-kestrel-shoal-skiff-tideline-kestrel";
		const base = "http://127.0.0.1:9";
		const real = globalThis.fetch;
		const opens = `${ANSWER_CUT_OFF} Its stream ended saying: fell at `;
		const pad = "x".repeat(495 - `${opens}${key}: reset at `.length);
		vi.stubGlobal("fetch", async (...told: Parameters<typeof fetch>) => {
			// By its whole origin: pi's side may be at a port opening the same.
			const to = told[0] instanceof Request ? told[0].url : String(told[0]);
			if (new URL(to).origin !== base) return real(...told);
			const cause = new Error(`reset at ${pad}${key} tern`);
			const body = new ReadableStream<Uint8Array>({
				pull: (controller) =>
					controller.error(new Error(`fell at ${key}`, { cause })),
			});
			return new Response(body, { status: 200 });
		});
		const side = await soakSide({ baseUrl: base, key, model: "haiku" });
		await expect(
			asked(side.base).then((answer) => answer.text()),
			"pi's side is cut too",
		).rejects.toThrow();
		const whole = `${opens}${KEY_SAID_BACK}: reset at ${pad}${KEY_SAID_BACK} tern`;
		expect(key.length).toBeGreaterThan(KEY_SAID_BACK.length);
		expect(side.refusals[0]?.said).toBe(whole.slice(0, 500));
	});
});

describe("the soak's provider, passing requests on", () => {
	const request = (messages: unknown[]) => ({
		method: "POST",
		body: JSON.stringify({ model: "mock", messages }),
	});
	const prompt = { role: "user", content: "soak c0-t3 bash, please" };
	const called = {
		role: "assistant",
		content: [{ type: "tool_use", id: "t", name: "bash", input: {} }],
	};
	const result = {
		role: "user",
		content: [{ type: "tool_result", tool_use_id: "t", content: "ok" }],
	};

	it("holds a turn at its first request, since a real model's rounds aren't the script's", () => {
		expect(firstAskOf([prompt])).toBe("c0-t3");
		expect(firstAskOf([prompt, called, result]), "a later round").toBe(
			undefined,
		);
		expect(
			firstAskOf([
				prompt,
				{ role: "user", content: "soak c0-t3 steered, please" },
			]),
			"a steer's",
		).toBe(undefined);
		expect(
			firstAskOf([
				{ role: "user", content: "/compact soak c0-t4 compact, please" },
			]),
			"a compaction's",
		).toBe(undefined);
	});

	it("answers nothing itself, passing each request on with its turn's tag, and holds its first", async () => {
		const tags: (string | undefined)[] = [];
		const provider = await soakProvider(
			{},
			async (_body, _headers, response, tag) => {
				tags.push(tag);
				response.writeHead(200);
				response.end("passed");
			},
		);
		try {
			provider.hold("c0-t3");
			const first = fetch(
				`${provider.endpoint}/v1/messages`,
				request([prompt]),
			);
			await provider.held("c0-t3", 5000);
			expect(tags, "nothing passed on while held").toEqual([]);
			provider.release("c0-t3");
			expect(await (await first).text()).toBe("passed");
			await fetch(
				`${provider.endpoint}/v1/messages`,
				request([prompt, called, result]),
			);
			expect(tags).toEqual(["c0-t3", "c0-t3"]);
		} finally {
			await provider.close();
		}
	});
});

describe("a real-model slice's records", () => {
	const answer = (text: string, stopReason = "stop") => ({
		type: "message",
		id: "a",
		message: {
			role: "assistant",
			stopReason,
			content: [
				{ type: "thinking", thinking: text },
				{ type: "toolCall", name: "bash", arguments: { command: text } },
			],
			usage: { input: 10, output: 3, cacheRead: 100, cacheWrite: 7 },
		},
	});

	it("compare by shape, not the words a model chooses", () => {
		expect(shapeOf(answer("one way"))).toEqual(shapeOf(answer("another")));
		expect(shapeOf(answer("one way"))).toEqual({
			type: "message",
			role: "assistant",
			stopReason: "stop",
			parts: ["thinking", "toolCall:bash"],
		});
		expect(
			shapeOf(answer("x", "aborted")),
			"how it stopped counts",
		).not.toEqual(shapeOf(answer("x")));
		expect(
			shapeOf({ type: "custom", customType: "journal", data: { a: 1 } }),
		).toEqual({ type: "custom", customType: "journal" });
	});

	it("say how many tokens every answer took", () => {
		expect(usageOf([[answer("a"), { type: "custom" }], [answer("b")]])).toEqual(
			{
				input: 20,
				output: 6,
				cacheRead: 200,
				cacheWrite: 14,
			},
		);
	});
});
