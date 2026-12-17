/**
 * A session started on a role: the models registered for the roles,
 * the one move onto what the role runs on here, the machine's default
 * where the table names nothing it can ask, and the move on to the
 * next candidate where the first can't be asked at the first call.
 */

import { describe, expect, it } from "vitest";
import {
	ROLE_ENTRY,
	type RolesDeps,
	registerWorkRoles,
	resolvedHere,
	saysCannotAsk,
} from "../../../extensions/model-roles-workflow/started.ts";
import { parseRolesTable, WORK_ROLE_NAMES } from "../../../lib/roles/index.ts";
import { fakePi } from "../../support/fake-pi.ts";
import { endTurn } from "../../support/turn-end.ts";

interface Model {
	provider: string;
	id: string;
}

interface Route {
	model: Model;
	thinkingLevel: string;
}

interface Virtual extends Model {
	thinkingLevels: readonly string[];
	route(request: object, ctx: unknown): Promise<Route>;
}

const ASTRA = { provider: "openai", id: "astra" };
const OPUS = { provider: "anthropic", id: "opus" };
const FABLE = { provider: "anthropic", id: "fable" };
const NEON = { provider: "google", id: "neon" };
const FIND = { provider: "role", id: "find" };

/** A machine's table: finding on Astra then Opus, reports on Fable, nothing else. */
function settled() {
	const parsed = parseRolesTable(
		{
			table: {
				find: ["openai/astra:high", "anthropic/opus:medium"],
				report: ["anthropic/fable"],
			},
		},
		"roles",
	);
	if (!parsed.ok) throw new Error(parsed.error);
	return Promise.resolve({ table: parsed.value });
}

/** How a test's session differs from one with no words and no default. */
interface Given {
	/** The words pi was started with. */
	readonly argv?: readonly string[];
	/** The model the machine's settings start a session on. */
	readonly machine?: Model | (() => never);
	/** The messages the session's branch already holds. */
	readonly branch?: readonly object[];
	/** The models pi refuses to move the session onto. */
	readonly refuses?: readonly Model[];
	/** The level pi started the session at; xhigh where a test names none. */
	readonly startedAt?: string;
}

/** The level pi's own move leaves a session at: its settings' default. */
const SETTINGS_LEVEL = "minimal";

/** A session that can ask `has`, on a machine as `given` says. */
function session(has: readonly Model[], given: Given = {}) {
	const moved: Model[] = [];
	const levels: string[] = [];
	const virtual: Virtual[] = [];
	let level = given.startedAt ?? "xhigh";
	const pi = fakePi({
		registerVirtualModel: ((model: Virtual) => {
			virtual.push(model);
		}) as never,
		// As pi's own: a move sets the level its settings name over the session's.
		setModel: (async (model: Model) => {
			if (given.refuses?.includes(model)) return false;
			moved.push(model);
			level = SETTINGS_LEVEL;
			return true;
		}) as never,
		getThinkingLevel: (() => level) as never,
		setThinkingLevel: ((to: string) => {
			level = to;
			levels.push(to);
		}) as never,
	});
	const deps: RolesDeps = {
		settled,
		argv: () => given.argv ?? [],
		machineDefault: () =>
			typeof given.machine === "function" ? given.machine() : given.machine,
	};
	registerWorkRoles(pi, deps);
	const ctx = (on: Model | undefined) => ({
		model: on,
		cwd: "/work",
		modelRegistry: {
			getAvailable: () => has,
			find: (provider: string, id: string) =>
				has.find((model) => model.provider === provider && model.id === id),
		},
		sessionManager: { getBranch: () => given.branch ?? [] },
	});
	const fire = async (event: string, payload: unknown, to: unknown) => {
		for (const handler of pi.recorded.handlers.get(event) ?? []) {
			await handler(payload, to);
		}
	};
	return {
		pi,
		deps,
		moved,
		levels,
		virtual,
		ctx,
		start: (on: Model) => fire("session_start", {}, ctx(on)),
		/** What the role `id` routes a request to, made as `request` says. */
		route: (id: string, request: object = {}) => {
			const model = virtual.find((one) => one.id === id);
			if (model === undefined) throw new Error(`no role ${id} registered`);
			return model.route(
				{ thinkingLevel: "xhigh", reason: "user", ...request },
				ctx(FIND),
			);
		},
		/** A turn that ended in `error`, or answered where none is given. */
		turn: (error?: string) =>
			endTurn(
				fire,
				{
					message: {
						stopReason: error === undefined ? "stop" : "error",
						...(error === undefined ? {} : { errorMessage: error }),
					},
				},
				ctx(undefined),
				{ boundary: true },
			),
	};
}

