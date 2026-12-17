/**
 * What the person says to a session by another road than a line typed
 * in its window, as the mesh says it on the bus.
 *
 * Their own words from the launcher arrive as an extension's message,
 * not typed input, so the mesh says them on the bus; they are a line
 * typed here, which lets the model pass on that they are back. On 1
 * December Joel's "i'm back", said to the void from the launcher, was
 * refused as untyped, though his leaving said the same way took. Like
 * a typed line in the void, they end no absence by themselves. They
 * count from when they were written, not taken: a session parked or
 * restarting takes words written before the person left. They answer
 * what the session asked, as a typed line does.
 *
 * Their words written to an asking that gave way before they arrived
 * are handed on by the mesh too, saying what became of that asking
 * (lib/internal/session/askings.ts). Written to the same ask, said
 * again since, they are a typed line as any. Written to another ask,
 * or to none, or to what this harness can't read, they answer nothing
 * the session asks now: no typed line, so they say nothing of where
 * the person is, and nothing asked of them is taken back. The frame
 * they come under tells the session what they were written to
 * (mesh-workflow's steer.ts).
 *
 * An answer of their own to a look of the session's comes as an
 * extension's message too, and the mesh says that on the bus as
 * well. It answers what the session asked from when it was given, as
 * their words do, and is no typed line: a pick says nothing of where
 * they are, and its reply is listed as answering them only where they
 * answered in their own words. Until 14 December nothing heard it, so
 * a question stood in a session's presence for as long as the turn its
 * answer started ran, fourteen minutes that day, and every list said
 * it needed them.
 */

import type { ExtensionContext } from "@earendil-works/pi-coding-agent";
import { sessionKeyOf, withSession } from "../../lib/core/session/index.ts";
import {
	inOwnWords,
	PERSON_ANSWERED,
	PERSON_TALKED,
	talkedAt,
} from "../../lib/internal/priority/typed.ts";
import { earlierIn } from "../../lib/internal/session/askings.ts";
import type { HereWants } from "./here.ts";
import type { NoticeKind } from "./notices.ts";

/** The bus the mesh says the person's words on. */
interface Bus {
	on(name: string, heard: (said: unknown) => void): () => void;
}

/** What a session does with the person's words from away. */
export interface FromAway {
	/** The session they reached, once one has started. */
	session(): ExtensionContext | undefined;
	/** They typed to it at `at`. */
	typed(at: Date): void;
	/** What it asked of them, which their words answer. */
	readonly here: Pick<HereWants, "wrote">;
	/** Take back its notices of these kinds. */
	withdraw(kinds: readonly NoticeKind[]): void;
}

/**
 * Hear the person's words from away on `bus` for the session `away`
 * says, answering how to stop hearing.
 */
export function hearFromAway(bus: Bus, away: FromAway): () => void {
	const heard = (typed: boolean) => (said: unknown) => {
		const session = away.session();
		const at = talkedAt(said);
		if (!(session && at)) return;
		const to = typed ? earlierIn(said) : undefined;
		const answers = to === undefined || to.asking === "again";
		withSession(sessionKeyOf(session), () => {
			if (typed && answers) away.typed(at);
			// Only what their words answered: a notice for a want that
			// first stood after they were written stays with it.
			const ended = away.here.wrote(
				at.getTime(),
				typed || inOwnWords(said),
				!typed,
				to,
			);
			away.withdraw(
				ended.map((kind) => (kind === "question" ? "asked" : "blocked")),
			);
		});
	};
	const stops = [
		bus.on(PERSON_TALKED, heard(true)),
		bus.on(PERSON_ANSWERED, heard(false)),
	];
	return () => {
		for (const stop of stops) stop();
	};
}
