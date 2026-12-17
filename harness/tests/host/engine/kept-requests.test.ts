/**
 * A refused request names the key it went with as the host asks for a
 * fresh one: the host's key may have been resolved again since that
 * request was sent, and a refusal of the older one says nothing of it.
 */
import { expect, it } from "vitest";
import type {
	EngineKey,
	EngineOptions,
} from "../../../host/engine/contract.ts";
import { keptRequests } from "../../../host/engine/kept-requests.ts";
import type { PiSessions } from "../../../host/engine/pi-session.ts";
import type { AssistantMessage } from "../../../host/engine/pi-types.ts";

/** A request's error as a provider says the gateway's refusal of a key. */
const REFUSAL = {
	errorMessage: "401 Unauthorized: the key has expired",
} as AssistantMessage;

/** The requests of a host whose key is whatever `keys` gives next, and what was said refused. */
function requestsOn(keys: string[]) {
	const refused: (string | undefined)[] = [];
	const key: EngineKey = {
		inherited: false,
		current: () => Promise.resolve(keys.shift() ?? "no-key-left"),
		refused: (one?: string) => {
			refused.push(one);
		},
	};
	// Only what a request's environment and a refusal read: no
	// conversation is built and no warm is sent.
	const engine = {
		stateDir: "/nonexistent",
		env: {},
		key,
		host: {
			keyVariables: ["PI_PROXY_API_KEY"],
			hostReads: () => ({}),
			holds: () => undefined,
			env: () => ({ snapshot: () => ({}) }),
		},
	} as unknown as EngineOptions;
	const requests = keptRequests({
		engine,
		sessions: {} as PiSessions,
		report: () => {},
	});
	return { requests, refused };
}

it("names the key a conversation's request went with as it says the gateway refused it", async () => {
	const { requests, refused } = requestsOn(["first-key", "second-key"]);
	const first = await requests.requestEnv("kestrel");
	expect(first.PI_PROXY_API_KEY).toBe("first-key");
	// Another conversation's request has the key resolved again.
	const second = await requests.requestEnv("osprey");
	expect(second.PI_PROXY_API_KEY).toBe("second-key");

	expect(
		await requests.renewed(REFUSAL, "kestrel"),
		"the request goes once more, on the key held by now",
	).toBe(true);
	expect(refused, "the key refused is the one its request carried").toEqual([
		"first-key",
	]);

	expect(
		await requests.renewed(REFUSAL, "osprey"),
		"a refusal of the key held has its request sent again too",
	).toBe(true);
	expect(refused).toEqual(["first-key", "second-key"]);
});

it("names no key for a refusal of no conversation it sent a request for", async () => {
	const { requests, refused } = requestsOn(["first-key"]);
	await requests.requestEnv("kestrel");
	requests.forget("kestrel");

	expect(
		await requests.renewed(REFUSAL, "kestrel"),
		"a forgotten conversation's refusal still asks for a fresh key",
	).toBe(true);
	expect(
		await requests.renewed(REFUSAL),
		"a refusal of no conversation still asks for a fresh key",
	).toBe(true);
	expect(refused).toEqual([undefined, undefined]);
});
