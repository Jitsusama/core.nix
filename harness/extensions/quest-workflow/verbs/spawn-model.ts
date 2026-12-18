/**
 * The model and thinking level a spawn names for its new session,
 * resolved before anything starts. Naming neither, the session runs on
 * the asking one's. A model is named as provider/id, or by an id only
 * one provider with credentials here has; one unknown, without
 * credentials, or that several providers have, is refused, since a pi
 * started on it exits at once and the spawn would answer for a session
 * already dead (WCJQSG a63a6954: two of its starts were lost so).
 *
 * A spawn may say the kind of work it hands over in a model's place,
 * and the kind's role is then named as the model (lib/roles/kinds.ts)
 * where the spawn names no model itself and starts a fresh pi on this
 * machine, whose pi holds the role as a model: the asking session's
 * own registry lists it, as it does any model a spawn may name. A pi
 * that holds none ends at once on a role, one whose table names no
 * model it can ask for the role fails its first request where its
 * settings name no default either, and
 * nothing here says what a pi on another machine holds, so anywhere
 * else the session runs on what the spawn would have started it on
 * with no kind said, and the answer says why the kind chose nothing.
 */

import { kindRefused } from "../../../lib/mesh/sprout-kind.ts";
import {
	isWorkKind,
	ROLE_PROVIDER,
	type RolesTable,
	resolveRole,
	roleOfKind,
	settledRoles,
} from "../../../lib/roles/index.ts";
import {
	isThinkingLevel,
	THINKING_LEVELS,
} from "../../../lib/thinking/index.ts";

/** A model as a spawn carries it. */
export interface NamedModel {
	readonly provider: string;
	readonly id: string;
}

/** Where the models a spawn may name are read from: pi's model registry. */
export interface ModelSource {
	getAll(): readonly NamedModel[];
	getAvailable(): readonly NamedModel[];
}

/** What a spawn asked for, of the parameters it was called with. */
export interface ModelAsked {
	readonly model?: string;
	readonly thinking?: string;
	readonly command?: string;
}

/** The asking session's own model and thinking level. */
export interface ModelCurrent {
	readonly model?: NamedModel;
	readonly thinkingLevel?: string;
}

/** The model a spawn's session runs on, and the words saying so when named. */
export type SpawnModel =
	| {
			readonly ok: true;
			readonly model?: NamedModel;
			readonly thinkingLevel?: string;
			readonly said?: string;
	  }
	| { readonly ok: false; readonly refusal: string };

/** How many providers' names a refusal of a shared id lists. */
const PROVIDERS_NAMED = 8;

/**
 * The model and level `asked` names, resolved against `models`, or the
 * asking session's where it names neither; refused, starting nothing,
 * when either can't be run.
 */
export function spawnModelOf(
	asked: ModelAsked,
	models: ModelSource,
	current: ModelCurrent,
): SpawnModel {
	const given = asked.model?.trim() || undefined;
	const thinking = asked.thinking?.trim() || undefined;
	if (given === undefined && thinking === undefined) {
		// A session still on a role hands the role on, and with it the say
		// over its effort to the table of the machine it starts on.
		return current.model?.provider === ROLE_PROVIDER
			? { ok: true, model: current.model }
			: { ok: true, ...current };
	}
	if (asked.command?.trim()) {
		return {
			ok: false,
			refusal:
				"model and thinking can't go with command, which starts what it says; name them in it (pi --model provider/id:level), or leave command out. Nothing was opened.",
		};
	}
	const [name, suffix] = splitLevel(given);
	const level = thinking ?? suffix;
	if (level !== undefined && !isThinkingLevel(level)) {
		return {
			ok: false,
			refusal: `thinking is one of ${THINKING_LEVELS.join(", ")}, not "${level}". Nothing was opened.`,
		};
	}
	const model = name === undefined ? current.model : undefined;
	const found = name === undefined ? undefined : resolved(name, models);
	if (found !== undefined && "refusal" in found) {
		return { ok: false, refusal: found.refusal };
	}
	const runs = found?.model ?? model;
	// The level rides on the model as provider/id:level, the one form every
	// way of starting reads, so with no model there is nothing to carry it.
	if (runs === undefined) {
		return {
			ok: false,
			refusal:
				"This session runs on no model to carry a thinking level; name model too. Nothing was opened.",
		};
	}
	// A role's effort is its machine's table's (lib/roles/settled.ts): the
	// asking session's own level, glued on, would read there as the
	// caller's choice and beat it. Only a level the spawn names goes.
	const thinkingLevel =
		level ??
		(runs.provider === ROLE_PROVIDER ? undefined : current.thinkingLevel);
	return {
		ok: true,
		model: runs,
		...(thinkingLevel ? { thinkingLevel } : {}),
		said: `It runs on ${runs.provider}/${runs.id}${thinkingLevel ? ` at ${thinkingLevel} thinking` : ""}, as the spawn named.`,
	};
}

