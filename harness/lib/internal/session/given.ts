/**
 * What comes for a want from away from its panel, as its steer says it.
 *
 * Until 18 December 2026 that was an answer and nothing else: one of
 * the ask's choices, or the person's own words. So an ask held in an
 * open panel could leave their list only by a yes or a no, and one they
 * no longer meant to answer stood, its session waiting behind it.
 *
 * A third thing may come now: the person cleared the ask, giving no
 * yes and no no. It is no answer, so no ask's `take` is handed it and
 * nothing reads or vouches it as their words. Only an ask whose open
 * panel says it clears takes one (`AskedWant.clear`, wants.ts): the
 * panel comes down and its call is told it was cleared, and a guard's
 * call is refused. A clearing never grants.
 *
 * Kept apart from wants.ts, which may not grow.
 */

/** An answer given away from the panel: one of its choices, or words. */
export type GivenAnswer =
	| { readonly value: string }
	| { readonly other: string };

/** That the person cleared an ask from away: no yes and no no. */
export interface Cleared {
	readonly cleared: true;
}

/** What comes for a want from away: an answer, or that it was cleared. */
export type FromAway = GivenAnswer | Cleared;

/** The answer in what came, or none where it was cleared or nothing came. */
export function answerIn(given: FromAway | undefined): GivenAnswer | undefined {
	return given === undefined || "cleared" in given ? undefined : given;
}

/** What comes for a want from away from its panel, read from outside. */
export function givenFrom(value: unknown): FromAway | undefined {
	if (typeof value !== "object" || value === null) return undefined;
	const { value: chosen, other, cleared } = value as Record<string, unknown>;
	const answer = typeof chosen === "string" || typeof other === "string";
	// One that says a clearing beside a pick or words says two things, and
	// is read as neither: a clearing is never read as an answer.
	if (cleared === true) return answer ? undefined : { cleared };
	if (typeof chosen === "string") return { value: chosen };
	return typeof other === "string" ? { other } : undefined;
}