const REFUSED = "Connection error.: connect ECONNREFUSED 127.0.0.1:1";
const ANSWER = { type: "message", message: { role: "assistant" } };

describe("roles as models", () => {
	it("registers every role under the provider role, at any effort", () => {
		const { virtual } = session([FABLE]);
		expect(virtual.map(({ provider, id }) => ({ provider, id }))).toEqual(
			WORK_ROLE_NAMES.map((id) => ({ provider: "role", id })),
		);
		expect(virtual[0]?.thinkingLevels, "a start may name any effort").toEqual([
			"off",
			"minimal",
			"low",
			"medium",
			"high",
			"xhigh",
			"max",
		]);
	});
});

describe("a session started on a role", () => {
	it("is moved onto the role's first candidate at the table's effort, and its log says so", async () => {
		const { pi, moved, levels, start } = session([ASTRA, OPUS, FABLE]);
		await start(FIND);
		expect(moved).toEqual([ASTRA]);
		expect(levels).toEqual(["high"]);
		expect(pi.recorded.entries).toEqual([
			{
				customType: ROLE_ENTRY,
				data: { role: "find", model: "openai/astra:high", rank: 0, passed: [] },
			},
		]);
	});

	it("passes over a candidate this machine can't ask, and its log names it", async () => {
		const { pi, moved, levels, start } = session([OPUS, FABLE]);
		await start(FIND);
		expect(moved).toEqual([OPUS]);
		expect(levels).toEqual(["medium"]);
		expect(pi.recorded.entries[0]?.data).toMatchObject({
			rank: 1,
			passed: ["openai/astra:high"],
		});
	});

	it("keeps the effort the start itself named over the table's", async () => {
		const { pi, levels, start } = session([ASTRA], {
			argv: ["--model", "role/find:low"],
		});
		await start(FIND);
		expect(levels).toEqual(["low"]);
		expect(pi.recorded.entries[0]?.data).toMatchObject({
			model: "openai/astra:low",
		});
	});

	it("puts back the level it was started at where neither the start's words nor the table names one", async () => {
		const { pi, moved, levels, start } = session([FABLE], { startedAt: "low" });
		await start({ provider: "role", id: "report" });
		expect(moved).toEqual([FABLE]);
		expect(levels, "pi's move had set its settings' default").toEqual(["low"]);
		expect(pi.recorded.entries[0]?.data).toMatchObject({
			model: "anthropic/fable:low",
		});
	});

	it("is moved onto the machine's default model where it can ask none of the role's", async () => {
		const { pi, moved, levels, start } = session([NEON], { machine: NEON });
		await start(FIND);
		expect(moved).toEqual([NEON]);
		expect(levels, "the level pi started it at stands").toEqual(["xhigh"]);
		expect(pi.recorded.entries[0]?.data).toEqual({
			role: "find",
			model: "google/neon:xhigh",
			rank: -1,
			passed: ["openai/astra:high", "anthropic/opus:medium"],
		});
	});

	it("is moved onto the machine's default for a role the table leaves out", async () => {
		const { moved, start } = session([ASTRA, OPUS, FABLE], { machine: OPUS });
		await start({ provider: "role", id: "watch" });
		expect(moved).toEqual([OPUS]);
	});

	it("stays as it is where the machine's default is one it can't ask, is a role, or can't be read", async () => {
		const stays = async (machine: Given["machine"], why: string) => {
			// As pi lists them: the roles beside the models, each one it can ask.
			const { pi, moved, start } = session([NEON, FIND], { machine });
			await start(FIND);
			expect(moved, why).toEqual([]);
			expect(pi.recorded.entries, why).toEqual([]);
		};
		await stays(undefined, "settings that name no default");
		await stays(OPUS, "a default with no credentials here");
		await stays(FIND, "a default that is a role itself");
		await stays(() => {
			throw new Error("settings held by another process");
		}, "settings that can't be read");
	});

	it("stays as it is where pi refuses the move", async () => {
		const { pi, moved, start } = session([ASTRA], { refuses: [ASTRA] });
		await start(FIND);
		expect(moved).toEqual([]);
		expect(pi.recorded.entries).toEqual([]);
	});

	it("is never moved once its branch holds an answer, which a move would write to a new cache", async () => {
		const { pi, moved, start } = session([ASTRA, OPUS], { branch: [ANSWER] });
		await start(FIND);
		expect(moved).toEqual([]);
		expect(pi.recorded.entries).toEqual([]);
	});

	it("is moved where its branch holds only what came before an answer", async () => {
		const { moved, start } = session([ASTRA], {
			branch: [
				{ type: "model_change" },
				{ type: "message", message: { role: "user" } },
			],
		});
		await start(FIND);
		expect(moved).toEqual([ASTRA]);
	});
});

