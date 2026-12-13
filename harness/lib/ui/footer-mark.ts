/**
 * How an extension says something on the shared footer.
 *
 * The footer is one line that every extension writes into, and it
 * never shortens what an extension gives it: the line degrades its own
 * pieces, and an extension's status goes in whole or the whole line
 * falls back to a directory name. So each status costs exactly the
 * columns it asks for, and a status written as words ("guards:
 * commit-verification report") took most of the line.
 *
 * A status here is a mark: one glyph, in the colour of how much it
 * wants the person, and a quiet count only once there is more than one
 * of the thing. It is there only while it is true, and its detail is
 * one step away in the command that owns it. Text never carries the
 * colour; the glyph does.
 *
 * The marks live in one table, so a glance tells the person what is
 * talking and the same idea never wears two faces. Every glyph is in
 * the monospace fonts the harness targets (the budget's in the Nerd
 * Font the desktop's theme sets), and none draws double width.
 */

import type { ThemeColor } from "@earendil-works/pi-coding-agent";

/** The footer's marks, and the only place these are spelled. */
export const FOOTER_GLYPH = {
	// A guard moved from where configuration put it, for this session.
	overridden: "\u2691",
	// The person is away and the session is working on alone.
	away: "\u263e",
	// Work running on after the turn that started it.
	background: "\u29d7",
	// A check failed. The same cross, under the same name, that review
	// and the spawned-agent marks use for a failed anything.
	failed: "\u2715",
	// The session runs a tree in place of the install pi's settings name.
	swapped: "\u21c4",
	// The budget the session spends: AI spend's own mark, the robot the
	// desktop's spend notices sign with (the theme's `agent` glyph), in
	// the Nerd Font's single-cell cut.
	budget: "\u{f06a9}",
	// A model call failed for a moment, and the session will ask again.
	retrying: "\u21bb",
	// Other sessions' news is kept off this screen (`/mesh quiet`): the
	// Nerd Font's bell turned off, since every geometric shape is some
	// family's already.
	quiet: "\u{f009b}",
} as const;

/** What a footer mark is called. */
export type FooterMarkName = keyof typeof FOOTER_GLYPH;

/** Enough of a theme to colour a mark. */
export interface MarkTheme {
	fg(colour: ThemeColor, text: string): string;
}

/**
 * A footer mark: the glyph in its colour, then `count` dimmed when it
 * is more than one. `count` is omitted for a state that has no number.
 */
export function footerMark(
	name: FooterMarkName,
	colour: ThemeColor,
	theme: MarkTheme,
	count?: number,
): string {
	const mark = theme.fg(colour, FOOTER_GLYPH[name]);
	return count !== undefined && count > 1
		? `${mark} ${theme.fg("dim", String(count))}`
		: mark;
}

/**
 * A footer mark with how much of something is used, as a dimmed whole
 * percent ("82%"), or the mark alone while `percent` is omitted.
 */
export function footerShare(
	name: FooterMarkName,
	colour: ThemeColor,
	theme: MarkTheme,
	percent?: number,
): string {
	const mark = theme.fg(colour, FOOTER_GLYPH[name]);
	if (percent === undefined) return mark;
	const whole = Math.min(MOST_PERCENT, Math.max(0, Math.round(percent)));
	return `${mark} ${theme.fg("dim", `${whole}%`)}`;
}

/** A share past this says only that it is all gone: no 312%. */
const MOST_PERCENT = 100;

/**
 * The key a status that says how the session's commands are fenced is
 * set under. The status line draws every status on pi's own line and
 * says the line in parts beyond it, for a window that frames the
 * session, and a status that says the fence is left out of those
 * parts ({@link staysOnOwnLine}): who is told a session's fence is
 * for its presence's own field and the node to decide, not for a
 * footer passed on as written.
 */
export const FENCE_STATUS_KEY = "fence";

/** The words a key says the fence by: the tree names it both ways. */
const FENCE_WORDS: ReadonlySet<string> = new Set([FENCE_STATUS_KEY, "sandbox"]);

/**
 * Whether a status set under `key` is drawn on pi's own line and said
 * nowhere else: one whose key holds fence or sandbox as a word, in any
 * case, alone or beside others. Statuses are keyed by a subject or an
 * extension's name, so the word may come anywhere. A key that says
 * neither is not known for one, whatever its status says.
 */
export function staysOnOwnLine(key: string): boolean {
	return key
		.toLowerCase()
		.split(/[^a-z0-9]+/)
		.some((word) => FENCE_WORDS.has(word));
}

/** A tone a status says beyond pi's own line: how much it wants the person. */
type StatusTone = "warning" | "alert";

/** A text no theme's paint holds: a private-use character. */
const PROBE = "\u{e000}";

/**
 * What `theme` writes before a text it paints `colour`, or "" where it
 * writes nothing or what it writes also ends a paint: the terminal's
 * own colour, which every painted status holds.
 */
function opening(theme: MarkTheme, colour: ThemeColor): string {
	const painted = theme.fg(colour, PROBE);
	const at = Math.max(0, painted.indexOf(PROBE));
	const before = painted.slice(0, at);
	return painted.slice(at + PROBE.length).includes(before) ? "" : before;
}

/**
 * The tone a painted status wears, read from the status as its
 * extension wrote it: an alert where any of it is painted the theme's
 * `error`, a warning where any is painted its `warning`, none
 * otherwise. A status is words to everything past the extension that
 * set it, so its paint is the one place its tone is said, and a window
 * that draws it from its words alone would draw a failed check as
 * quietly as a count.
 *
 * A colour is known by what the theme writes before a text. So a
 * theme that paints nothing says no tone, a status painted by another
 * theme than `theme` says none, and a role the theme paints as it
 * paints `warning` or `error` says that tone, as it looks on pi's own
 * line.
 */
export function statusTone(
	painted: string,
	theme: MarkTheme,
): StatusTone | undefined {
	const error = opening(theme, "error");
	if (error !== "" && painted.includes(error)) return "alert";
	const warning = opening(theme, "warning");
	if (warning !== "" && painted.includes(warning)) return "warning";
	return undefined;
}
