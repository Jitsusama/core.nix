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
 */

import type { ExtensionContext } from "@earendil-works/pi-coding-agent";
import { sessionKeyOf, withSession } from "../../lib/core/session/index.ts";
import { PERSON_TALKED, talkedAt } from "../../lib/internal/priority/typed.ts";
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
	return bus.on(PERSON_TALKED, (said) => {
		const session = away.session();
		const at = talkedAt(said);
		if (!(session && at)) return;
		withSession(sessionKeyOf(session), () => {
			away.typed(at);
			// Only what their words answered: a notice for a want that
			// first stood after they were written stays with it.
			const ended = away.here.wrote(at.getTime());
			away.withdraw(
				ended.map((kind) => (kind === "question" ? "asked" : "blocked")),
			);
		});
	});
}
