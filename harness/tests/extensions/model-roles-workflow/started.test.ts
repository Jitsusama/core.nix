/**
 * A session started on a role: the models registered for the roles,
 * the one move onto what the role runs on here, the machine's default
 * where the table names nothing it can ask, and the way back onto the
 * model that answered a session started again. And a session whose
 * start handed it a kind of work and named no model: the same one
 * move, from what its machine started it on.
 */

import { describe, expect, it } from "vitest";
import {
	type RolesDeps,
	registerWorkRoles,
	resolvedHere,
} from "../../../extensions/model-roles-workflow/started.ts";
import {
	handKind,
	parseRolesTable,
	ROLE_ENTRY,
	type SettledRoles,
	WORK_ROLE_NAMES,
} from "../../../lib/roles/index.ts";
import { fakePi } from "../../support/fake-pi.ts";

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
function settled(): Promise<SettledRoles> {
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
	/** The entries the session's branch already holds. */
	readonly branch?: readonly object[];
	/** The models pi refuses to move the session onto. */
	readonly refuses?: readonly Model[];
	/** The level pi started the session at; xhigh where a test names none. */
	readonly startedAt?: string;
	/** The models pi can ask only once their provider's credentials are settled. */
	readonly settles?: readonly Model[];
	/** Why the machine's own rows aren't read. */
	readonly warning?: string;
	/** The highest level pi holds a session to, whatever is asked. */
	readonly holdsTo?: string;
	/** Whether the session has no window to say a warning in. */
	readonly headless?: boolean;
	/** Whether its pi is from before virtual models. */
	readonly noVirtual?: boolean;
}

/** The level pi's own move leaves a session at: its settings' default. */
const SETTINGS_LEVEL = "minimal";

/** A session that can ask `has`, on a machine as `given` says. */
function session(has: readonly Model[], given: Given = {}) {
	const moved: Model[] = [];
	const levels: string[] = [];
	const virtual: Virtual[] = [];
	const settledProviders: string[][] = [];
	const notices: string[] = [];
	const trusts: boolean[] = [];
	let asks = [...has];
	let level = given.startedAt ?? "xhigh";
	const pi = fakePi({
		registerVirtualModel: (given.noVirtual
			? undefined
			: (model: Virtual) => {
					virtual.push(model);
				}) as never,
		// As pi's own: a move is refused onto a model it can't ask, and sets
		// the level its settings name over the session's.
		setModel: (async (model: Model) => {
			if (given.refuses?.includes(model) || !asks.includes(model)) return false;
			moved.push(model);
			level = SETTINGS_LEVEL;
			return true;
		}) as never,
		getThinkingLevel: (() => level) as never,
		// As pi's own: a level the model doesn't have is held to one it has.
		setThinkingLevel: ((to: string) => {
			level = given.holdsTo ?? to;
			levels.push(to);
		}) as never,
	});
	const deps: RolesDeps = {
		settled: async () => ({
			...(await settled()),
			...(given.warning === undefined ? {} : { warning: given.warning }),
		}),
		argv: () => given.argv ?? [],
		machineDefault: (_cwd, trusted) => {
			trusts.push(trusted);
			return typeof given.machine === "function"
				? given.machine()
				: given.machine;
		},
	};
	registerWorkRoles(pi, deps);
	const all = [...has, ...(given.settles ?? [])];
	const ctx = (on: Model | undefined) => ({
		model: on,
		cwd: "/work",
		hasUI: given.headless !== true,
		ui: { notify: (text: string) => notices.push(text) },
		isProjectTrusted: () => false,
		modelRegistry: {
			getAvailable: () => asks,
			find: (provider: string, id: string) =>
				all.find((model) => model.provider === provider && model.id === id),
			refresh: async (options: { providers: string[] }) => {
				settledProviders.push(options.providers);
				asks = [
					...asks,
					...(given.settles ?? []).filter(
						(model) =>
							options.providers.includes(model.provider) &&
							!asks.includes(model),
					),
				];
				return { aborted: false, errors: new Map() };
			},
		},
		sessionManager: { getBranch: () => given.branch ?? [] },
	});
	return {
		pi,
		deps,
		moved,
		levels,
		virtual,
		settledProviders,
		notices,
		trusts,
		ctx,
		start: async (on: Model) => {
			for (const handler of pi.recorded.handlers.get("session_start") ?? []) {
				await handler({}, ctx(on));
			}
		},
		/** Hand the session, started on `on`, the kind its seed says, as its start does. */
		hand: (kind: string, on: Model | undefined) =>
			handKind(
				pi.events,
				ctx(on) as never,
				JSON.stringify({ v: 1, words: "tea", kind }),
			),
		/** What the role `id` routes a request to, made as `request` says. */
		route: (id: string, request: object = {}) => {
			const model = virtual.find((one) => one.id === id);
			if (model === undefined) throw new Error(`no role ${id} registered`);
			return model.route(
				{ thinkingLevel: "xhigh", reason: "user", ...request },
				ctx(FIND),
			);
		},
	};
}

