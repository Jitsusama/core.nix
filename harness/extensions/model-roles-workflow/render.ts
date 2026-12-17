import type { Theme } from "@earendil-works/pi-coding-agent";
import {
	type ArchaicFinding,
	candidateWord,
	type RoleAssignment,
} from "../../lib/roles/index.ts";
import type { RunsOn } from "./started.ts";

/** What a role runs on, as one row says it, and what the row notes of it. */
function workRoleSaid(one: RunsOn): {
	readonly runs: string | undefined;
	readonly notes: readonly string[];
} {
	const { model, level } = one;
	return {
		runs:
			model === undefined
				? undefined
				: candidateWord({
						provider: model.provider,
						id: model.id,
						...(level === undefined ? {} : { level }),
					}),
		notes: [
			...(model !== undefined && one.rank < 0
				? ["this machine's default model"]
				: []),
			...(one.passed.length > 0 ? [`not here: ${one.passed.join(", ")}`] : []),
			...(model === undefined && one.unread !== undefined ? [one.unread] : []),
		],
	};
}

/**
 * Render what each kind of work runs on here: the model and effort its
 * role resolved to, whether that is the machine's default model, and
 * the candidates ahead of it this session can't ask.
 */
export function renderWorkRoles(
	resolved: readonly RunsOn[],
	warning: string | undefined,
	theme: Theme,
): string[] {
	const lines: string[] = ["", theme.fg("text", "  Work")];
	if (warning !== undefined) lines.push(`    ${theme.fg("warning", warning)}`);
	const width = Math.max(...resolved.map((one) => one.role.length));
	for (const one of resolved) {
		const name = theme.fg("dim", one.role.padEnd(width));
		const { runs, notes } = workRoleSaid(one);
		const said =
			notes.length > 0 ? theme.fg("muted", `  (${notes.join("; ")})`) : "";
		lines.push(
			`    ${name}  ${runs ?? theme.fg("warning", "no model this machine can ask")}${said}`,
		);
	}
	return lines;
}

/** Render the derived roles and the archaic audit as a list of lines. */
export function renderRoles(
	roles: readonly RoleAssignment[],
	archaic: readonly ArchaicFinding[],
	theme: Theme,
): string[] {
	const lines: string[] = [""];

	if (roles.length === 0) {
		lines.push(theme.fg("muted", "  No models available from any provider."));
		lines.push("");
		return lines;
	}

	for (const assignment of [...roles].sort((a, b) =>
		a.provider < b.provider ? -1 : a.provider > b.provider ? 1 : 0,
	)) {
		lines.push(theme.fg("text", `  ${assignment.provider}`));
		lines.push(
			`    ${theme.fg("dim", "premium")}  ${assignment.premium ?? theme.fg("muted", "-")}`,
		);
		lines.push(
			`    ${theme.fg("dim", "primary")}  ${assignment.primary ?? theme.fg("muted", "-")}`,
		);
		lines.push(
			`    ${theme.fg("dim", "light")}    ${assignment.light ?? theme.fg("muted", "-")}`,
		);
		lines.push("");
	}

	if (archaic.length === 0) {
		lines.push(theme.fg("muted", "  No archaic models found."));
		lines.push("");
		return lines;
	}

	lines.push(theme.fg("text", "  Archaic"));
	for (const finding of archaic) {
		lines.push(
			`    ${theme.fg("warning", finding.id)} ${theme.fg("dim", "->")} ${finding.supersededBy}`,
		);
	}
	lines.push("");
	return lines;
}
