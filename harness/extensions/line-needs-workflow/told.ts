/**
 * What the session a line was typed to is told of it: that it went as
 * a need and to whom, that it asks beyond the session's mission and
 * nothing took it, that it holds a secret and so went nowhere, or
 * that the harness held it back on purpose.
 *
 * The words name the line by when it was typed and never say it again:
 * the session holds the line itself, and a second copy in the
 * harness's voice would be one more rewording of it.
 */

/** The custom type of the note a session is told a line's road with. */
export const LINE_TOLD = "line-need-told";

/** The time of day of `at`, an ISO time, as the note names a line. */
function timeOf(at: string): string {
	return `${at.slice(11, 19)}Z`;
}

/** How every note opens: which line, and who judged it. */
function opening(at: string): string {
	return `[The harness, on the line the person typed at ${timeOf(at)}: `;
}

/** The note for a line that went as a need. */
export function toldWent(
	at: string,
	about: string,
	reached: readonly string[],
	message: string | undefined,
): string {
	const to =
		reached.length > 0 ? reached.join(", ") : "the cell the mesh found";
	const id = message === undefined ? "" : ` [${message}]`;
	return (
		`${opening(at)}it asks for something beyond this session's mission, as ` +
		`the harness judged it, so the harness sent it whole, in the person's ` +
		`own words, as a need about "${about}" to ${to}${id}. That cell holds ` +
		"the ask now. Answer the person here as far as the line is yours, and " +
		"send it nowhere again; if the judgement is wrong, the line is still " +
		"yours to act on.]"
	);
}

/** The note for a line that asks beyond and went nowhere. */
export function toldStayed(at: string, about: string, why: string): string {
	return (
		`${opening(at)}it asks for something beyond this session's mission, as ` +
		`the harness judged it (about "${about}"), and the harness could not ` +
		`send it as a need: ${why}. It stays with this session, so it is yours ` +
		"to pass on in the person's own words, whole: to the cell that owns " +
		"that work, or to a cell started for it.]"
	);
}

/**
 * The note for a line that asks beyond and holds what reads as a
 * secret: it went nowhere, and what its session passes on leaves the
 * secret out and says so.
 */
export function toldSecret(at: string, about: string): string {
	return (
		`${opening(at)}it asks for something beyond this session's mission, as ` +
		`the harness judged it (about "${about}"), and the harness sent ` +
		"nothing: the line holds what reads as a secret, which goes to no " +
		"other cell or machine and is kept in no hypha's record. It stays " +
		"with this session, so it is yours to pass on in the person's own " +
		"words with the secret left out, saying that you left it out: to the " +
		"cell that owns that work, or to a cell started for it.]"
	);
}

/**
 * The note for a line that asks beyond and that the harness held back
 * on purpose, as one sent already or one past the hour's cap: nothing
 * is asked of the session, least of all to send it.
 */
export function toldHeld(at: string, why: string): string {
	return (
		`${opening(at)}it asks for something beyond this session's mission, as ` +
		`the harness judged it, and the harness sent nothing: ${why}. Send it ` +
		"nowhere yourself; answer the person here as far as the line is yours.]"
	);
}
