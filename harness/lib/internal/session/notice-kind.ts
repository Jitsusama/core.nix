/**
 * Which of the person's kinds of notice a thing a session sends is,
 * where the session says so itself.
 *
 * The person, 15 December, of the page that says only what waits on
 * them rings: "let's build it and iterate as we go along". The page
 * sorts everything that reaches them into four kinds: needs you,
 * important, might interest you and no reaction. A session says which
 * kind each of its things is, and their machine works out the kind of
 * everything else.
 *
 * The field is `noticeKind` on every record that carries one, the
 * notices daemon's included, since `kind` already says what a look
 * opens and what a list's item is. A session says three of the four.
 * The fourth, `needs`, is never a session's to say: it is worked out
 * from what the thing is (a want, a look with choices, a wait that is
 * ready), so the count the person reads as waiting on them means one
 * thing.
 *
 * A session marks two things only: a look that asks nothing back, and
 * a landing. Unmarked, each is read by what it is: such a look as
 * `interest`, a landing as `none`.
 */

/** The kinds a session may say of its own look or landing. */
export const SAID_NOTICE_KINDS = ["important", "interest", "none"] as const;

/** A kind a session may say: never `needs`, which is worked out. */
export type SaidNoticeKind = (typeof SAID_NOTICE_KINDS)[number];

/** Whether a value is a kind a session may say. */
export function isSaidNoticeKind(value: unknown): value is SaidNoticeKind {
	return (
		typeof value === "string" &&
		(SAID_NOTICE_KINDS as readonly string[]).includes(value)
	);
}

/**
 * When a session may say each kind, in the words its tools teach by.
 * Important is kept narrow, since the page's one unknown is whether
 * sessions call too much of their own news important: it is what the
 * person will meet today without looking for it and would be
 * surprised by, and a
 * thing they may try when they like is not that.
 */
export const NOTICE_KIND_WORDS =
	"important only where they will meet it today without looking for it and would otherwise be surprised: a change to what every session runs on, or to how their machines or their sessions behave; interest for a result to look at or a thing they may try when they like; none for a report of finished work";
