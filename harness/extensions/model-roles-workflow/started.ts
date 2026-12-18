/**
 * Roles as models: `role/find` named wherever a model is, and a
 * session started on one moved onto what the role runs on here.
 *
 * Each role is registered as a virtual model under the provider
 * `role`, so pi takes one as `--model`, as a settings default and from
 * `/model`. A session started on a role is moved onto the model its
 * machine's table names, once, before its first request: from there it
 * is a plain session on that model, so its price card, its window, its
 * cache and its compaction read what they always did. A session left
 * on the virtual model would read a price card of zeros.
 *
 * The model is chosen once, at the start, and never again. A model
 * changed under a live session writes its whole context to the new
 * model's cache, so a table that changes reaches only sessions started
 * after it. A session that is started again with its role named, as a
 * parked or reloaded one is, holds answers already: it is moved back
 * onto the model that answered it last, at the effort it was answered
 * at, whatever the table says by then. Where that model can no longer
 * be asked, it is resolved as a fresh start is.
 *
 * A session that takes a role from `/model` part way through is not
 * moved: it stays on the virtual model, which goes on asking the model
 * that answered it last.
 *
 * A session whose start handed it a kind of work in its seed
 * (lib/roles/handed.ts) names no model at all: it starts on what its
 * machine starts any session on and is moved from there, the same
 * once and before its first request, onto what the table names for
 * the kind's role. Where the table names nothing it can ask, it stays
 * where it started, and its log says the role all the same. Such a
 * start needs no role registered as a model, so it is moved on a pi
 * from before virtual models too.
 */