describe("a session started on a plain model", () => {
	it("is left alone, at its start and when its first call fails", async () => {
		const { pi, moved, levels, start, turn } = session([ASTRA, OPUS, FABLE], {
			machine: FABLE,
		});
		await start(OPUS);
		await turn(REFUSED);
		expect(moved).toEqual([]);
		expect(levels).toEqual([]);
		expect(pi.recorded.entries).toEqual([]);
	});

	it("is left alone on a model of a provider named role that is no role", async () => {
		const { moved, start } = session([ASTRA]);
		await start({ provider: "role", id: "ponder" });
		expect(moved).toEqual([]);
	});
});

describe("a role whose model can't be asked at the first call", () => {
	it("moves to the next candidate, then the machine's default, and never back to one that failed", async () => {
		const { pi, moved, levels, start, turn } = session([ASTRA, OPUS, FABLE], {
			machine: FABLE,
		});
		await start(FIND);
		await turn(REFUSED);
		await turn(REFUSED);
		await turn(REFUSED);
		await turn(REFUSED);
		expect(moved).toEqual([ASTRA, OPUS, FABLE]);
		expect(
			levels,
			"each candidate at its own effort, the default at the level the session was started at",
		).toEqual(["high", "medium", "xhigh"]);
		expect(
			pi.recorded.entries.map((entry) => (entry.data as { rank: number }).rank),
		).toEqual([0, 1, -1]);
	});

	it("moves on from a model its provider doesn't serve this machine", async () => {
		const { moved, start, turn } = session([ASTRA, OPUS]);
		await start(FIND);
		await turn('404 {"type":"not_found_error","message":"model: astra"}');
		expect(moved).toEqual([ASTRA, OPUS]);
	});

	it("stays where the machine's default is the model that just failed", async () => {
		const { moved, start, turn } = session([FABLE], { machine: FABLE });
		await start({ provider: "role", id: "report" });
		await turn(REFUSED);
		expect(moved).toEqual([FABLE]);
	});

	it("stays after its first answer, whatever fails later", async () => {
		const { moved, start, turn } = session([ASTRA, OPUS, FABLE]);
		await start(FIND);
		await turn();
		await turn(REFUSED);
		expect(moved).toEqual([ASTRA]);
	});

	it("stays on an error that says the request is wrong, not that nobody answers", async () => {
		const { moved, start, turn } = session([ASTRA, OPUS, FABLE]);
		await start(FIND);
		await turn("400 invalid_request_error: max_tokens too large");
		expect(moved).toEqual([ASTRA]);
	});
});

