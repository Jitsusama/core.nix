/**
 * A landing its session takes back from its person's list, and the
 * ask by which the session's away tool has its peer take one back.
 *
 * What a session lands is a row on its person's list until they read
 * it, and a session had no way to take one off. On 16 December 2026 a
 * shell sent the "read" only the person's launcher sends, so their
 * record said they had read three landings they never opened. A
 * session that said a landing by mistake now takes it back itself:
 * its presence says the landing `withdrawn`, by its `ref` and its
 * `at` letter for letter, and whatever lists landings for the person
 * leaves that row out and marks nothing read. The landing stays a
 * landing, kept in the presence and in the month's history as it was
 * said, since what merged stays merged.
 *
 * A mark is said for as long as the presence says its landing, so a
 * reader that starts later hears it, and no longer: a ref that lands
 * again is another landing, said at another time, and carries none.
 * Nothing takes a mark away.
 *
 * An approval and a session's posts are not a session's to take
 * back: each is the person's record of what went out in their name
 * on no line of theirs, and an approval's row is where they withdraw
 * the review (approvals.ts).
 *
 * The peer that keeps a session's landings lives in another
 * extension than the tool, so the tool asks on pi's bus
 * ({@link LANDING_WITHDRAW_ASK}) and whoever keeps the peer fills the
 * ask before `emit` returns, as it does what the mesh holds of a
 * session (own-on-mesh.ts). An ask nobody fills took nothing back.
 */

import { isRecord } from "../record.ts";
import type { Landing } from "./landings.ts";

/** A landing its session took back from its person's list. */
export interface LandingWithdrawn {
	/** The landing's `ref`, letter for letter. */
	readonly ref: string;
	/** The landing's `at`, letter for letter: a ref said again is another landing. */
	readonly at: string;
	/** When its session took it back, as an ISO time. */
	readonly withdrawn: string;
}

/** Whether a payload is a {@link LandingWithdrawn}, as this version says one. */
export function isLandingWithdrawn(data: unknown): data is LandingWithdrawn {
	if (!isRecord(data)) return false;
	const { ref, at, withdrawn } = data;
	return (
		typeof ref === "string" &&
		ref !== "" &&
		typeof at === "string" &&
		at !== "" &&
		typeof withdrawn === "string" &&
		!Number.isNaN(Date.parse(withdrawn))
	);
}

/** The mark among `marks` of `landing`: its ref and its time, letter for letter. */
function markOf(
	landing: Landing,
	marks: readonly LandingWithdrawn[],
): LandingWithdrawn | undefined {
	return marks.find(
		(mark) => mark.ref === landing.ref && mark.at === landing.at,
	);
}

/** Whether `landing` is the person's record of an approval or of posts. */
const isTheirs = (landing: Landing): boolean =>
	landing.approval !== undefined || landing.posted !== undefined;

/**
 * The marks among `marks` whose landing `landings` holds, one a
 * landing, in the landings' order: what a presence that says
 * `landings` says taken back.
 */
export function withdrawnAmong(
	landings: readonly Landing[],
	marks: readonly LandingWithdrawn[],
): LandingWithdrawn[] {
	return landings.flatMap((landing) => markOf(landing, marks) ?? []);
}

/** The landings of `landings` a session can still take back. */
export function leftToTakeBack(
	landings: readonly Landing[],
	marks: readonly LandingWithdrawn[],
): Landing[] {
	return landings.filter(
		(landing) => !isTheirs(landing) && markOf(landing, marks) === undefined,
	);
}

/**
 * What became of a landing asked back: `taken` now, with its mark;
 * `already` taken back before, with the mark it has; `theirs`, the
 * person's record of an approval or of posts, which no session takes
 * back; or `none`, where the session holds no landing of that ref.
 */
export type LandingTakeBack =
	| {
			readonly how: "taken" | "already";
			readonly landing: Landing;
			readonly mark: LandingWithdrawn;
	  }
	| { readonly how: "theirs"; readonly landing: Landing }
	| { readonly how: "none" };

/**
 * What becomes of the landing of `ref` among `landings`, a session's
 * own, asked back at `now` with `marks` taken back before: read only,
 * so its caller keeps the mark of one `taken`. A ref names a landing
 * whole, the case of its letters aside.
 */
export function takeBackLanding(
	landings: readonly Landing[],
	marks: readonly LandingWithdrawn[],
	ref: string,
	now: number,
): LandingTakeBack {
	const asked = ref.trim();
	const landing =
		landings.find((one) => one.ref === asked) ??
		landings.find((one) => one.ref.toLowerCase() === asked.toLowerCase());
	if (landing === undefined) return { how: "none" };
	if (isTheirs(landing)) return { how: "theirs", landing };
	const before = markOf(landing, marks);
	if (before !== undefined) return { how: "already", landing, mark: before };
	const withdrawn = new Date(now).toISOString();
	return {
		how: "taken",
		landing,
		mark: { ref: landing.ref, at: landing.at, withdrawn },
	};
}

/** Asked on the bus; the payload is a {@link LandingWithdrawAsk}. */
export const LANDING_WITHDRAW_ASK = "session:landing-withdraw-ask:v1";

/** What {@link LANDING_WITHDRAW_ASK} carries, filled by whoever keeps the peer. */
export interface LandingWithdrawAsk {
	/** The session asking a landing of its own back. */
	readonly session: string;
	/** The landing's ref, as the session named it. */
	readonly ref: string;
	/** What became of it. */
	took?: LandingTakeBack;
	/** The landings the session can still take back, after this. */
	holds?: readonly Landing[];
}

/** Whether a payload is a {@link LandingWithdrawAsk}. */
export function isLandingWithdrawAsk(
	data: unknown,
): data is LandingWithdrawAsk {
	return (
		isRecord(data) &&
		typeof data.session === "string" &&
		typeof data.ref === "string"
	);
}

/** What a session's peer said of a landing asked back. */
export interface LandingWithdrawSaid {
	readonly took: LandingTakeBack;
	/** The landings the session can still take back. */
	readonly holds: readonly Landing[];
}

/** The part of pi's bus asking needs. */
interface Bus {
	emit(channel: string, data: unknown): void;
}

/** Every way a take-back goes that this version reads. */
const HOWS: ReadonlySet<string> = new Set<LandingTakeBack["how"]>([
	"taken",
	"already",
	"theirs",
	"none",
]);

/**
 * Ask the bus to take back the landing `session` said as `ref`:
 * nothing where nobody that keeps its peer answered, as before its
 * peer is made.
 */
export function askLandingWithdrawn(
	bus: Bus | undefined,
	session: string,
	ref: string,
): LandingWithdrawSaid | undefined {
	const ask: LandingWithdrawAsk = { session, ref };
	bus?.emit(LANDING_WITHDRAW_ASK, ask);
	const { took } = ask;
	if (took === undefined || !HOWS.has(took.how)) return undefined;
	return { took, holds: ask.holds ?? [] };
}
