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
 * The model is chosen once, at the start. A model changed under a
 * live session writes its whole context to the new model's cache, so
 * a table that changes reaches only sessions started after it, and
 * the one move made after a start is the move up at a compaction of
 * a session whose work has turned to building (drift.ts). A session
 * that is started again with its role named, as a parked or reloaded
 * one is, holds answers already: it is moved back onto the model that
 * answered it last, or the one it was moved up to where nothing has
 * answered it since, at the effort it was left at, whatever the table
 * says by then. Where that model can no longer be asked, it is
 * resolved as a fresh start is.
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
	MOVED_UP_TO,
	modelAsked,
	movedTo,
	ROLE_ENTRY,
	ROLE_PROVIDER,
	type RolesTable,
	resolveRole,
	type SettledRoles,
	settledRoles,
	WORK_ROLE_NAMES,
	WORK_ROLES,
	type WorkKind,
	type WorkRole,
	wasMovedUp,
} from "../../lib/roles/index.ts";
import {
	isThinkingLevel,
	THINKING_LEVELS,
	type ThinkingLevel,
} from "../../lib/thinking/index.ts";
import { registerMoveUp } from "./drift.ts";
import { machineDefault, type NamedModel } from "./machine-default.ts";

/** Why a session's log says it runs on a model its first words did not go to. */
const STRANDED =
	"it was moved after its start went on, and pi would not put it back";

/** The reasons given, as one warning, or none where there is none. */
const joined = (...reasons: ReadonlyArray<string | undefined>) =>
	reasons.filter((one) => one !== undefined).join("; ") || undefined;

/** A kind's move, as the start that handed the kind and the move itself each see it. */
interface KindMove {
	/** The kind that chose the role. */
	readonly kind: WorkKind;
	/** Whether the session's log keeps the role yet. */
	kept: boolean;
	/** The model pi is asked to move the session onto, and what finishes that move once pi has made it. */
	moving?: {
		readonly model: NonNullable<ExtensionContext["model"]>;
		readonly land: () => void;
	};
	/** What the session ran on, and at what level, as its start went on without the move. */
	went?: {
		readonly model: ExtensionContext["model"];
		readonly level: ThinkingLevel;
	};
}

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
interface MachineDefault {
	readonly model?: NamedModel;
	readonly unread?: string;
}