/** A model a spawn's session runs on, once it is settled. */
type Runs = Extract<SpawnModel, { ok: true }>;

/** What a spawn asked for, of the parameters a kind is read beside. */
interface KindAsked extends ModelAsked {
	readonly kind?: string;
}

/**
 * Why a spawn that says `asked.kind` opens nothing, if it does: a word
 * that is no kind of work, or a kind beside a command of the caller's
 * own, which starts what it says and so takes no model from a kind.
 * A blank one is one left out, as a spawn's other blank words are.
 */
export function spawnKindRefused(asked: KindAsked): string | undefined {
	const kind = asked.kind?.trim();
	if (!kind) return undefined;
	const refused = kindRefused(kind, "hypha inoculate");
	if (refused) return `Nothing was opened: ${refused}`;
	if (!asked.command?.trim()) return undefined;
	return "kind can't go with command, which starts what it says; name a model in it (pi --model provider/id:level), or leave command out. Nothing was opened.";
}

/** Where a spawn's session starts, as far as its kind must know. */
interface Lands {
	/** It starts a fresh pi, not a session taken up again. */
	readonly fresh: boolean;
	/** The machine it starts on, where that is another than this one. */
	readonly machine?: string;
	/** What is started in pi's place there, in words; empty where pi is. */
	readonly swapped?: string;
}

/** What a spawn's session runs on once its kind is read, and what the answer says of it. */
interface OnKind {
	readonly runs: Runs;
	/** What the kind chose, or why it chose nothing; none where no kind was said. */
	readonly said?: string;
}

/**
 * What the session of a spawn that asked `asked` runs on, given
 * `runsOn`, what it would run on with no kind said: the kind's role,
 * at the effort the spawn named and no other, where `lands` says a
 * pi starts on this machine and `models`, the asking session's own
 * registry, holds the role as a model it can start one on and can ask
 * a model this machine's table, read by `settled`, names for it.
 */
