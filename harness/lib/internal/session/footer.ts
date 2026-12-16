/**
 * A session's footer, said on the bus so its presence can hold it.
 *
 * The footer is pi's one line along the bottom: where it works, its
 * model, what its extensions say, its context and cost, its branch
 * (the status line widget lays it out). A window that shows a session
 * inside a frame of its own draws a line of its own under it, and Joel
 * read two, one over the other: "i have a lot of details as part of pi
 * and not part of the vi interface still" (12 December 2026). Said
 * here as its parts, each with the rank it gives way by, the mesh keeps
 * the footer in the session's presence, where such a window reads it
 * and draws the one line.
 *
 * Whoever keeps the footer says it whole each time and names its
 * session, as a session's strip is said (strip.ts): a mesh that hears
 * a footer takes it only for the session it speaks for, and says in
 * turn who draws the line: that pi does as its presence takes such a
 * footer, and that its windows do only once the session's node is
 * read to hold one (lib/mesh/footer-laid.ts), so the line stands down
 * for a window only once that window can read the footer saying so.
 */

import type { EventBus } from "@earendil-works/pi-coding-agent";
import { isRecord } from "../record.ts";

/** Said on the bus with the footer as it stands. */
export const SESSION_FOOTER = "session:footer:v1";

/** The tone a part is said in, where it is not quiet. */
export type SaidTone = "warning" | "alert";

/** Said on the bus each time who draws a session's line is known to have changed. */
export const SESSION_FOOTER_LAID = "session:footer-laid:v1";

/** Whether `value` is a tone a part may say. */
export function isTone(value: unknown): value is SaidTone {
	return value === "warning" || value === "alert";
}

/**
 * One part of a footer: its words, and its rank among the parts. The
 * part of the greatest rank gives way first as a line narrows; of two
 * alike, the later, a right side's after a left's. A part that warns
 * says its tone, as pi's own line colours it; a quiet part says none,
 * never a null one. A part its person sets by hand, as the model,
 * says so: a presence tells that part's words at once and holds the
 * others to a pace (lib/mesh/presence-pace.ts), and says nothing of
 * the mark itself, which no reader of a presence knows.
 */
export interface SaidPart {
	readonly text: string;
	readonly rank: number;
	readonly tone?: SaidTone;
	readonly byHand?: true;
}

/** The footer as said: whether pi draws it itself, and each side's parts in order. */
export interface SaidFooter {
	readonly drawn: boolean;
	readonly left: readonly SaidPart[];
	readonly right: readonly SaidPart[];
}

/** One saying of a footer: whose it is, and how it stands. */
export interface FooterSaid {
	readonly session: string;
	readonly footer: SaidFooter;
}

/** Say `session`'s footer as it stands now. */
export function sayFooter(
	bus: Pick<EventBus, "emit"> | undefined,
	session: string,
	footer: SaidFooter,
): void {
	const said: FooterSaid = { session, footer };
	bus?.emit(SESSION_FOOTER, said);
}

/** The parts of `data` that read as parts, or nothing when it is no list. */
function partsFrom(data: unknown): SaidPart[] | undefined {
	if (!Array.isArray(data)) return undefined;
	const read: SaidPart[] = [];
	for (const part of data) {
		if (
			isRecord(part) &&
			typeof part.text === "string" &&
			typeof part.rank === "number"
		) {
			read.push({
				text: part.text,
				rank: part.rank,
				...(isTone(part.tone) ? { tone: part.tone } : {}),
				...(part.byHand === true ? { byHand: true as const } : {}),
			});
		}
	}
	return read;
}

/** Hear each session's footer each time it is said. Returns a disposer. */
export function onFooter(
	bus: EventBus,
	listener: (said: FooterSaid) => void,
): () => void {
	return bus.on(SESSION_FOOTER, (data) => {
		if (!isRecord(data) || typeof data.session !== "string") return;
		const { footer } = data;
		if (!isRecord(footer) || typeof footer.drawn !== "boolean") return;
		const left = partsFrom(footer.left);
		const right = partsFrom(footer.right);
		if (left === undefined || right === undefined) return;
		listener({
			session: data.session,
			footer: { drawn: footer.drawn, left, right },
		});
	});
}

/** Who draws a session's line, as its footer where a window reads it says: whose it is, and whether pi draws. */
export interface FooterLaid {
	readonly session: string;
	readonly drawn: boolean;
}

/** Say that the footer a window reads of `session` now says `drawn`. */
export function sayFooterLaid(
	bus: Pick<EventBus, "emit"> | undefined,
	session: string,
	drawn: boolean,
): void {
	const laid: FooterLaid = { session, drawn };
	bus?.emit(SESSION_FOOTER_LAID, laid);
}

/** Hear each change of who draws a session's line. Returns a disposer. */
export function onFooterLaid(
	bus: EventBus,
	listener: (laid: FooterLaid) => void,
): () => void {
	return bus.on(SESSION_FOOTER_LAID, (data) => {
		if (!isRecord(data) || typeof data.session !== "string") return;
		if (typeof data.drawn !== "boolean") return;
		listener({ session: data.session, drawn: data.drawn });
	});
}