import type { Api, Model } from "@earendil-works/pi-ai";
import type {
	ExtensionAPI,
	ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import { commandLine } from "../../lib/internal/session/person-behind.ts";
import {
	candidateFrom,
	candidateWord,
	isKindHanded,
	isWorkRole,
	KIND_HANDED,
	type KindHanded,
	levelAsked,
	modelAsked,
	ROLE_PROVIDER,
	type RolesTable,
	resolveRole,
	rolesRegistered,
	type SettledRoles,
	settledRoles,
	WORK_ROLE_NAMES,
	WORK_ROLES,
	type WorkKind,
	type WorkRole,
} from "../../lib/roles/index.ts";
import {
	isThinkingLevel,
	THINKING_LEVELS,
	type ThinkingLevel,
} from "../../lib/thinking/index.ts";
import { machineDefault, type NamedModel } from "./machine-default.ts";

/** The entry a session's log keeps of the role it was started on. */
export const ROLE_ENTRY = "started-on-role";

/** What the wiring reads of its surroundings, so a test gives its own. */
export interface RolesDeps {
	/** This machine's table. */
	readonly settled: () => Promise<SettledRoles>;
	/** The words this pi was started with: none in a pi host, whose command line is no session's. */
	readonly argv: () => readonly string[];
	/**
	 * The model a session started in `cwd` runs on where its start names
	 * none, the folder's own settings read only where it is `trusted`.
	 * It throws where the settings can't be read.
	 */
	readonly machineDefault: (
		cwd: string,
		trusted: boolean,
	) => NamedModel | undefined;
}

const DEPS: RolesDeps = {
	settled: settledRoles,
	argv: commandLine,
	machineDefault,
};

/** What a role runs on in a session. */
export interface RunsOn {
	readonly role: WorkRole;
	/** The model, or nothing where neither a candidate nor the machine's default can be asked. */
	readonly model?: NamedModel;
	/** The effort the table names for it; the machine's default model has none. */
	readonly level?: ThinkingLevel;
	/** Which of the role's candidates it is, from zero; -1 for the machine's default, or none. */
	readonly rank: number;
	/** The candidates ahead of it that this session can't ask, as written. */
	readonly passed: readonly string[];
	/** Why the machine's default is not known, where it was looked for and its settings couldn't be read. */
	readonly unread?: string;
}

/**
 * The models among `models` that are no role: a role is listed beside
 * them, prices nothing and answers nothing itself.
 */
export function plainModels<T extends { readonly provider: string }>(
	models: readonly T[],
): T[] {
	return models.filter((model) => model.provider !== ROLE_PROVIDER);
}

/** Whether this session can ask a model now. */
function asks(ctx: ExtensionContext) {
	const available = ctx.modelRegistry.getAvailable();
	return (wanted: NamedModel) =>
		available.some(
			(model) => model.provider === wanted.provider && model.id === wanted.id,
		);
}

/** The machine's default model, or why its settings couldn't be read. */
function machineDefaultOf(
	ctx: ExtensionContext,
	deps: RolesDeps,
): { model?: NamedModel; unread?: string } {
	try {
		const model = deps.machineDefault(ctx.cwd, ctx.isProjectTrusted());
		return model === undefined ? {} : { model };
	} catch (error) {
		// Settings that can't be read name no default the session may be
		// put on, and the role's caller says so rather than that none is
		// named.
		return { unread: error instanceof Error ? error.message : String(error) };
	}
}

/**
 * What `role` runs on in this session by `table`: the first of its
 * candidates the session can ask, else the machine's default model
 * where it can ask that and it is no role itself.
 */
function runsOn(
	role: WorkRole,
	table: RolesTable,
	ctx: ExtensionContext,
	deps: RolesDeps,
): RunsOn {
	const has = asks(ctx);
	const { candidate, rank, passed } = resolveRole(table, role, has);
	if (candidate !== undefined) {
		const { provider, id, level } = candidate;
		return {
			role,
			model: { provider, id },
			rank,
			passed,
			...(level === undefined ? {} : { level }),
		};
	}
	const { model, unread } = machineDefaultOf(ctx, deps);
	const asked =
		model !== undefined && model.provider !== ROLE_PROVIDER && has(model);
	return {
		role,
		rank: -1,
		passed,
		...(asked ? { model } : {}),
		...(unread === undefined ? {} : { unread }),
	};
}

/** How every role resolves in this session, in the order they are said. */
export async function resolvedHere(
	ctx: ExtensionContext,
	deps: RolesDeps = DEPS,
): Promise<{ resolved: RunsOn[]; warning?: string }> {
	const { table, warning } = await deps.settled();
	const resolved = WORK_ROLE_NAMES.map((role) =>
		runsOn(role, table, ctx, deps),
	);
	return { resolved, ...(warning === undefined ? {} : { warning }) };
}

/**
 * Bring pi's record of which of `providers` have credentials up to
 * date. A fresh process fills that record only as each provider's
 * credentials resolve, so a model it will be able to ask a moment on
 * may read as one it can't; a role is chosen once, and must not be
 * chosen from a record still filling. Whatever settling reports, the
 * record is then read again as it stands.
 */
async function settleAuth(
	ctx: ExtensionContext,
	providers: readonly (string | undefined)[],
): Promise<void> {
	const wanted = [
		...new Set(providers.filter((one) => one !== undefined)),
	].filter((one) => one !== ROLE_PROVIDER);
	if (wanted.length === 0) return;
	try {
		await ctx.modelRegistry.refresh({ providers: wanted, allowNetwork: false });
	} catch {
		// A provider that can't be settled is one the session can't ask,
		// which the record already says.
	}
}

/**
 * The model that answered this session last and the effort it was
 * asked at, where its branch holds an answer. A call that failed or
 * was stopped is no answer.
 */
function answeredLast(
	ctx: ExtensionContext,
): { model: NamedModel; level?: ThinkingLevel } | undefined {
	let model: NamedModel | undefined;
	let level: ThinkingLevel | undefined;
	for (const entry of ctx.sessionManager.getBranch()) {
		if (entry.type === "thinking_level_change") {
			if (isThinkingLevel(entry.thinkingLevel)) level = entry.thinkingLevel;
			continue;
		}
		if (entry.type !== "message" || entry.message.role !== "assistant") {
			continue;
		}
		const { provider, model: id, stopReason } = entry.message;
		if (stopReason === "error" || stopReason === "aborted") continue;
		if (provider === ROLE_PROVIDER) continue;
		model = { provider, id };
	}
	if (model === undefined) return undefined;
	return { model, ...(level === undefined ? {} : { level }) };
}

/** Whether the session's log says it was started on a role already. */
function startedOnRole(ctx: ExtensionContext): boolean {
	return ctx.sessionManager
		.getBranch()
		.some(
			(entry) => entry.type === "custom" && entry.customType === ROLE_ENTRY,
		);
}

/**
 * Register every role as a model, and move a session started on one
 * or handed a kind of work.
 */
export function registerWorkRoles(pi: ExtensionAPI, deps: RolesDeps = DEPS) {
	/** The model `runs` names, as pi's registry holds it. */
	const modelOf = (runs: RunsOn, ctx: ExtensionContext) =>
		runs.model === undefined
			? undefined
			: ctx.modelRegistry.find(runs.model.provider, runs.model.id);

	/** What `role` runs on, pi's record of credentials settled where a candidate reads as one it can't ask. */
	const chosen = async (
		role: WorkRole,
		table: RolesTable,
		ctx: ExtensionContext,
	) => {
		const first = runsOn(role, table, ctx, deps);
		if (first.rank === 0) return first;
		await settleAuth(ctx, [
			...first.passed.map((word) => candidateFrom(word)?.provider),
			machineDefaultOf(ctx, deps).model?.provider,
		]);
		return runsOn(role, table, ctx, deps);
	};

	/**
	 * Move the session, started at the level `startedAt`, onto what
	 * `runs` names, keeping `warning` beside it, and the `kind` of work
	 * that chose the role where its start handed one.
	 */
	const move = async (
		runs: RunsOn,
		startedAt: ThinkingLevel,
		warning: string | undefined,
		ctx: ExtensionContext,
		kind?: WorkKind,
	) => {
		const model = modelOf(runs, ctx);
		if (model === undefined || !(await pi.setModel(model))) return;
		// The start's own effort is the caller's, and the table's stands
		// where it named none. Where the table names none either, as for
		// the machine's default model, the level the session was started
		// at is put back: pi's move sets its settings' default over it.
		pi.setThinkingLevel(levelAsked(deps.argv()) ?? runs.level ?? startedAt);
		// The level the session is at, which pi holds to what the model has.
		const level = pi.getThinkingLevel();
		pi.appendEntry(ROLE_ENTRY, {
			role: runs.role,
			model: candidateWord({ provider: model.provider, id: model.id, level }),
			rank: runs.rank,
			passed: runs.passed,
			...(kind === undefined ? {} : { kind }),
			...(warning === undefined ? {} : { warning }),
		});
	};

	/** Tell a session with a screen that its role runs as shipped, and why. */
	const shipped = (
		role: WorkRole,
		warning: string | undefined,
		ctx: ExtensionContext,
	) => {
		if (warning === undefined || !ctx.hasUI) return;
		ctx.ui.notify(
			`${ROLE_PROVIDER}/${role} runs as the package ships it, since this machine's own rows are not read: ${warning}`,
			"warning",
		);
	};

	/**
	 * Move a session whose start handed it a kind of work onto what the
	 * kind's role runs on here. The start's own model is its caller's
	 * and wins, a session started on a role is moved by its own start,
	 * and one that holds an answer or was moved already keeps its model.
	 * Where the table names nothing the session can ask, it stays on
	 * what it was started on, and its log keeps the role.
	 */
	const onKind = async ({ kind, role, ctx }: KindHanded) => {
		const started = ctx.model;
		if (started === undefined || started.provider === ROLE_PROVIDER) return;
		if (modelAsked(deps.argv())) return;
		if (answeredLast(ctx) !== undefined || startedOnRole(ctx)) return;
		const startedAt = pi.getThinkingLevel();
		const { table, warning } = await deps.settled();
		const runs = await chosen(role, table, ctx);
		if (runs.rank >= 0) {
			await move(runs, startedAt, warning, ctx, kind);
		} else {
			pi.appendEntry(ROLE_ENTRY, {
				role,
				model: candidateWord({
					provider: started.provider,
					id: started.id,
					level: startedAt,
				}),
				rank: -1,
				passed: runs.passed,
				kind,
				...(warning === undefined ? {} : { warning }),
			});
		}
		shipped(role, warning, ctx);
	};
	pi.events.on(KIND_HANDED, (said) => {
		if (isKindHanded(said)) said.moves.push(onKind(said));
	});

	// A pi from before virtual models has nothing to register a role
	// with: the rest of the extension still loads there, and no session
	// in it starts another on a role.
	if (typeof pi.registerVirtualModel !== "function") {
		rolesRegistered(false);
		return;
	}

	/**
	 * Put a session that holds answers back on the model that gave the
	 * last, at the effort it was asked at. Answers whether it is there.
	 */
	const back = async (
		last: { model: NamedModel; level?: ThinkingLevel },
		startedAt: ThinkingLevel,
		ctx: ExtensionContext,
	) => {
		const model = ctx.modelRegistry.find(last.model.provider, last.model.id);
		if (model === undefined) return false;
		if (!(await pi.setModel(model))) {
			await settleAuth(ctx, [model.provider]);
			if (!(await pi.setModel(model))) return false;
		}
		pi.setThinkingLevel(levelAsked(deps.argv()) ?? last.level ?? startedAt);
		return true;
	};

	for (const role of WORK_ROLE_NAMES) {
		pi.registerVirtualModel({
			provider: ROLE_PROVIDER,
			id: role,
			name: `Role: ${role} (${WORK_ROLES[role]})`,
			thinkingLevels: THINKING_LEVELS,
			// Reached only by a request made while the session is still on the
			// role: one that chose it from /model, or one that could not be
			// moved at its start. It stays on the model that answered it last.
			async route(request, ctx) {
				const sticky = request.failed ?? request.previous;
				if (sticky !== undefined) {
					return {
						model: sticky.model,
						thinkingLevel: sticky.thinkingLevel ?? request.thinkingLevel,
					};
				}
				const { table } = await deps.settled();
				const runs = await chosen(role, table, ctx);
				const model: Model<Api> | undefined = modelOf(runs, ctx);
				if (model === undefined) {
					const candidates = runs.passed.join(", ") || "the table names none";
					const fallback =
						runs.unread === undefined
							? "pi's settings name no default model it can ask in their place"
							: `no default model is known to take their place (${runs.unread})`;
					throw new Error(
						`${ROLE_PROVIDER}/${role} names no model this machine can ask: it has credentials for none of the role's candidates (${candidates}), and ${fallback}. Start the session on a model by name, or give the role a row this machine can ask in the roles section of the harness's config.`,
					);
				}
				return {
					model,
					thinkingLevel:
						levelAsked(deps.argv()) ?? runs.level ?? request.thinkingLevel,
				};
			},
		});
	}
	// Said once pi holds every role, for whoever starts a pi beside this
	// one on a role (lib/roles/registered.ts).
	rolesRegistered();

	pi.on("session_start", async (_event, ctx) => {
		const selected = ctx.model;
		if (selected?.provider !== ROLE_PROVIDER || !isWorkRole(selected.id)) {
			return;
		}
		const startedAt = pi.getThinkingLevel();
		const last = answeredLast(ctx);
		if (last !== undefined && (await back(last, startedAt, ctx))) return;
		const { table, warning } = await deps.settled();
		const runs = await chosen(selected.id, table, ctx);
		await move(runs, startedAt, warning, ctx);
		shipped(selected.id, warning, ctx);
	});
}
