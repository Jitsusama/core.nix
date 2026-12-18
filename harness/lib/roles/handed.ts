/**
 * The kind of work a start hands its session, read where the session
 * starts: the machine it landed on chooses what it runs on.
 *
 * A sprout says the kind of work it hands over, and its node lays the
 * word in the seed it hands the session it starts, under `kind`
 * (mycelium's sprout.rs). That is the kind of work and no hypha's
 * kind, nor a document's. The session's own harness reads it here
 * and says it on the session's bus before the start's first words
 * go, and whoever knows this machine's roles table moves the session
 * onto what the kind's role runs on (extensions/model-roles-workflow/
 * started.ts). Whoever asked for the start said no model and knew
 * nothing of this machine.
 *
 * A seed that says no kind, or a word that is none here, hands none
 * and the session stays on what it was started on: a harness from
 * before a kind, or one that knows fewer of them, starts the session
 * all the same. So does a move that fails or takes too long: the
 * start waits for it only so long, tells each listener as it goes on
 * without one, and no start is lost to its kind.
 *
 * A start that names its own model keeps it, so its seed is handed on
 * saying no kind where the start is passed to a host, which shows its
 * session no command line to read the model from
 * ({@link seedSayingNoKind}).
 */

import type { ExtensionContext } from "@earendil-works/pi-coding-agent";
import { isRecord } from "../internal/record.ts";
import { isWorkKind, roleOfKind, type WorkKind } from "./kinds.ts";
import type { WorkRole } from "./work.ts";

/** The shapes of a seed a node hands a session: one it makes a hypha from, and one that names the hypha it works. */
const SEED_SHAPES: readonly unknown[] = [1, 2];

/**
 * The kind of work the seed in `raw` hands its session: its `kind`,
 * where the seed is one a node makes and the word is a kind here.
 */
export function seedKind(raw: string | undefined): WorkKind | undefined {
	if (!raw?.trim()) return undefined;
	let seed: unknown;
	try {
		seed = JSON.parse(raw);
	} catch {
		// No seed at all, which hands no kind.
		return undefined;
	}
	if (!isRecord(seed) || !SEED_SHAPES.includes(seed.v)) return undefined;
	return isWorkKind(seed.kind) ? seed.kind : undefined;
}

/**
 * The seed in `raw` saying no kind of work, for a start that names
 * its own model: the seed as it came where it says none. A kind is
 * left out whatever its word or the seed's shape, since the host
 * that reads it may know kinds and shapes this pi doesn't.
 */
export function seedSayingNoKind(raw: string): string {
	let seed: unknown;
	try {
		seed = JSON.parse(raw);
	} catch {
		// No seed at all, which says no kind.
		return raw;
	}
	if (!isRecord(seed) || !("kind" in seed)) return raw;
	const { kind: _left, ...rest } = seed;
	return JSON.stringify(rest);
}

/**
 * How long a start waits for its kind's move, in milliseconds. A
 * move reads the machine's table and asks pi for the model, and pi
 * checks the provider's credentials first, which takes a moment;
 * one that hangs, as on a provider's login that can't be reached,
 * must not hold a session that would have started without a kind.
 * A compaction's end waits as long for a move up (drift.ts), which
 * asks pi the same and must not hold a session in its compaction.
 */
export const MOVE_WAIT_MS = 15_000;

/** The channel of a session's bus a start's kind of work is said on. */
export const KIND_HANDED = "session:kind-handed:v1";

/** A start's kind of work, as it is said on its session's bus. */
export interface KindHanded {
	/** The kind the start handed over. */
	readonly kind: WorkKind;
	/** The role it folds to. */
	readonly role: WorkRole;
	/** The session that was started. */
	readonly ctx: ExtensionContext;
	/**
	 * What each listener does of it, added as it hears: the start waits
	 * each out before its first words go, so a session is moved before
	 * its first request and never under an answer.
	 */
	readonly moves: Promise<unknown>[];
	/**
	 * What each listener does as the start goes on without its move,
	 * added as it hears and run before the start's next step: what a
	 * listener would say of the start is said ahead of its first words,
	 * however long its move then takes, and a listener told so moves
	 * nothing after, since a move then would land under an answer. Each
	 * is run and not waited on, so it does its work before it returns.
	 */
	readonly lapses: Array<() => void>;
}

/** Whether `said` on {@link KIND_HANDED} is a start's kind of work. */
export function isKindHanded(said: unknown): said is KindHanded {
	return (
		isRecord(said) &&
		isWorkKind(said.kind) &&
		Array.isArray(said.moves) &&
		Array.isArray(said.lapses)
	);
}

/**
 * Say the kind of work the seed `raw` hands the session of `ctx` on
 * `events`, and wait out what its listeners do of it, for `waitMs`
 * at most. Nothing is said of a seed that hands none, and a listener
 * that fails, or is not done in that time, leaves the session on
 * what it was started on.
 */
export async function handKind(
	events: { emit(channel: string, data: unknown): void },
	ctx: ExtensionContext,
	raw: string | undefined,
	waitMs: number = MOVE_WAIT_MS,
): Promise<void> {
	const kind = seedKind(raw);
	if (kind === undefined) return;
	const handed: KindHanded = {
		kind,
		role: roleOfKind(kind),
		ctx,
		moves: [],
		lapses: [],
	};
	events.emit(KIND_HANDED, handed);
	if (handed.moves.length === 0) return;
	let bound: ReturnType<typeof setTimeout> | undefined;
	const waited = new Promise<void>((done) => {
		bound = setTimeout(() => {
			for (const lapse of handed.lapses) {
				try {
					lapse();
				} catch {
					// A listener that can't say so leaves the start as it is.
				}
			}
			done();
		}, waitMs);
	});
	await Promise.race([Promise.allSettled(handed.moves), waited]);
	clearTimeout(bound);
}
