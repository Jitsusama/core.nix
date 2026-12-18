/**
 * When an ask first stood, read from what a want says of it.
 *
 * An ask the person's words ended and its session asks again is raised
 * anew, and says beside its new start when it first stood, so it can
 * still be ordered and aged by how long it has waited in all
 * (`WantEvent.firstSince`, wants.ts). Whatever reads that from outside,
 * a presence or a want kept on disk, reads it here by one rule.
 *
 * What else a want says of what its person did while it stood is
 * here too, with what says it on a want as its event is made: the
 * other times beside its start, and that its panel went unanswered.
 */

/** What a want says of what its person did while it stood. */
export interface WantMarks {
	/** When the person wrote to it, where no reply has settled it since. */
	writtenTo?: string;
	/**
	 * When what of the person's reached its session came, a line or
	 * a pick of theirs, where this ask took the place of one that
	 * stood through it: said so whoever shows the ask can say that
	 * it changed. Never a word of theirs. An ask that changed with
	 * nothing of theirs come since it rose says none: it is a
	 * rewording of an ask not yet met (VV0WMB, 17 December 2026).
	 */
	changedAfterPersonsWord?: string;
	/**
	 * Set where the panel this want stood for went unanswered and was
	 * taken back: it marks the session and asks nothing new. Said by
	 * an approval that offers no ask, under the start the ask that
	 * stood was said under, so whatever rang for that ask rings for
	 * nothing more (lib/guardian/unanswered.ts raises it).
	 */
	unanswered?: true;
}

/** The marks `said` says, each only where it says one. */
export function marksOf(said: WantMarks | undefined): WantMarks {
	const { writtenTo, changedAfterPersonsWord: changed } = said ?? {};
	return {
		...(writtenTo === undefined ? {} : { writtenTo }),
		...(changed === undefined ? {} : { changedAfterPersonsWord: changed }),
		...(said?.unanswered === true ? { unanswered: true as const } : {}),
	};
}

/**
 * When an ask first stood, as a want says it: `first` as an ISO time
 * where it reads as a time earlier than `since`, and nothing where it
 * doesn't, so a reader never takes a later or unreadable one for an
 * age.
 */
export function firstSinceOf(
	first: unknown,
	since: string,
): string | undefined {
	if (typeof first !== "string") return undefined;
	const at = Date.parse(first);
	return Number.isFinite(at) && at < Date.parse(since)
		? new Date(at).toISOString()
		: undefined;
}
