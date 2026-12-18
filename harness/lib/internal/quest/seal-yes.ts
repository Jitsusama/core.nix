/**
 * What a close of a hypha held for the person's word asks them, and
 * what refuses it where nobody is asked.
 *
 * A conclude or a retire of a hypha that is the person's waits on
 * their yes (extensions/quest-workflow/verbs/seal-asked.ts), and the
 * yes is to one thing: the close, with what it leaves open or closes
 * beside it. That is said here, apart from why the session asks, so
 * the row, the yes kept for it and the refusal all say the same thing.
 *
 * A close is a release, which no rehearsal's hand gives: in a session
 * its node says was started as a rehearsal
 * (../session/rehearsal.ts) it is refused as an approval is there,
 * with no row raised and no yes taken.
 */

import { count } from "../../ui/count.ts";
import { rehearsalGate, rehearsalHere } from "../session/rehearsal.ts";

/** What a close held for the person's word asks. */
export interface SealYes {
	/** What their yes would be a yes to, apart from why the session asks. */
	asked: string;
	/** What refuses the close in a rehearsal; none anywhere else. */
	rehearsal?: string;
}

/**
 * What a yes to a conclude or a retire of the hypha said as `named`
 * would be a yes to: a conclude with what stands `open`, said to
 * them, and a retire with how many drafts of theirs it is `closing`.
 * In a rehearsal it says also what the close is refused with.
 */
export function sealYes(
	action: "conclude" | "retire",
	named: string,
	open: string,
	closing?: number,
): SealYes {
	const asked =
		action === "conclude"
			? `autolysing ${named}, with ${open}`
			: `regressing ${named}${closing ? `, and closing ${count(closing, "draft")} of yours that nobody else touched` : ""}`;
	return rehearsalHere()
		? { asked, rehearsal: rehearsalGate(asked) }
		: { asked };
}
