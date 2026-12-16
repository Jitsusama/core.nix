/**
 * Commit attribution trailer: formatting the Co-Authored-By line
 * the prepare-commit-msg hook appends to every commit pi drives.
 * formatModelName is host-agnostic and lives in
 * agentic-harness.core; this file's own branding ("via Pi",
 * noreply@pi.dev) is pi's, not shared.
 */

export { formatModelName } from "../../core/attribution/index.ts";

import { formatModelName } from "../../core/attribution/index.ts";

/** Build the Co-Authored-By trailer line for a commit. */
export function coAuthorTrailer(modelId: string | null): string {
	const modelPart = modelId
		? ` (${formatModelName(modelId)} via Pi)`
		: " via Pi";
	return `Co-Authored-By: AI${modelPart} <noreply@pi.dev>`;
}

/** The trailer {@link coAuthorTrailer} builds, alone on a line, whatever its model. */
const OUR_TRAILER =
	/^Co-Authored-By: AI(?: \([^()\n]* via Pi\)| via Pi) <noreply@pi\.dev>$/;

/**
 * Whether a commit's message ends on the trailer pi puts there: its
 * last line that isn't blank is one {@link coAuthorTrailer} builds.
 * A merge made by review_offer ends so, and one typed in a shell or
 * pressed on the host's page doesn't, which is how a reader on another
 * machine tells the two apart.
 */
export function endsOnOurTrailer(message: string): boolean {
	const last = message.trimEnd().split("\n").at(-1) ?? "";
	return OUR_TRAILER.test(last.trim());
}
