/**
 * Which raising a kept question and a kept `Blocked:` were last said
 * as, kept with them through a start of their session.
 *
 * A launcher knows an ask by its want's start and its count
 * (wants.ts), and the count begins at the moment a process makes its
 * wants. A question kept on disk said no count, so every start of its
 * session, a carry's landing among them, raised it under a new one:
 * on 18 December 2026 a question carried between two machines moved
 * from one count to another with nothing asked anew. An approval's
 * row already keeps its count through a start (lib/guardian/wanted.ts).
 *
 * So the count each kept ask is said under is heard from the wants
 * themselves, written beside the ask in the session's file, carried
 * with it, and given back as the ask is said again from its file:
 * said under the count it had, it is the ask it was. Only an ask said
 * from when its file says it stood takes the kept count; one raised
 * anew, or said from another start, counts as it always did.
 */

import type { EventBus } from "@earendil-works/pi-coding-agent";
import {
	isKept,
	type KeptKind,
	type KeptWant,
	readCounted,
} from "../../lib/internal/session/kept-wants.ts";
import {
	type OwnWants,
	oneLine,
	onWants,
} from "../../lib/internal/session/wants.ts";

/** The counts a session's kept asks are said under. */
export interface KeptRaisings {
	/** `wants`, each kept ask said again from its file under the count kept there. */
	own(wants: OwnWants): OwnWants;
	/** `wants` as they are written: each with the count it is said under now. */
	onto(wants: readonly KeptWant[]): KeptWant[];
	/** Stop hearing the wants. */
	stop(): void;
}

/** What names an ask among those heard: its kind and its line as said. */
const nameOf = (kind: KeptKind, said: string): string =>
	`${kind}\n${oneLine(said)}`;

/**
 * The counts of the kept asks said on `bus`, for the session `session`
 * names once someone can read it: `read` gives what its file holds,
 * counts and all, or nothing where it has no file to read.
 */
export function keptRaisings(
	bus: EventBus,
	session: () => string | undefined,
	read: (session: string) => readonly KeptWant[] | undefined = readCounted,
): KeptRaisings {
	const counts = new Map<string, number>();
	const stop = onWants(bus, (want) => {
		if (!isKept(want.kind) || want.said === null) return;
		const raised = want.ask?.raised;
		if (raised !== undefined) counts.set(nameOf(want.kind, want.said), raised);
	});
	/** The count the file keeps for the ask of `kind` that stood from `since`. */
	const keptCount = (kind: KeptKind, since: string): number | undefined => {
		try {
			const whose = session();
			const kept = whose === undefined ? undefined : read(whose);
			const one = kept?.find((want) => want.kind === kind);
			if (one === undefined) return undefined;
			return Date.parse(one.since) === Date.parse(since)
				? one.raised
				: undefined;
		} catch {
			// Unread, it is said under a count of its own, as it was before.
			return undefined;
		}
	};
	return {
		own: (wants) => ({
			say(kind, said, now, asked, held, answer, more) {
				const again =
					isKept(kind) && now !== undefined && !more?.anew
						? keptCount(kind, now.toISOString())
						: undefined;
				const under =
					again === undefined || more?.raised !== undefined
						? more
						: { ...more, raised: again };
				wants.say(kind, said, now, asked, held, answer, under);
			},
			settle: (kind) => wants.settle(kind),
		}),
		onto: (wants) =>
			wants.map((want) => {
				const { raised: _was, ...bare } = want;
				const raised = counts.get(nameOf(want.kind, want.said));
				return raised === undefined ? bare : { ...bare, raised };
			}),
		stop,
	};
}
