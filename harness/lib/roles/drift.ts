/**
 * A session whose work has drifted into building, moved up once: what
 * its log says of the move, which sessions may be moved, and how the
 * kind a compaction named is said to whoever moves one.
 *
 * A session is started on the model its kind of work runs on
 * (work.ts), and work turns: one started to find a cause ends up
 * building the fix. As the harness's own summariser writes such a
 * session's summary it names the kind the work since the last summary
 * has mostly been (lib/compaction/summary.ts), and where that kind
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
 * model, at its start or since, is never moved.
 */

import type { ExtensionContext } from "@earendil-works/pi-coding-agent";
import { isRecord } from "../internal/record.ts";
import { isThinkingLevel, type ThinkingLevel } from "../thinking/index.ts";
import { MOVE_WAIT_MS } from "./handed.ts";
import { isWorkKind, roleOfKind, type WorkKind } from "./kinds.ts";
import {
	candidateFrom,
	isWorkRole,
	ROLE_ENTRY,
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

/**
 * The row a session may be moved up from: the role its start put it
 * on, where that is not building, its log holds no move, and it is
 * still `on` the model its start left it on. A session moved to
 * another model since, as by `/model`, is on the person's choice and
 * not its row's, so it has no row to move up from. The last entry of
 * its start is the one read, since a start that could not put the
 * session back writes a second saying where it stayed.
 */
export function movesUpFrom(
	branch: readonly unknown[],
	on: Named | undefined,
): WorkRole | undefined {
	let started: unknown;
	for (const entry of branch) {
		if (kept(entry, DRIFT_ENTRY) !== undefined) return undefined;
		started = kept(entry, ROLE_ENTRY) ?? started;
	}
	if (!isRecord(started) || on === undefined) return undefined;
	const { role, model } = started;
	if (typeof role !== "string" || !isWorkRole(role) || role === MOVED_UP_TO) {
		return undefined;
	}
	const left = typeof model === "string" ? candidateFrom(model) : undefined;
	return left?.provider === on.provider && left.id === on.id ? role : undefined;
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
}

/** Whether `said` on {@link KIND_NAMED} is a compaction's named kind. */
export function isKindNamed(said: unknown): said is KindNamed {
	return (
		isRecord(said) &&
		isWorkKind(said.kind) &&
		typeof said.compaction === "string" &&
		Array.isArray(said.moves)
	);
}

/**
 * Say on `events` the `kind` the summary of the compaction `compaction`
 * named for the session of `ctx`, and wait out what its listeners do
 * of it, for `waitMs` at most. A listener that fails moves nothing,
 * and one not done in that time is left to finish by itself: pi holds
 * a session in its compaction until this returns, and a provider's
 * credentials that can't be reached must not hold it there.
 */
export async function sayKindNamed(
	events: { emit(channel: string, data: unknown): void },
	ctx: ExtensionContext,
	kind: WorkKind,
	compaction: string,
	waitMs: number = MOVE_WAIT_MS,
): Promise<void> {
	const named: KindNamed = {
		kind,
		role: roleOfKind(kind),
		compaction,
		ctx,
		moves: [],
	};
	events.emit(KIND_NAMED, named);
	if (named.moves.length === 0) return;
	let bound: ReturnType<typeof setTimeout> | undefined;
	const waited = new Promise<void>((done) => {
		bound = setTimeout(done, waitMs);
	});
	await Promise.race([Promise.allSettled(named.moves), waited]);
	clearTimeout(bound);
}
