/**
 * A session whose work has drifted into building, moved up once: what
 * its log says of the move, which sessions may be moved, and how the
 * kind a compaction named is said to whoever moves one.
 *
 * A session is started on the model its kind of work runs on
 * (work.ts), and work turns: one started to lead a piece of work
 * ends up building it. As such a session's summary is written, by
 * the harness's own summariser or by pi's for a model that one can't
 * ask, it names the kind the work since the last summary has mostly
 * been (lib/compaction/summary.ts, pi-kind.ts), and where that kind
 * folds to building the session is moved onto what the build role
 * runs on, once the summary is applied and before its next request
 * (extensions/model-roles-workflow/drift.ts). A compaction is the one
 * moment a move costs little: the context is at its smallest, and the
 * new model writes it to its cache once.
 *
 * The move is up, once. Nothing moves a session down, since work
 * alternates and the stretch behind is a poor guide to a lesser
 * stretch lasting; nothing moves one between compactions, where no
 * request carries the question; and a session the person put on a
 * model, at its start or since, is never moved. A machine turns the
 * move off for its sessions with a variable or a switch file.
 */

import { readFileSync } from "node:fs";
import { join } from "node:path";
import type { ExtensionContext } from "@earendil-works/pi-coding-agent";
import { stateDir } from "../internal/paths.ts";
import { isRecord } from "../internal/record.ts";
import { isThinkingLevel, type ThinkingLevel } from "../thinking/index.ts";
import { MOVE_WAIT_MS } from "./handed.ts";
import { isWorkKind, roleOfKind, type WorkKind } from "./kinds.ts";
import {
	candidateFrom,
	isWorkRole,
	ROLE_ENTRY,
	ROLE_PROVIDER,
	type WorkRole,
} from "./work.ts";

/**
 * The role a session is moved up to: building, which the kinds
 * `build` and `study` fold to. A session started under it has
 * nowhere to be moved.
 */
export const MOVED_UP_TO: WorkRole = "build";

/**
 * The entry a session's log keeps of its move up: written once, as
 * the move lands. A session started again reads it for the model it
 * was last put on, and the spend ledger for the role its work is
 * booked to from then.
 */
export const DRIFT_ENTRY = "moved-on-drift";

/** What {@link DRIFT_ENTRY} says. */
export interface MovedOnDrift {
	/** The role the session was started under. */
	readonly from: WorkRole;
	/** The role it runs under from here. */
	readonly to: WorkRole;
	/** The kind its summary named, which folds to that role. */
	readonly kind: WorkKind;
	/** The model it was moved onto, as `provider/id`. */
	readonly model: string;
	/** The effort it was left at. */
	readonly effort: ThinkingLevel;
	/** The compaction whose summary named the kind, by its entry's id. */
	readonly compaction: string;
}

/** A model by its provider and id. */
interface Named {
	readonly provider: string;
	readonly id: string;
}

/** What a custom entry of type `customType` holds, or nothing where `entry` is none. */
function kept(entry: unknown, customType: string): unknown {
	if (!isRecord(entry)) return undefined;
	if (entry.type !== "custom" || entry.customType !== customType) {
		return undefined;
	}
	return entry.data ?? {};
}

/** The model a branch's entry says its session was put on; nothing where it is no such entry. */
function changedTo(entry: unknown): Named | undefined {
	if (!isRecord(entry) || entry.type !== "model_change") return undefined;
	const { provider, modelId } = entry;
	if (typeof provider !== "string" || typeof modelId !== "string") {
		return undefined;
	}
	return { provider, id: modelId };
}

/** Whether `one` and `other` are the same model. */
function same(one: Named, other: Named): boolean {
	return one.provider === other.provider && one.id === other.id;
}

/**
 * The row a session may be moved up from: the role its start put it
 * on, where that is not building, its log holds no move, and it has
 * been on the model its start left it on ever since, as it is `on`
 * now. A session put on another model since, as by `/model`, is on
 * the person's choice and not its row's, so it has no row to move up
 * from, and coming back to the start's model is as much their choice.
 * The log says no word of who made a change, so a move of this
 * harness's own that was put back reads as their choice too, and
 * that session is left where it is for good. A change to the start's
 * own model, or to a role, is what a start writes as it puts a
 * session back, and is nobody's choice; so a person who picks the
 * very model the start left it on, or a role and then that model,
 * reads as having chosen nothing. The last entry of its start is the one
 * read, since a start that could not put the session back writes a
 * second saying where it stayed.
 */
export function movesUpFrom(
	branch: readonly unknown[],
	on: Named | undefined,
): WorkRole | undefined {
	let started: unknown;
	let since: Named[] = [];
	for (const entry of branch) {
		if (kept(entry, DRIFT_ENTRY) !== undefined) return undefined;
		const start = kept(entry, ROLE_ENTRY);
		if (start !== undefined) {
			started = start;
			since = [];
			continue;
		}
		const to = changedTo(entry);
		if (to !== undefined && to.provider !== ROLE_PROVIDER) since.push(to);
	}
	if (!isRecord(started) || on === undefined) return undefined;
	const { role, model } = started;
	if (typeof role !== "string" || !isWorkRole(role) || role === MOVED_UP_TO) {
		return undefined;
	}
	const left = typeof model === "string" ? candidateFrom(model) : undefined;
	if (left === undefined || !same(left, on)) return undefined;
	return since.every((to) => same(to, left)) ? role : undefined;
}

