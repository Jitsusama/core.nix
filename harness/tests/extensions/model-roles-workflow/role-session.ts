/**
 * A session for the tests of roles as models: a fake pi whose moves
 * are as pi's own, on a machine whose table, settings and credentials
 * a test says, with the models and the branch entries its cases name.
 */

import {
	type RolesDeps,
	registerWorkRoles,
} from "../../../extensions/model-roles-workflow/started.ts";
import {
	handKind,
	KIND_HANDED,
	KIND_NAMED,
	type KindHanded,
	type KindNamed,
	parseRolesTable,
	roleOfKind,
	type SettledRoles,
	sayKindNamed,
	seedKind,
	type WorkKind,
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

/** The first model the table names for finding. */
export const ASTRA = { provider: "openai", id: "astra" };
/** The second model the table names for finding. */
export const OPUS = { provider: "anthropic", id: "opus" };
/** The model the table names for reports. */
export const FABLE = { provider: "anthropic", id: "fable" };
/** A model the table names for nothing. */
export const NEON = { provider: "google", id: "neon" };
/** The role of finding, as the model a session is started on. */
export const FIND = { provider: "role", id: "find" };

/**
 * A machine's table: finding on Astra then Opus, reports on Fable,
 * and the `rows` a test adds, nothing else.
 */
function settled(
	rows: Readonly<Record<string, readonly string[]>> = {},
): Promise<SettledRoles> {
	const parsed = parseRolesTable(
		{
			table: {
				find: ["openai/astra:high", "anthropic/opus:medium"],
				report: ["anthropic/fable"],
				...rows,
			},
		},
		"roles",
	);
	if (!parsed.ok) throw new Error(parsed.error);
	return Promise.resolve({ table: parsed.value });
}

/** How a test's session differs from one with no words and no default. */
export interface Given {
	/** The words pi was started with. */
	readonly argv?: readonly string[];
	/** The model the machine's settings start a session on. */
	readonly machine?: Model | (() => never);
	/** The entries the session's branch already holds. */
	readonly branch?: readonly object[];
	/** The models pi refuses to move the session onto. */
	readonly refuses?: readonly Model[];
	/** What pi's move throws, where it finds no key for a model it listed. */
	readonly fails?: string;
	/** The models pi's move throws for, the others moved onto as ever. */
	readonly throwsOn?: readonly Model[];
	/**
	 * The models pi's move throws for once the session is on them, as
	 * pi's own does where it can't write the change to the log.
	 */
	readonly throwsOnceOn?: readonly Model[];
	/** What the machine's table throws as it is read. */
	readonly tableFails?: string;
	/** How many of the log's first writes fail. */
	readonly writeFails?: number;
	/**
	 * What the machine's table, or pi's move, waits on before it answers,
	 * and what pi's move waits on once the session is on the model, as
	 * pi's own tells its extensions of the change before it answers.
	 */
	readonly waits?: {
		readonly table?: Promise<void>;
		readonly move?: Promise<void>;
		readonly told?: Promise<void>;
	};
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
	/** The rows the machine's table holds beside finding and reports. */
	readonly rows?: Readonly<Record<string, readonly string[]>>;
}

/** The level pi's own move leaves a session at: its settings' default. */
const SETTINGS_LEVEL = "minimal";

/** A session that can ask `has`, on a machine as `given` says. */
export function session(has: readonly Model[], given: Given = {}) {
	const moved: Model[] = [];
	const levels: string[] = [];
	const virtual: Virtual[] = [];
	const settledProviders: string[][] = [];
	const notices: string[] = [];
	const trusts: boolean[] = [];
	let asks = [...has];
	let level = given.startedAt ?? "xhigh";
	// The model the session is on, which its context reads as it stands.
	let on: Model | undefined;
	let failing = given.writeFails ?? 0;
	// The session's log, which gains what pi writes of each move and
	// each entry an extension keeps, as pi's own does.
	const branch: object[] = [...(given.branch ?? [])];
	const changed = (model: Model) => {
		branch.push({
			type: "model_change",
			provider: model.provider,
			modelId: model.id,
		});
	};
	const pi = fakePi({
		appendEntry: ((customType: string, data?: unknown) => {
			if (failing-- > 0) throw new Error("no log to write");
			pi.recorded.entries.push({ customType, data });
			branch.push({ type: "custom", customType, data });
		}) as never,
		registerVirtualModel: (given.noVirtual
			? undefined
			: (model: Virtual) => {
					virtual.push(model);
				}) as never,
		// As pi's own: a move is refused onto a model it can't ask, and sets
		// the level its settings name over the session's.
		setModel: (async (model: Model) => {
			await given.waits?.move;
			if (given.fails !== undefined) throw new Error(given.fails);
			if (given.throwsOn?.includes(model)) {
				throw new Error(`No API key for ${model.provider}/${model.id}`);
			}
			if (given.refuses?.includes(model) || !asks.includes(model)) return false;
			moved.push(model);
			on = model;
			if (given.throwsOnceOn?.includes(model)) {
				throw new Error("no log to write");
			}
			changed(model);
			level = SETTINGS_LEVEL;
			await given.waits?.told;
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
		settled: async () => {
			await given.waits?.table;
			if (given.tableFails !== undefined) throw new Error(given.tableFails);
			return {
				...(await settled(given.rows)),
				...(given.warning === undefined ? {} : { warning: given.warning }),
			};
		},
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
	const context = {
		get model() {
			return on;
		},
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
		sessionManager: { getBranch: () => branch },
	};
	/** The session's context, with the session on `model`. */
	const ctx = (model: Model | undefined) => {
		on = model;
		return context;
	};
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
		/**
		 * Hand the session, started on `on`, the kind its seed says, as
		 * its start does. What a listener does of it is awaited bare, so
		 * one that throws fails its case where the start itself would go
		 * on.
		 */
		hand: async (kind: string, on: Model | undefined) => {
			const said = seedKind(JSON.stringify({ v: 1, words: "tea", kind }));
			if (said === undefined) return;
			const handed: KindHanded = {
				kind: said,
				role: roleOfKind(said),
				ctx: ctx(on) as never,
				moves: [],
				lapses: [],
			};
			pi.events.emit(KIND_HANDED, handed);
			await Promise.all(handed.moves);
		},
		/**
		 * Hand it the kind as its start itself does, which waits `waitMs`
		 * for the move and goes on. It answers once the start has gone
		 * on, with a wait for what its listeners were still doing.
		 */
		handAsItsStart: async (
			kind: string,
			model: Model | undefined,
			waitMs: number,
		) => {
			const seed = JSON.stringify({ v: 1, words: "tea", kind });
			await handKind(pi.events, ctx(model) as never, seed, waitMs);
			const [, said] = pi.recorded.emitted.at(-1) ?? [];
			const { moves } = said as KindHanded;
			if (moves.length === 0) throw new Error("no listener heard the kind");
			return { ended: () => Promise.all(moves) };
		},
		/**
		 * Say the `kind` the summary of the session's compaction named,
		 * the session on `on`. What a listener does of it is awaited
		 * bare, so one that throws fails its case where the compaction's
		 * end itself would go on.
		 */
		name: async (kind: WorkKind, on: Model | undefined, compaction = "c1") => {
			const named: KindNamed = {
				kind,
				role: roleOfKind(kind),
				compaction,
				ctx: ctx(on) as never,
				moves: [],
				lapsed: () => false,
			};
			pi.events.emit(KIND_NAMED, named);
			await Promise.all(named.moves);
		},
		/**
		 * Say it as the compaction's end itself does, which waits `waitMs`
		 * for the move and goes on. It answers once the compaction has
		 * gone on, with a wait for what its listeners were still doing.
		 */
		nameAsItsCompaction: async (
			kind: WorkKind,
			model: Model | undefined,
			waitMs: number,
		) => {
			await sayKindNamed(pi.events, ctx(model) as never, kind, "c1", waitMs);
			const [, said] = pi.recorded.emitted.at(-1) ?? [];
			const { moves } = said as KindNamed;
			if (moves.length === 0) throw new Error("no listener heard the kind");
			return { ended: () => Promise.all(moves) };
		},
		/** Put the session on `model`, as the person's `/model` does. */
		choose: (model: Model) => {
			on = model;
			changed(model);
			level = SETTINGS_LEVEL;
		},
		/** End the session's runtime, as a reload or a roll of its log does. */
		shutDown: async () => {
			const handlers = pi.recorded.handlers.get("session_shutdown") ?? [];
			for (const handler of handlers) await handler({}, context);
		},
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

/** A wait a test ends when it likes, as one of {@link Given.waits}. */
export function held(): { wait: Promise<void>; end: () => void } {
	let end = () => {};
	const wait = new Promise<void>((resolve) => {
		end = resolve;
	});
	return { wait, end };
}

/** An answer `model` gave, as a branch keeps it. */
export const answer = (model: Model, stopReason = "stop") => ({
	type: "message",
	message: {
		role: "assistant",
		provider: model.provider,
		model: model.id,
		stopReason,
	},
});

/** The session's level changed, as a branch keeps it. */
export const levelled = (thinkingLevel: string) => ({
	type: "thinking_level_change",
	thinkingLevel,
});
