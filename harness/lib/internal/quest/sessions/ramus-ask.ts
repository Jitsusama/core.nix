/**
 * A ramus asked for over the bus, and taken back over it.
 *
 * The mesh starts a piece of a session's hypha as a lane that extends a
 * ramus under that hypha, and the ramus is made before the lane is
 * asked for, where the session stands. The hypha workflow makes
 * hyphae, and the mesh asks it to: neither imports the other. Where no
 * lane began, the mesh asks for the ramus it was made to be taken back,
 * so none is left that nothing extends.
 *
 * An ask for a ramus carries the session's context as the tool call
 * was given it, since a hypha is made by the session that asks. The
 * first answer counts, and none in time is an answer too: the mesh then
 * starts the piece as a cell of its own.
 */

import type {
	EventBus,
	ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import { isRecord } from "../../record.ts";

/** Asked on the bus for a ramus under the session's hypha. */
const RAMUS_ASK = "quest:ramus-ask:v1";

/** Asked on the bus to take back a ramus no lane began for. */
const RAMUS_BACK_ASK = "quest:ramus-back-ask:v1";

/**
 * How long a ramus is waited for: its making reads the hyphae, asks the
 * session's node of its start and, on a cloud machine, asks that node
 * to share it, twenty seconds at the most.
 */
const RAMUS_WAIT_MS = 90_000;

/** What asking for a ramus came to. */
export type Ramus =
	/**
	 * A ramus stands under the hypha `under`: germinated by this ask, or,
	 * where `made` is false, a live one of the same title found there.
	 */
	| { readonly ramus: string; readonly under: string; readonly made: boolean }
	/** The session extends no hypha, so there is none to branch from. */
	| { readonly none: true }
	/** None was made, and why, in the workflow's words. */
	| { readonly refused: string }
	/** Nothing answered in time: no hypha workflow, or a disk too slow. */
	| { readonly unanswered: true };

/** A ramus to make: its title, its note and the session that asks. */
export interface RamusWanted {
	readonly title: string;
	/** What done is, as the lane's own words say it. */
	readonly note: string;
	readonly session: ExtensionContext;
}

/** A ramus to take back: its id, and why. */
export interface RamusBack {
	readonly ramus: string;
	readonly why: string;
}

/** What taking a ramus back came to: taken, or why it stands. */
export type TakenBack = { readonly back: true } | { readonly stands: string };

/**
 * Ask on `bus`, on `channel`, what `asked` says, waiting `waitMs` at
 * most; the first answer counts, and `silent` is the answer where none
 * comes in time or the bus can't be said on. An answer that comes
 * after the wait gave up is handed to `late`, where one is given,
 * since what it says was made may then be nobody's.
 */
function askedOn<Asked extends object, Came>(
	bus: Pick<EventBus, "emit">,
	channel: string,
	asked: Asked,
	waitMs: number,
	silent: Came,
	late?: (came: Came) => void,
): Promise<Came> {
	return new Promise((settle) => {
		let settled = false;
		const once = (came: Came): void => {
			if (settled) {
				if (came !== silent) late?.(came);
				return;
			}
			settled = true;
			clearTimeout(timer);
			settle(came);
		};
		const timer = setTimeout(() => once(silent), waitMs);
		try {
			bus.emit(channel, { ...asked, answer: once });
		} catch {
			// A bus nobody can say on, after a reload: nothing can answer.
			once(silent);
		}
	});
}

/**
 * Answer every ask on `bus`'s `channel` that `reads` as one with what
 * `judge` says of it, and with `failed` of the error where it throws.
 * Returns a disposer.
 */
function answeredOn<Asked, Came>(
	bus: EventBus,
	channel: string,
	reads: (data: unknown) => data is Asked & { answer: (came: Came) => void },
	judge: (asked: Asked) => Promise<Came>,
	failed: (why: string) => Came,
): () => void {
	return bus.on(channel, (data) => {
		if (!reads(data)) return;
		judge(data).then(data.answer, (error: unknown) =>
			data.answer(
				failed(error instanceof Error ? error.message : String(error)),
			),
		);
	});
}

/** Why a ramus germinated after its ask gave up waiting is regressed. */
const CAME_LATE =
	"mesh_sprout germinated it for a piece whose ask gave up waiting, which started as a cell of its own";

/**
 * Ask on `bus` for the ramus `wanted` under the session's hypha. One
 * germinated only after the wait gave up is asked back, since the
 * piece has by then started as a cell of its own and nothing would
 * extend it.
 */
export function askRamus(
	bus: Pick<EventBus, "emit">,
	wanted: RamusWanted,
	waitMs: number = RAMUS_WAIT_MS,
): Promise<Ramus> {
	return askedOn<RamusWanted, Ramus>(
		bus,
		RAMUS_ASK,
		wanted,
		waitMs,
		{ unanswered: true },
		(came) => {
			if (!("ramus" in came && came.made)) return;
			void askRamusBack(bus, { ramus: came.ramus, why: CAME_LATE }, waitMs);
		},
	);
}

/** Answer every ask for a ramus on `bus` with what `make` comes to. */
export function answerRamus(
	bus: EventBus,
	make: (wanted: RamusWanted) => Promise<Ramus>,
): () => void {
	return answeredOn(bus, RAMUS_ASK, isRamusWanted, make, (refused) => ({
		refused,
	}));
}

/** Ask on `bus` that the ramus `back` names be taken back. */
export function askRamusBack(
	bus: Pick<EventBus, "emit">,
	back: RamusBack,
	waitMs: number = RAMUS_WAIT_MS,
): Promise<TakenBack> {
	return askedOn<RamusBack, TakenBack>(bus, RAMUS_BACK_ASK, back, waitMs, {
		stands: "nothing answered the ask to take it back in time",
	});
}

/** Answer every ask to take a ramus back on `bus` with what `take` comes to. */
export function answerRamusBack(
	bus: EventBus,
	take: (back: RamusBack) => Promise<TakenBack>,
): () => void {
	return answeredOn(bus, RAMUS_BACK_ASK, isRamusBack, take, (stands) => ({
		stands,
	}));
}

/** Whether `data` carries a call to answer it. */
function isAsk(data: unknown): data is Record<string, unknown> {
	return isRecord(data) && typeof data.answer === "function";
}

/** Whether `data` is an ask for a ramus: a title, a note and a session. */
function isRamusWanted(
	data: unknown,
): data is RamusWanted & { answer: (came: Ramus) => void } {
	return (
		isAsk(data) &&
		typeof data.title === "string" &&
		typeof data.note === "string" &&
		isRecord(data.session)
	);
}

/** Whether `data` is an ask to take a ramus back: its id, and why. */
function isRamusBack(
	data: unknown,
): data is RamusBack & { answer: (came: TakenBack) => void } {
	return (
		isAsk(data) &&
		typeof data.ramus === "string" &&
		typeof data.why === "string"
	);
}