/**
 * Set to `off` in a session's environment, no summary of it is asked
 * for its kind, so nothing moves it up.
 */
export const MOVE_UP_ENV = "PI_MOVE_UP";

/**
 * The file that turns the move up off for every session of this
 * machine, those already running too, with a line `off`: it is read
 * as each summary is asked for, where a session's environment reaches
 * it only at its start.
 */
export function moveUpSwitch(): string {
	return join(stateDir("model-roles-workflow"), "move-up");
}

/**
 * Whether the move up is off for a session of this machine, by
 * {@link MOVE_UP_ENV} or by {@link moveUpSwitch}. No variable and no
 * switch leave it on.
 */
export function moveUpOff(
	env: NodeJS.ProcessEnv = process.env,
	switchPath: string = moveUpSwitch(),
): boolean {
	if (env[MOVE_UP_ENV]?.trim() === "off") return true;
	try {
		return readFileSync(switchPath, "utf8")
			.split("\n")
			.some((line) => line.trim() === "off");
	} catch {
		// No switch is the usual case: the variable alone decides.
		return false;
	}
}

/** The models the log of `branch` says its session was put on, oldest first. */
export function modelsSetIn(
	branch: readonly unknown[],
): readonly { readonly provider: string; readonly id: string }[] {
	return branch.flatMap((entry) => changedTo(entry) ?? []);
}

/** Whether the log of `branch` says its session was moved up. */
export function wasMovedUp(branch: readonly unknown[]): boolean {
	return branch.some((entry) => kept(entry, DRIFT_ENTRY) !== undefined);
}

/**
 * The model, and the effort, the move `entry` records put its session
 * on; nothing where `entry` is no such entry or names no model.
 */
export function movedTo(
	entry: unknown,
): { model: Named; level?: ThinkingLevel } | undefined {
	const data = kept(entry, DRIFT_ENTRY);
	if (!isRecord(data) || typeof data.model !== "string") return undefined;
	const named = candidateFrom(data.model);
	if (named === undefined) return undefined;
	const { effort } = data;
	const level =
		typeof effort === "string" && isThinkingLevel(effort) ? effort : undefined;
	return {
		model: { provider: named.provider, id: named.id },
		...(level === undefined ? {} : { level }),
	};
}

/** The channel of a session's bus the kind a compaction named is said on. */
export const KIND_NAMED = "session:kind-named:v1";

/** The kind a compaction's summary named, as it is said on its session's bus. */
export interface KindNamed {
	/** The kind the work since the last summary has mostly been. */
	readonly kind: WorkKind;
	/** The role it folds to. */
	readonly role: WorkRole;
	/** The compaction whose summary named it, by its entry's id. */
	readonly compaction: string;
	/** The session that compacted. */
	readonly ctx: ExtensionContext;
	/**
	 * What each listener does of it, added as it hears: the compaction's
	 * end waits each out, so a session is moved before its next request
	 * and before anything else acts on the compaction having landed.
	 */
	readonly moves: Promise<unknown>[];
	/**
	 * Whether the compaction's end has stopped waiting for `moves` and
	 * gone on. A listener that has not moved the session by then moves
	 * nothing: its next request may be out, and the person may have put
	 * it on a model since.
	 */
	readonly lapsed: () => boolean;
}

/** Whether `said` on {@link KIND_NAMED} is a compaction's named kind. */
export function isKindNamed(said: unknown): said is KindNamed {
	return (
		isRecord(said) &&
		isWorkKind(said.kind) &&
		typeof said.compaction === "string" &&
		Array.isArray(said.moves) &&
		typeof said.lapsed === "function"
	);
}

/**
 * Say on `events` the `kind` the summary of the compaction `compaction`
 * named for the session of `ctx`, and wait out what its listeners do
 * of it, for `waitMs` at most. A listener that fails moves nothing,
 * and one not done in that time is told the wait is over, which it
 * reads before it moves anything: pi holds a session in its
 * compaction until this returns, and a provider's credentials that
 * can't be reached must not hold it there.
 */
export async function sayKindNamed(
	events: { emit(channel: string, data: unknown): void },
	ctx: ExtensionContext,
	kind: WorkKind,
	compaction: string,
	waitMs: number = MOVE_WAIT_MS,
): Promise<void> {
	let over = false;
	const named: KindNamed = {
		kind,
		role: roleOfKind(kind),
		compaction,
		ctx,
		moves: [],
		lapsed: () => over,
	};
	events.emit(KIND_NAMED, named);
	if (named.moves.length === 0) return;
	let bound: ReturnType<typeof setTimeout> | undefined;
	const waited = new Promise<void>((done) => {
		bound = setTimeout(() => {
			over = true;
			done();
		}, waitMs);
	});
	await Promise.race([Promise.allSettled(named.moves), waited]);
	clearTimeout(bound);
}
