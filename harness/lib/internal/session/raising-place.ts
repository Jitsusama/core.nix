/**
 * Where a raising stands among those of its want.
 *
 * A want says its topmost raising, the last in its order (wants.ts),
 * and gives itself back to the one beneath as that is lowered. In
 * order: the raisings that only show something, oldest first; those
 * raised beneath, newest first; the rest, oldest first. A launcher
 * lists a want that only shows something among the person's looks and
 * its session as wanting nothing, so one raised over a gate's approval
 * hid the gate from them (8 December). A call held while the person
 * is away goes beneath too: nobody can answer it until they are back,
 * so over an approval somebody can answer now it would make the whole
 * want read as held (its council, three reviewers).
 *
 * One of the rest may be raised behind another that stands. Each act
 * a session holds for the person's word is a raising of its one
 * approval (lib/guardian/wanted.ts), and each was pushed over the
 * last: on 18 December a session held a rerun and then the merge
 * that waits on it, the person's list showed the merge, and the rerun
 * stood unseen beneath it. A raising behind another goes just beneath
 * it, so the one first raised stays the one said, the next is said as
 * that one is lowered, and those behind come up in the order they
 * were raised. What is raised with no such word, as a gate's panel
 * is, still goes over them all.
 */

/** What a raising's place is read from. */
interface Placed {
	/** Whether its ask only shows the person something. */
	readonly shows: boolean;
}

/**
 * Put `raising` among `raisings`, a want's in their order: beneath
 * every one that asks where it is raised `beneath` or only shows
 * something, just beneath `ahead` where it waits behind that one
 * and that one stands among them, and over them all otherwise.
 */
export function placeRaising<R extends Placed>(
	raisings: R[],
	raising: R,
	beneath: boolean,
	ahead: R | undefined,
): void {
	const shown = raisings.filter((one) => one.shows).length;
	const behind = ahead === undefined ? -1 : raisings.indexOf(ahead);
	if (beneath || raising.shows) raisings.splice(shown, 0, raising);
	else if (behind >= 0) raisings.splice(behind, 0, raising);
	else raisings.push(raising);
}
