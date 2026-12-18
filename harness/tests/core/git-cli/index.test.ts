import { describe, expect, it } from "vitest";
import {
	detectCompoundViolation,
	detectUnquotedCommitHeredoc,
} from "../../../lib/core/git-cli/index.ts";

describe("detectUnquotedCommitHeredoc", () => {
	it("blocks a commit with an unquoted heredoc delimiter", () => {
		const cmd = "git commit -F - <<EOF\nsubject\nEOF";
		expect(detectUnquotedCommitHeredoc(cmd, cmd)).toMatch(/unquoted delimiter/);
	});

	it("ends on the ways a commit that wanted the trailer expanded can take", () => {
		const cmd = "git commit -F- <<EOF\nfix: x\n\n$PI_CO_AUTHOR\nEOF";
		const refused = detectUnquotedCommitHeredoc(cmd, cmd) ?? "";

		expect(refused).toContain(
			"Leave the Co-Authored-By trailer out: the commit hook adds it",
		);
		expect(refused).toContain("or commit with `work record`");
		const form =
			"git commit -F- <<'EOF'\ntype(scope): subject\n\nWhy, not what.\nEOF";
		expect(refused.slice(-form.length)).toBe(form);
	});

	it("allows a quoted heredoc delimiter", () => {
		const cmd = "git commit -F - <<'EOF'\nsubject\nEOF";
		expect(detectUnquotedCommitHeredoc(cmd, cmd)).toBeNull();
	});

	it("ignores an unquoted heredoc that is not feeding a commit", () => {
		const cmd = "cat <<EOF\nhi\nEOF";
		expect(detectUnquotedCommitHeredoc(cmd, cmd)).toBeNull();
	});
});

describe("detectCompoundViolation", () => {
	it("allows a bare staging prefix before a commit", () => {
		expect(detectCompoundViolation("git add -A && git commit -m x")).toBeNull();
	});

	it("blocks two guardable commands in one call", () => {
		expect(
			detectCompoundViolation("git commit -m x && gh pr create --body y"),
		).toMatch(/multiple guardable commands/);
	});

	it("blocks a state change chained with a guardable command", () => {
		expect(detectCompoundViolation("git commit -m x && git push")).toMatch(
			/state change chained/,
		);
	});

	it("allows a single command with no separators", () => {
		expect(detectCompoundViolation("git commit -m x")).toBeNull();
	});
});
