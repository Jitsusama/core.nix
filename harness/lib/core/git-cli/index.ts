/**
 * Git CLI violation detection: patterns that should be
 * blocked before reaching guardians.
 *
 * - Unquoted heredoc: `<<EOF` instead of `<<'EOF'`
 *   allows variable expansion that corrupts content
 *   (commit-format skill).
 * - Compound commands: multiple guardable targets or
 *   state changes mixed with guardable commands are
 *   blocked so guardians can process each independently
 *   (commit-format skill).
 *
 * Every message here states the corrective action itself. They
 * used to end by naming a skill to go and read, which is only
 * actionable while that skill is loaded, and one of them named a
 * skill whose worked example the next check blocked.
 *
 * The git add + git commit pattern is explicitly allowed
 * because git add is a staging prefix, not a guardable target.
 */

import { hasUnquotedHeredoc } from "../../shell/parse.ts";

/** Commands that guardians intercept and may rewrite. */
const GUARDABLE_PATTERNS: RegExp[] = [
	/\bgit\s+commit\b/,
	/\bgh\s+pr\s+(?:create|edit)\b/,
	/\bgh\s+issue\s+(?:create|edit)\b/,
];

/**
 * Git state changes that shouldn't be chained with guardable
 * commands. These alter repo state in ways the subsequent
 * command depends on, and a guardian rewrite could drop them.
 */
const STATE_CHANGE_PATTERNS: RegExp[] = [
	/\bgit\s+push\b/,
	/\bgit\s+checkout\b/,
	/\bgit\s+switch\b/,
	/\bgit\s+pull\b/,
	/\bgit\s+merge\b/,
	/\bgit\s+rebase\b/,
	/\bgit\s+reset\b/,
	/\bgit\s+stash\b/,
	/\bgit\s+fetch\b/,
];

/** Shell separators that divide independent commands. */
const SEPARATOR = /\s*(?:&&|;|\n)\s*/;

/**
 * Why a heredoc with an unquoted delimiter is refused and the
 * delimiter that mends it, ending on what the expansion would
 * corrupt. Said once, here, for a commit's message and for the
 * body of a gh command.
 */
export function unquotedHeredocRefused(corrupted: string): string {
	return (
		"Blocked: heredoc uses an unquoted delimiter (e.g. " +
		"`<<EOF`), which allows shell variable expansion. " +
		"Use a quoted delimiter (`<<'EOF'`) to prevent " +
		"`$variable` and backtick expansion from corrupting " +
		`${corrupted}.`
	);
}

/**
 * Block `git commit` with an unquoted heredoc delimiter.
 * Takes the stripped command (for git commit scoping) and
 * the original (for heredoc operator validation).
 *
 * Five sessions in a day were refused here for a heredoc left
 * unquoted so the shell would expand the trailer's variable, and a
 * quoted one can't. So the refusal says the trailer is the commit
 * hook's to add, and what the hook does with one written out.
 */
export function detectUnquotedCommitHeredoc(
	stripped: string,
	original: string,
): string | null {
	if (!/\bgit\s+commit\b/.test(stripped)) return null;
	if (!hasUnquotedHeredoc(original)) return null;

	return (
		`${unquotedHeredocRefused("the commit message")} ` +
		"Leave the Co-Authored-By trailer out: the commit hook adds it, " +
		"and adds none to a message that holds it. Retry in this form, " +
		"or commit with `work record`:\n\n" +
		"git commit -F- <<'EOF'\n" +
		"type(scope): subject\n\nWhy, not what.\nEOF"
	);
}

/**
 * Check whether a bash command chains multiple concerns that
 * should be separate calls. Returns a block reason or null
 * if the command is fine.
 */
export function detectCompoundViolation(stripped: string): string | null {
	const segments = stripped.split(SEPARATOR).filter(Boolean);
	if (segments.length < 2) return null;

	let guardableCount = 0;
	let stateChangeCount = 0;

	for (const segment of segments) {
		const trimmed = segment.trim();

		if (GUARDABLE_PATTERNS.some((p) => p.test(trimmed))) {
			guardableCount++;
			continue;
		}

		if (STATE_CHANGE_PATTERNS.some((p) => p.test(trimmed))) {
			stateChangeCount++;
		}
	}

	if (guardableCount > 1) {
		return (
			"Blocked: multiple guardable commands in one bash call. " +
			"Each git commit, gh pr create/edit and gh issue create/edit " +
			"must be its own bash call so guardians can review them " +
			"independently. Retry with one command per bash call."
		);
	}

	if (guardableCount > 0 && stateChangeCount > 0) {
		return (
			"Blocked: git state change chained with a guardable command. " +
			"Commands like git push, git checkout and git pull must be " +
			"separate bash calls from git commit, gh pr create/edit and " +
			"gh issue create/edit. Retry with one command per bash call."
		);
	}

	return null;
}