/** An answer `model` gave, as a branch keeps it. */
const answer = (model: Model, stopReason = "stop") => ({
	type: "message",
	message: {
		role: "assistant",
		provider: model.provider,
		model: model.id,
		stopReason,
	},
});

/** The session's level changed, as a branch keeps it. */
const levelled = (thinkingLevel: string) => ({
	type: "thinking_level_change",
	thinkingLevel,
});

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

	it("registers nothing, and listens for nothing, on a pi with no virtual models", () => {
		const pi = fakePi({ registerVirtualModel: undefined as never });
		expect(() => registerWorkRoles(pi)).not.toThrow();
		expect([...pi.recorded.handlers.keys()]).toEqual([]);
	});

	it("listens for a session's start alone, so no session pays for it at each turn", () => {
		const { pi } = session([FABLE]);
		expect([...pi.recorded.handlers.keys()]).toEqual(["session_start"]);
	});
});

describe("a session started on a role", () => {
	it("is moved onto the role's first candidate at the table's effort, and its log says so", async () => {
		const { pi, moved, levels, settledProviders, notices, start } = session([
			ASTRA,
			OPUS,
			FABLE,
		]);
		await start(FIND);
		expect(moved).toEqual([ASTRA]);
		expect(levels).toEqual(["high"]);
		expect(pi.recorded.entries).toEqual([
			{
				customType: ROLE_ENTRY,
				data: { role: "find", model: "openai/astra:high", rank: 0, passed: [] },
			},
		]);
		expect(settledProviders, "nothing to settle").toEqual([]);
		expect(notices, "nothing to warn of").toEqual([]);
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

	it("settles a passed candidate's credentials before it passes it for good", async () => {
		const { pi, moved, settledProviders, start } = session([OPUS], {
			settles: [ASTRA],
			machine: NEON,
		});
		await start(FIND);
		expect(settledProviders, "the passed one's and the default's").toEqual([
			["openai", "google"],
		]);
		expect(moved, "the first choice, once pi knew it could ask it").toEqual([
			ASTRA,
		]);
		expect(pi.recorded.entries[0]?.data).toMatchObject({ rank: 0, passed: [] });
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

	it("says in its log the level pi held it to, not the one asked for", async () => {
		const { pi, levels, start } = session([ASTRA], { holdsTo: "medium" });
		await start(FIND);
		expect(levels, "the table's was asked for").toEqual(["high"]);
		expect(pi.recorded.entries[0]?.data).toMatchObject({
			model: "openai/astra:medium",
		});
	});

	it("is moved onto the machine's default model where it can ask none of the role's", async () => {
		const { pi, moved, levels, trusts, start } = session([NEON], {
			machine: NEON,
		});
		await start(FIND);
		expect(moved).toEqual([NEON]);
		expect(levels, "the level pi started it at stands").toEqual(["xhigh"]);
		expect(pi.recorded.entries[0]?.data).toEqual({
			role: "find",
			model: "google/neon:xhigh",
			rank: -1,
			passed: ["openai/astra:high", "anthropic/opus:medium"],
		});
		expect(
			trusts.every((trusted) => !trusted),
			"the folder's own settings are read as the session trusts it",
		).toBe(true);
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

	it("is told, and its log keeps, why the machine's own rows aren't read", async () => {
		const warning = "the roles section of /etc/config.json is not read: odd";
		const { pi, notices, start } = session([ASTRA], { warning });
		await start(FIND);
		expect(notices).toEqual([
			`role/find runs as the package ships it, since this machine's own rows are not read: ${warning}`,
		]);
		expect(pi.recorded.entries[0]?.data).toMatchObject({ warning });
	});

	it("keeps the warning in its log where it has no window to say it in", async () => {
		const { pi, notices, start } = session([ASTRA], {
			warning: "odd",
			headless: true,
		});
		await start(FIND);
		expect(notices).toEqual([]);
		expect(pi.recorded.entries[0]?.data).toMatchObject({ warning: "odd" });
	});
});

describe("a session started again on its role", () => {
	it("goes back onto the model that answered it last, at the effort it was asked at, whatever the table says now", async () => {
		const { pi, moved, levels, start } = session([ASTRA, OPUS], {
			branch: [levelled("high"), answer(ASTRA), levelled("low"), answer(OPUS)],
			startedAt: "max",
		});
		await start(FIND);
		expect(moved, "not the table's first").toEqual([OPUS]);
		expect(levels).toEqual(["low"]);
		expect(pi.recorded.entries, "its first start's entry stands").toEqual([]);
	});

	it("takes the effort its restart named over the one it was asked at", async () => {
		const { levels, start } = session([OPUS], {
			branch: [levelled("low"), answer(OPUS)],
			argv: ["--model", "role/find:high"],
		});
		await start(FIND);
		expect(levels).toEqual(["high"]);
	});

	it("settles the credentials of the model that answered it before giving it up", async () => {
		const { moved, settledProviders, start } = session([ASTRA], {
			branch: [answer(OPUS)],
			settles: [OPUS],
		});
		await start(FIND);
		expect(settledProviders).toEqual([["anthropic"]]);
		expect(moved, "not the table's first, which it could ask at once").toEqual([
			OPUS,
		]);
	});

	it("is resolved as a fresh start is where the model that answered it is gone or refused", async () => {
		const gone = session([ASTRA], { branch: [answer(NEON)] });
		await gone.start(FIND);
		expect(gone.moved, "a model pi no longer has").toEqual([ASTRA]);

		const refused = session([ASTRA, OPUS], {
			branch: [answer(OPUS)],
			refuses: [OPUS],
		});
		await refused.start(FIND);
		expect(refused.settledProviders, "asked once more, settled").toEqual([
			["anthropic"],
		]);
		expect(refused.moved, "a model pi won't move it to").toEqual([ASTRA]);
		expect(refused.pi.recorded.entries).toHaveLength(1);
	});

	it("counts a call that failed or was stopped as no answer", async () => {
		const { moved, levels, start } = session([ASTRA, OPUS], {
			branch: [
				{ type: "model_change" },
				{ type: "message", message: { role: "user" } },
				answer(OPUS, "error"),
				answer(OPUS, "aborted"),
			],
		});
		await start(FIND);
		expect(moved, "resolved by the table").toEqual([ASTRA]);
		expect(levels).toEqual(["high"]);
	});
});

/** The log's word that a session was started on a role, as a branch keeps it. */
const logged = { type: "custom", customType: ROLE_ENTRY, data: {} };

describe("a session whose start handed it a kind of work", () => {
	it("is moved from what its machine started it on onto the kind's role, at the table's effort, and its log says the kind", async () => {
		const { pi, moved, levels, notices, hand } = session([ASTRA, OPUS, FABLE], {
			machine: FABLE,
		});

		await hand("find", FABLE);

		expect(moved).toEqual([ASTRA]);
		expect(levels).toEqual(["high"]);
		expect(pi.recorded.entries).toEqual([
			{
				customType: ROLE_ENTRY,
				data: {
					role: "find",
					model: "openai/astra:high",
					rank: 0,
					passed: [],
					kind: "find",
				},
			},
		]);
		expect(notices, "nothing to warn of").toEqual([]);
	});

	it("passes over a candidate this machine can't ask, as a start on the role does", async () => {
		const { pi, moved, hand } = session([OPUS, FABLE], { machine: FABLE });

		await hand("find", FABLE);

		expect(moved).toEqual([OPUS]);
		expect(pi.recorded.entries[0]?.data).toMatchObject({
			rank: 1,
			passed: ["openai/astra:high"],
		});
	});

	// It already runs on what its machine starts a session on, so a row
	// that names nothing it can ask moves nothing and fails nothing.
	it("stays where it started for a role whose row names nothing it can ask, and its log keeps the role", async () => {
		const { pi, moved, levels, hand } = session([ASTRA, OPUS, FABLE], {
			machine: FABLE,
		});

		await hand("study", FABLE);

		expect(moved).toEqual([]);
		expect(levels).toEqual([]);
		expect(pi.recorded.entries).toEqual([
			{
				customType: ROLE_ENTRY,
				data: {
					role: "build",
					model: "anthropic/fable:xhigh",
					rank: -1,
					passed: [],
					kind: "study",
				},
			},
		]);
	});

	it("stays where it started on a machine whose settings can't be read", async () => {
		const { moved, hand } = session([ASTRA, NEON], {
			machine: () => {
				throw new Error("locked");
			},
		});

		await hand("study", NEON);

		expect(moved).toEqual([]);
	});

	it("keeps the model its start named, which is its caller's", async () => {
		const { pi, moved, hand } = session([ASTRA, OPUS, FABLE], {
			argv: ["--model", "anthropic/opus"],
		});

		await hand("find", OPUS);

		expect(moved).toEqual([]);
		expect(pi.recorded.entries).toEqual([]);
	});

	it("takes the effort its start named over the table's", async () => {
		const { levels, hand } = session([ASTRA, FABLE], {
			argv: ["--thinking", "low"],
		});

		await hand("find", FABLE);

		expect(levels).toEqual(["low"]);
	});

	it.each([
		["holds an answer", [answer(FABLE)]],
		["was moved already", [logged]],
	])("keeps its model where it %s", async (_which, branch) => {
		const { pi, moved, hand } = session([ASTRA, FABLE], { branch });

		await hand("find", FABLE);

		expect(moved).toEqual([]);
		expect(pi.recorded.entries).toEqual([]);
	});

	it("is moved once where its start named the role too", async () => {
		const { pi, moved, hand, start } = session([ASTRA, FABLE]);

		await hand("find", FIND);
		await start(FIND);

		expect(moved).toEqual([ASTRA]);
		expect(pi.recorded.entries).toHaveLength(1);
	});

	it("is left alone where it runs on no model at all", async () => {
		const { pi, moved, hand } = session([ASTRA, FABLE]);

		await hand("find", undefined);

		expect(moved).toEqual([]);
		expect(pi.recorded.entries).toEqual([]);
	});

	// The move needs no role registered as a model, so a pi that takes
	// none still starts its session on what the kind's role runs on.
	it("is moved on a pi from before virtual models too", async () => {
		const { moved, levels, hand } = session([ASTRA, FABLE], {
			noVirtual: true,
		});

		await hand("find", FABLE);

		expect(moved).toEqual([ASTRA]);
		expect(levels).toEqual(["high"]);
	});

	it("is told, and its log keeps, why the machine's own rows aren't read", async () => {
		const { pi, notices, hand } = session([ASTRA, FABLE], {
			warning: "config.json: bad JSON",
		});

		await hand("find", FABLE);

		expect(pi.recorded.entries[0]?.data).toMatchObject({
			warning: "config.json: bad JSON",
		});
		expect(notices).toEqual([
			"role/find runs as the package ships it, since this machine's own rows are not read: config.json: bad JSON",
		]);
	});

	it("is left alone by a word that is no kind here", async () => {
		const { pi, moved, hand } = session([ASTRA, FABLE]);

		await hand("ponder", FABLE);

		expect(moved).toEqual([]);
		expect(pi.recorded.entries).toEqual([]);
	});
});

describe("a session started on a plain model", () => {
	it("is left alone", async () => {
		const { pi, moved, levels, settledProviders, start } = session(
			[ASTRA, OPUS, FABLE],
			{ machine: FABLE, branch: [answer(ASTRA)] },
		);
		await start(OPUS);
		expect(moved).toEqual([]);
		expect(levels).toEqual([]);
		expect(settledProviders).toEqual([]);
		expect(pi.recorded.entries).toEqual([]);
	});

	it("is left alone on a model of a provider named role that is no role", async () => {
		const { moved, start } = session([ASTRA, NEON], { machine: NEON });
		await start({ provider: "role", id: "ponder" });
		expect(moved).toEqual([]);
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
			/role\/find names no model this machine can ask.*openai\/astra:high, anthropic\/opus:medium.*pi's settings name no default model.*roles section/u,
		);
		await expect(route("watch")).rejects.toThrow("the table names none");
	});

	it("fails saying its settings couldn't be read, where that is why it has no default", async () => {
		const { route } = session([NEON], {
			machine: () => {
				throw new Error("pi's settings couldn't be read: held");
			},
		});
		await expect(route("find")).rejects.toThrow(
			"no default model is known to take their place (pi's settings couldn't be read: held)",
		);
	});
});

describe("how every role resolves in a session", () => {
	it("says each role's model, its rank and what it passed, in the order the roles are said", async () => {
		const { deps, ctx, settledProviders } = session([OPUS, FABLE], {
			machine: FABLE,
		});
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
		expect(settledProviders, "a reading settles nothing").toEqual([]);
	});

	it("hands on why the machine's own rows aren't read", async () => {
		const { deps, ctx } = session([OPUS], { warning: "the section is odd" });
		const { warning } = await resolvedHere(ctx(undefined) as never, deps);
		expect(warning).toBe("the section is odd");
	});
});