/** The machine's default model, as its settings name it now. */
function machineDefaultOf(
	ctx: ExtensionContext,
	deps: RolesDeps,
): MachineDefault {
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
 * where it can ask that and it is no role itself. `fallback` reads
 * that default, for a caller that asks twice and reads it once.
 */
function runsOn(
	role: WorkRole,
	table: RolesTable,
	ctx: ExtensionContext,
	deps: RolesDeps,
	fallback: () => MachineDefault = () => machineDefaultOf(ctx, deps),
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
	const { model, unread } = fallback();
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
 * was stopped is no answer. A move up counts as an answer does, at
 * the effort it left the session at: a session moved and stopped
 * before the model it was moved to has answered is put back there,
 * and not on the model it was moved from.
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
		const up = movedTo(entry);
		if (up !== undefined) {
			model = up.model;
			level = up.level ?? level;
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

	/**
	 * What `role` runs on, pi's record of credentials settled where a
	 * candidate reads as one it can't ask. It falls to the machine's
	 * default model unless `falls` says not to, as for a session that
	 * already runs on it.
	 */
	const chosen = async (
		role: WorkRole,
		table: RolesTable,
		ctx: ExtensionContext,
		falls = true,
	) => {
		// The machine's settings are read once however often the default
		// is asked for: each read waits on pi's lock, and a role whose
		// row is empty asks three times.
		let read: MachineDefault | undefined;
		const fallback = () => {
			read ??= falls ? machineDefaultOf(ctx, deps) : {};
			return read;
		};
		const first = runsOn(role, table, ctx, deps, fallback);
		if (first.rank === 0) return first;
		await settleAuth(ctx, [
			...first.passed.map((word) => candidateFrom(word)?.provider),
			fallback().model?.provider,
		]);
		return runsOn(role, table, ctx, deps, fallback);
	};

	/**
	 * Move the session, started at the level `startedAt`, onto what
	 * `runs` names, keeping `warning` beside it, and the `kind` of work
	 * that chose the role where its start handed one. It answers whether
	 * the session was moved: pi refuses a model it holds no credentials
	 * for.
	 *
	 * A start handed a kind may go on while pi is still moving it,
	 * which `handed` says. Its first request is then out on what it ran
	 * on as the start went on, so it is put back there and counts as
	 * not moved; where it can't be, as with no model then or one pi now
	 * refuses, it stays where the move left it and its log says so.
	 */
	const move = async (
		runs: RunsOn,
		startedAt: ThinkingLevel,
		warning: string | undefined,
		ctx: ExtensionContext,
		handed?: KindMove,
	) => {
		const kind = handed?.kind;
		const model = modelOf(runs, ctx);
		if (model === undefined) return false;
		let landed = false;
		/** Finish a move pi has made: its effort, and the log's entry, with `also` beside its warning. */
		const land = (also?: string) => {
			if (landed) return;
			// The start's own effort is the caller's, and the table's stands
			// where it named none. Where the table names none either, as for
			// the machine's default model, the level the session was started
			// at is put back: pi's move sets its settings' default over it.
			pi.setThinkingLevel(levelAsked(deps.argv()) ?? runs.level ?? startedAt);
			// The level the session is at, which pi holds to what the model has.
			const level = pi.getThinkingLevel();
			const said = joined(warning, also);
			pi.appendEntry(ROLE_ENTRY, {
				role: runs.role,
				model: candidateWord({ provider: model.provider, id: model.id, level }),
				rank: runs.rank,
				passed: runs.passed,
				...(kind === undefined ? {} : { kind }),
				...(said === undefined ? {} : { warning: said }),
			});
			// Only once it is written: a write that fails as the start goes
			// on is tried again when pi answers.
			landed = true;
			if (handed !== undefined) handed.kept = true;
		};
		// Already there, as where the machine starts a session on what the
		// row names first: pi is not asked, since its move would check
		// credentials the session has and set its settings' effort again.
		const on = ctx.model;
		if (on?.provider === model.provider && on.id === model.id) {
			land();
			return true;
		}
		if (handed !== undefined) handed.moving = { model, land };
		if (!(await pi.setModel(model))) return false;
		// Read once the move is in: a start that found the session on
		// the model already has landed it, and went on with it.
		const went = landed ? undefined : handed?.went;
		if (handed === undefined || went === undefined) {
			land();
			return true;
		}
		if (await putBack(went)) return false;
		land(STRANDED);
		if (ctx.hasUI) {
			ctx.ui.notify(
				`This session's kind of work, ${handed.kind}, moved it onto ${model.provider}/${model.id} after its first words went, and pi would not put it back on what it ran on then.`,
				"warning",
			);
		}
		return true;
	};

	/** Put the session back on what it ran on as its start went on. Answers whether it is there. */
	const putBack = async (went: NonNullable<KindMove["went"]>) => {
		if (went.model === undefined) return false;
		try {
			if (!(await pi.setModel(went.model))) return false;
		} catch {
			// pi holds no credentials for it any more, so the session stays
			// where the move left it, which the caller says.
			return false;
		}
		pi.setThinkingLevel(went.level);
		return true;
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
	 * A hosted conversation has no command line to read its start's
	 * model from, so whoever opens one that names a model hands it a
	 * seed saying no kind (lib/roles/handed.ts).
	 *
	 * Where the table names nothing the session can ask, where pi
	 * refuses the move or it fails, and where the start goes on
	 * without it, the session stays on what it runs on and its log
	 * keeps the role all the same, with why: once, and as the start
	 * goes on where the move is still under way, so that the entry is
	 * ahead of the first answer however the move ends. A start that
	 * goes on finding the session on the kind's model already, pi
	 * having moved it and not yet said so, lands the move there. A
	 * session with a screen is told where its kind was to move it and
	 * did not. One that runs on no model yet, as a fresh process may
	 * while its credentials settle, is moved all the same.
	 */
	const onKind = async ({ kind, role, ctx, lapses }: KindHanded) => {
		if (ctx.model?.provider === ROLE_PROVIDER) return;
		if (modelAsked(deps.argv())) return;
		if (answeredLast(ctx) !== undefined || startedOnRole(ctx)) return;
		const startedAt = pi.getThinkingLevel();
		let passed: readonly string[] = [];
		// Why this machine's own rows are not read.
		let unread: string | undefined;
		const handed: KindMove = { kind, kept: false };
		// Whether the log's entry says the session was not moved.
		let stays = false;
		/** Keep the role in the log of a session nothing moved, with `why` where its kind was to move it. */
		const keep = (why?: string) => {
			if (handed.kept) return;
			const on = ctx.model;
			const warning = joined(unread, why);
			pi.appendEntry(ROLE_ENTRY, {
				role,
				...(on === undefined
					? {}
					: {
							model: candidateWord({
								provider: on.provider,
								id: on.id,
								level: pi.getThinkingLevel(),
							}),
						}),
				rank: -1,
				passed,
				kind,
				...(warning === undefined ? {} : { warning }),
			});
			// Only once it is written: a write that fails is tried again.
			handed.kept = true;
			stays = true;
		};
		let told = false;
		/** Tell a session with a screen, once, `why` its kind did not move it. */
		const tell = (why: string) => {
			if (told || !ctx.hasUI) return;
			told = true;
			ctx.ui.notify(
				`This session's kind of work, ${kind}, moved it onto no model of ${ROLE_PROVIDER}/${role}, so it stays on what it was started on: ${why}`,
				"warning",
			);
		};
		let shippedSaid = false;
		/** Tell a session with a screen, once its table is read, why its machine's own rows are not. */
		const ship = () => {
			if (shippedSaid || unread === undefined) return;
			shippedSaid = true;
			shipped(role, unread, ctx);
		};
		const wentOn = "its start went on before it was moved";
		lapses.push(() => {
			// Said here too: a move that hangs for good never comes back to.
			ship();
			const { moving } = handed;
			const on = ctx.model;
			if (
				moving !== undefined &&
				on?.provider === moving.model.provider &&
				on.id === moving.model.id
			) {
				// pi has it on the kind's model and has yet to say so: its
				// first request goes there, so the move is in.
				moving.land();
				return;
			}
			handed.went = { model: on, level: pi.getThinkingLevel() };
			keep(wentOn);
			// Only where a move is under way: a row not yet read may name nothing.
			if (moving !== undefined) tell(wentOn);
		});
		let why: string | undefined;
		try {
			const settled = await deps.settled();
			unread = settled.warning;
			// The session already runs on its machine's default, so a row
			// that names nothing it can ask moves nothing and reads no settings.
			const runs = await chosen(role, settled.table, ctx, false);
			passed = runs.passed;
			if (runs.rank >= 0 && runs.model !== undefined) {
				if (
					handed.went === undefined &&
					(await move(runs, startedAt, unread, ctx, handed))
				) {
					ship();
					return;
				}
				if (handed.went !== undefined) {
					why = wentOn;
				} else {
					const { level } = runs;
					const refused = candidateWord({
						...runs.model,
						...(level === undefined ? {} : { level }),
					});
					passed = [...passed, refused];
					why = `pi would not move it onto ${refused}`;
				}
			}
		} catch (error) {
			// A table that can't be settled or a move that throws moves
			// nothing, and the log says why beside the role.
			why = error instanceof Error ? error.message : String(error);
		}
		keep(why);
		ship();
		// Not of a move that landed as the start went on and failed after.
		if (why !== undefined && stays) tell(why);
	};
	// A pi with no bus hands no kind (wiring/session.ts), and hears none.
	const unlisten = pi.events?.on(KIND_HANDED, (said) => {
		if (isKindHanded(said)) said.moves.push(onKind(said));
	});
	// pi's bus outlives a reload and a seed's kind is handed at every
	// start: left on, this runtime would hear it beside the next one.
	if (unlisten !== undefined) pi.on("session_shutdown", () => unlisten());
	registerMoveUp(pi, { settled: deps.settled, argv: deps.argv, chosen });

	// A pi from before virtual models has nothing to register a role
	// with: the rest of the extension still loads there, and no session
	// in it starts another on a role.
	if (typeof pi.registerVirtualModel !== "function") return;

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
	pi.on("session_start", async (_event, ctx) => {
		const selected = ctx.model;
		if (selected?.provider !== ROLE_PROVIDER || !isWorkRole(selected.id)) {
			return;
		}
		const startedAt = pi.getThinkingLevel();
		const last = answeredLast(ctx);
		if (last !== undefined && (await back(last, startedAt, ctx))) return;
		// A session moved up is one of building from then on: where the
		// model it was moved to can't be asked any more, the row it was
		// moved to says what is next, and not the role it was started on.
		const role = wasMovedUp(ctx.sessionManager.getBranch())
			? MOVED_UP_TO
			: selected.id;
		const { table, warning } = await deps.settled();
		const runs = await chosen(role, table, ctx);
		await move(runs, startedAt, warning, ctx);
		shipped(role, warning, ctx);
	});
}
