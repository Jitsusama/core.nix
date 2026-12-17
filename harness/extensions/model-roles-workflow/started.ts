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
 * The move is once and never again. A model changed under a live
 * session writes its whole context to the new model's cache, so a
 * table that changes reaches only sessions started after it, and a
 * session that already holds an answer is never moved: one that chose
 * a role from `/model`, or was reloaded or resumed on one, goes on
 * asking the model that answered it last.
 *
 * Where the model a role was moved onto can't be asked at the
 * session's first call, the session is moved to the role's next
 * candidate before pi asks again: it has no cache to lose yet. It is
 * never moved to a model that already failed it, and where none is
 * left it stays and pi's own retries stand. After its first answer it
 * stays where it is and waits, as any session does.
 */

import type { Api, Model } from "@earendil-works/pi-ai";
import type {
	ExtensionAPI,
	ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import { commandLine } from "../../lib/internal/session/person-behind.ts";
import { onTurnBoundary } from "../../lib/internal/session/turn-end.ts";
import {
	candidateWord,
	isWorkRole,
	levelAsked,
	ROLE_PROVIDER,
	resolveRole,
	type SettledRoles,
	settledRoles,
	WORK_ROLE_NAMES,
	WORK_ROLES,
	type WorkRole,
} from "../../lib/roles/index.ts";
import {
	THINKING_LEVELS,
	type ThinkingLevel,
} from "../../lib/thinking/index.ts";
import { machineDefault, type NamedModel } from "./machine-default.ts";

/** The entry a session's log keeps of the role it was started on. */
export const ROLE_ENTRY = "started-on-role";

/** What says a provider can't be reached, rather than that the request is wrong. */
const UNREACHABLE =
	/\b(ECONNREFUSED|ECONNRESET|ENOTFOUND|ETIMEDOUT|EAI_AGAIN|fetch failed|connection error|socket hang up|overloaded|unavailable|bad gateway|gateway timeout|50[0234]|529)\b/iu;

/** What says a provider doesn't serve the model asked of it. */
const NOT_SERVED =
	/\b(404|not_found_error|model_not_found|not found|does not exist|not deployed)\b/iu;

/**
 * Whether `error` says the model can't be asked from here at all: its
 * provider can't be reached, or doesn't serve it to this machine's
 * credentials, as a table written for every machine may name. A rate
 * limit is pi's to retry, and a refused key or a spent cap is the
 * person's to mend, where another model would only hide it.
 */
export function saysCannotAsk(error: string | undefined): boolean {
	return (
		error !== undefined && (UNREACHABLE.test(error) || NOT_SERVED.test(error))
	);
}

/** What the wiring reads of its surroundings, so a test gives its own. */
export interface RolesDeps {
	/** This machine's table. */
	readonly settled: () => Promise<SettledRoles>;
	/** The words this pi was started with: none in a pi host, whose command line is no session's. */
	readonly argv: () => readonly string[];
	/** The model a session started in `cwd` runs on where its start names none. */
	readonly machineDefault: (cwd: string) => NamedModel | undefined;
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

/** A model as the set of those that failed keeps it. */
const keyOf = (model: NamedModel) => `${model.provider}/${model.id}`;

/** Whether this session can ask a model now, leaving out those that `failed` it. */
function asks(ctx: ExtensionContext, failed: ReadonlySet<string>) {
	const available = ctx.modelRegistry.getAvailable();
	return (wanted: NamedModel) =>
		!failed.has(keyOf(wanted)) &&
		available.some(
			(model) => model.provider === wanted.provider && model.id === wanted.id,
		);
}

/**
 * What `role` runs on in this session: the first of its candidates the
 * session can ask, else the machine's default model where it can ask
 * that and it is no role itself.
 */
async function runsOn(
	role: WorkRole,
	ctx: ExtensionContext,
	deps: RolesDeps,
	failed: ReadonlySet<string> = new Set(),
): Promise<RunsOn> {
	const { table } = await deps.settled();
	const has = asks(ctx, failed);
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
	const fallback = machineDefaultOf(ctx, deps);
	const asked =
		fallback !== undefined &&
		fallback.provider !== ROLE_PROVIDER &&
		has(fallback);
	return { role, rank: -1, passed, ...(asked ? { model: fallback } : {}) };
}

/** The machine's default model, or nothing where its settings can't be read. */
function machineDefaultOf(
	ctx: ExtensionContext,
	deps: RolesDeps,
): NamedModel | undefined {
	try {
		return deps.machineDefault(ctx.cwd);
	} catch {
		// Settings that can't be read name no default, and the role then
		// resolves to nothing, which its caller says in its own words.
		return undefined;
	}
}

/** How every role resolves in this session, in the order they are said. */
export async function resolvedHere(
	ctx: ExtensionContext,
	deps: RolesDeps = DEPS,
): Promise<{ resolved: RunsOn[]; warning?: string }> {
	const { warning } = await deps.settled();
	const resolved: RunsOn[] = [];
	for (const role of WORK_ROLE_NAMES) {
		resolved.push(await runsOn(role, ctx, deps));
	}
	return { resolved, ...(warning === undefined ? {} : { warning }) };
}

/** Whether the session's branch holds an answer, and so a cache a move would lose. */
function answered(ctx: ExtensionContext): boolean {
	return ctx.sessionManager
		.getBranch()
		.some(
			(entry) => entry.type === "message" && entry.message.role === "assistant",
		);
}

/** The role a session was started on, the model it stands on and those that failed it. */
interface Started {
	readonly role: WorkRole;
	/** The level pi started the session at, before any move. */
	readonly level: ThinkingLevel;
	on: string;
	readonly failed: Set<string>;
	answered: boolean;
}

/** Register every role as a model, and move a session started on one. */
export function registerWorkRoles(pi: ExtensionAPI, deps: RolesDeps = DEPS) {
	let started: Started | undefined;

	/** The model `runs` names, as pi's registry holds it. */
	const modelOf = (runs: RunsOn, ctx: ExtensionContext) =>
		runs.model === undefined
			? undefined
			: ctx.modelRegistry.find(runs.model.provider, runs.model.id);

	/**
	 * Move the session, started at the level `startedAt`, onto what
	 * `runs` names, answering the model it moved to.
	 */
	const move = async (
		runs: RunsOn,
		startedAt: ThinkingLevel,
		ctx: ExtensionContext,
	) => {
		const model = modelOf(runs, ctx);
		if (model === undefined || !(await pi.setModel(model))) return undefined;
		// The start's own effort is the caller's, and the table's stands
		// where it named none. Where the table names none either, as for
		// the machine's default model, the level the session was started
		// at is put back: pi's move sets its settings' default over it.
		const level = levelAsked(deps.argv()) ?? runs.level ?? startedAt;
		pi.setThinkingLevel(level);
		pi.appendEntry(ROLE_ENTRY, {
			role: runs.role,
			model: candidateWord({ provider: model.provider, id: model.id, level }),
			rank: runs.rank,
			passed: runs.passed,
		});
		return model;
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
				const runs = await runsOn(role, ctx, deps);
				const model: Model<Api> | undefined = modelOf(runs, ctx);
				if (model === undefined) {
					throw new Error(
						`${ROLE_PROVIDER}/${role} names no model this machine can ask: it has credentials for none of the role's candidates (${runs.passed.join(", ") || "the table names none"}), and pi's settings name no default model it can ask in their place. Start the session on a model by name, or give the role a row this machine can ask in the roles section of the harness's config.`,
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

	pi.on("session_start", async (_event, ctx) => {
		const selected = ctx.model;
		if (selected?.provider !== ROLE_PROVIDER || !isWorkRole(selected.id)) {
			return;
		}
		if (answered(ctx)) return;
		const level = pi.getThinkingLevel();
		const runs = await runsOn(selected.id, ctx, deps);
		const model = await move(runs, level, ctx);
		if (model !== undefined) {
			started = {
				role: selected.id,
				level,
				on: keyOf(model),
				failed: new Set(),
				answered: false,
			};
		}
	});

	// The boundary itself, since the move must be made before pi asks
	// again; and only until the first answer, since pi builds the whole
	// context twice a turn for whoever listens there.
	onTurnBoundary(
		pi,
		async (event, ctx) => {
			if (started === undefined || started.answered) return;
			const message = event.message;
			if (message.role !== "assistant") return;
			if (message.stopReason !== "error") {
				started.answered = true;
				return;
			}
			if (!saysCannotAsk(message.errorMessage)) return;
			started.failed.add(started.on);
			const next = await runsOn(started.role, ctx, deps, started.failed);
			const model = await move(next, started.level, ctx);
			if (model !== undefined) started.on = keyOf(model);
		},
		() => started !== undefined && !started.answered,
	);
}