describe("a request made while the session is still on a role", () => {
	it("goes to the model that answered the session last, at the level it answered at", async () => {
		const { route } = session([ASTRA, OPUS]);
		expect(
			await route("find", {
				previous: { model: OPUS, thinkingLevel: "low" },
			}),
		).toEqual({ model: OPUS, thinkingLevel: "low" });
	});

	it("retries on the model that failed rather than rewriting the context to another", async () => {
		const { route } = session([ASTRA, OPUS]);
		expect(
			await route("find", {
				reason: "retry",
				failed: { model: OPUS },
				previous: { model: ASTRA, thinkingLevel: "high" },
			}),
		).toEqual({ model: OPUS, thinkingLevel: "xhigh" });
	});

	it("goes to the role's first candidate at the table's effort where nothing has answered yet", async () => {
		const { route } = session([OPUS]);
		expect(await route("find")).toEqual({
			model: OPUS,
			thinkingLevel: "medium",
		});
	});

	it("goes at the effort the start named, over the table's", async () => {
		const { route } = session([OPUS], { argv: ["--thinking", "low"] });
		expect(await route("find")).toMatchObject({ thinkingLevel: "low" });
	});

	it("goes to the machine's default model at the session's own level where the table names none it can ask", async () => {
		const { route } = session([NEON], { machine: NEON });
		expect(await route("find")).toEqual({
			model: NEON,
			thinkingLevel: "xhigh",
		});
	});

	it("fails saying which candidates it passed and what to do where there is no model to ask", async () => {
		const { route } = session([NEON]);
		await expect(route("find")).rejects.toThrow(
			/role\/find names no model this machine can ask.*openai\/astra:high, anthropic\/opus:medium.*roles section/u,
		);
		await expect(route("watch")).rejects.toThrow("the table names none");
	});
});

describe("how every role resolves in a session", () => {
	it("says each role's model, its rank and what it passed, in the order the roles are said", async () => {
		const { deps, ctx } = session([OPUS, FABLE], { machine: FABLE });
		const { resolved, warning } = await resolvedHere(
			ctx(undefined) as never,
			deps,
		);
		expect(warning).toBeUndefined();
		expect(resolved.map((one) => one.role)).toEqual(WORK_ROLE_NAMES);
		expect(resolved.find((one) => one.role === "find")).toEqual({
			role: "find",
			model: OPUS,
			level: "medium",
			rank: 1,
			passed: ["openai/astra:high"],
		});
		expect(
			resolved.find((one) => one.role === "watch"),
			"a role the table leaves out runs on the machine's default",
		).toEqual({ role: "watch", model: FABLE, rank: -1, passed: [] });
	});

	it("hands on why the machine's own rows aren't read", async () => {
		const { deps, ctx } = session([OPUS]);
		const { warning } = await resolvedHere(ctx(undefined) as never, {
			...deps,
			settled: async () => ({ table: {}, warning: "the roles section is odd" }),
		});
		expect(warning).toBe("the roles section is odd");
	});
});

describe("what says a model can't be asked from here", () => {
	it("reads a refused connection, an overload, a gateway's 502 and a model not served so", () => {
		for (const error of [
			REFUSED,
			"529 overloaded_error",
			"502 Bad Gateway",
			"404 model_not_found",
			"The model `astra` does not exist",
		]) {
			expect(saysCannotAsk(error), error).toBe(true);
		}
	});

	it("reads a refused key, a rate limit, a spent cap and no error otherwise", () => {
		for (const error of [
			"401 invalid x-api-key",
			"429 rate_limit_error",
			"403 forbidden: budget exceeded",
			undefined,
		]) {
			expect(saysCannotAsk(error), String(error)).toBe(false);
		}
	});
});