export async function spawnOnKind(
	asked: KindAsked,
	runsOn: Runs,
	lands: Lands,
	models: Pick<ModelSource, "getAvailable">,
	settled: () => Promise<{ readonly table: RolesTable }> = settledRoles,
): Promise<OnKind> {
	const kind = asked.kind?.trim();
	if (!isWorkKind(kind)) return { runs: runsOn };
	const nothing = (why: string): OnKind => ({
		runs: runsOn,
		said: `Its kind, ${kind}, chose no model: ${why}.`,
	});
	if (asked.model?.trim()) {
		return nothing("the spawn names one, which wins");
	}
	if (!lands.fresh) {
		return nothing(
			"a session taken up again keeps the model it was started on",
		);
	}
	if (lands.swapped) {
		return nothing(
			`${lands.swapped} is started there in pi's place, which keeps its own`,
		);
	}
	const role = roleOfKind(kind);
	const model = `${ROLE_PROVIDER}/${role}`;
	if (lands.machine !== undefined) {
		return nothing(
			`nothing here says the pi on ${lands.machine} holds a role as a model, and one that holds none ends at once on ${model}, so it runs on what the spawn would have started it on`,
		);
	}
	const available = models.getAvailable();
	const has = (wanted: { provider: string; id: string }) =>
		available.some(
			(one) => one.provider === wanted.provider && one.id === wanted.id,
		);
	if (!has({ provider: ROLE_PROVIDER, id: role })) {
		return nothing(
			`this machine's pi holds no role as a model and would end at once on ${model}, so it runs on what the spawn would have started it on`,
		);
	}
	// A role none of whose models can be asked falls to the machine's
	// default, and fails its first request where settings name none: the
	// asking session's own model is one that answers.
	const { table } = await settled();
	if (resolveRole(table, role, has).rank < 0) {
		return nothing(
			`this machine's table names no model for ${model} that its pi can ask, so it runs on what the spawn would have started it on`,
		);
	}
	const level = asked.thinking?.trim() ? runsOn.thinkingLevel : undefined;
	const said = `Its kind, ${kind}, went as ${model}: it runs on what this machine's table names for that kind of work.`;
	return {
		runs: {
			ok: true,
			model: { provider: ROLE_PROVIDER, id: role },
			...(level ? { thinkingLevel: level } : {}),
		},
		// A conversation in a shared host reads no command line, so there
		// the table's effort stands over the one its open carried
		// (model-roles-workflow's started.ts).
		said: level
			? `${said} It thinks at ${level}, as the spawn named, except in a shared pi host, where its table's effort stands.`
			: said,
	};
}

/**
 * The model as `pi --model` takes it, as `anthropic/claude-opus-5-5:high`;
 * undefined when there is none to carry.
 */
export function modelWords(chosen: Runs): string | undefined {
	const { model, thinkingLevel } = chosen;
	if (!model) return undefined;
	const named = `${model.provider}/${model.id}`;
	return thinkingLevel ? `${named}:${thinkingLevel}` : named;
}

/** `given` and the thinking level its `:level` ending names, if it has one. */
function splitLevel(
	given: string | undefined,
): [string | undefined, string | undefined] {
	if (given === undefined) return [undefined, undefined];
	const colon = given.lastIndexOf(":");
	if (colon <= 0) return [given, undefined];
	const level = given.slice(colon + 1);
	return isThinkingLevel(level)
		? [given.slice(0, colon), level]
		: [given, undefined];
}

/**
 * The one model with credentials here that `name` names, as provider/id
 * or, failing that, as an id alone; or why none can be started.
 */
function resolved(
	name: string,
	models: ModelSource,
): { model: NamedModel } | { refusal: string } {
	const available = matching(name, models.getAvailable());
	const [only, ...more] = available;
	if (only !== undefined && more.length === 0) return { model: only };
	if (only !== undefined) {
		const named = available
			.slice(0, PROVIDERS_NAMED)
			.map((model) => `${model.provider}/${model.id}`);
		const others =
			available.length > PROVIDERS_NAMED
				? ` and ${available.length - PROVIDERS_NAMED} more`
				: "";
		return {
			refusal: `"${name}" is a model ${available.length} providers have: ${named.join(", ")}${others}. Name one as provider/id. Nothing was opened.`,
		};
	}
	const known = matching(name, models.getAll());
	if (known.length > 0) {
		return {
			refusal: `"${name}" is known here, but no provider of it has credentials on this machine, so a pi started on it couldn't run. Nothing was opened.`,
		};
	}
	return {
		refusal: `No model "${name}" is known here; name one as provider/id. Nothing was opened.`,
	};
}

/**
 * The models `name` names: as provider/id where that is one, else by
 * id alone, since an id may hold a slash of its own.
 */
function matching(name: string, models: readonly NamedModel[]): NamedModel[] {
	const slash = name.indexOf("/");
	if (slash > 0) {
		const provider = name.slice(0, slash);
		const id = name.slice(slash + 1);
		const exact = models.filter(
			(model) => model.provider === provider && model.id === id,
		);
		if (exact.length > 0) return exact;
	}
	return models.filter((model) => model.id === name);
}
