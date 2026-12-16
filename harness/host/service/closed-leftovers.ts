/**
 * What a conversation kept on this machine's disk for its tools goes
 * with it when the host closes it for good: its stored tool results
 * and its page bundles (lib/core/internal/artifacts/closed.ts says
 * why the host is the one to say so, and what it costs).
 *
 * Only a close asked of the host does this, once its hold is dropped:
 * a release hands the conversation to another holder, which reads
 * both folders on, and a stop resumes it. A conversation that ended
 * itself inside pi is not seen here, and its folders go as before, at
 * some session's next start.
 */
import { takeArtifactsOf } from "../../lib/core/internal/artifacts/closed.ts";
import { RESULT_ROOT } from "../../lib/core/result/location.ts";
import { BUNDLE_ROOT } from "../../lib/core/web/envelope/sink.ts";
import { namedConversation } from "./status.ts";

/** The folders a conversation's tools keep one of its own in. */
const ROOTS: readonly string[] = [RESULT_ROOT, BUNDLE_ROOT];

/**
 * Take what the conversation `sessionId`, closed for good, kept in
 * `roots`, and answer the line the host's journal says of it: what
 * went, and what stands and why; nothing where it kept nothing.
 * Never rejects.
 */
export async function closedLeftovers(
	sessionId: string,
	roots: readonly string[] = ROOTS,
): Promise<string | undefined> {
	try {
		const { took, left } = await takeArtifactsOf(sessionId, roots);
		if (took.length + left.length === 0) return undefined;
		const said = [
			...(took.length === 0
				? []
				: [`what its tools kept went with its close (${took.join(", ")})`]),
			...left.map(({ dir, why }) => `${dir} stands, since ${why}`),
		];
		return `${namedConversation(sessionId)}: ${said.join("; ")}`;
	} catch (error) {
		const why = error instanceof Error ? error.message : String(error);
		return `${namedConversation(sessionId)}: what its tools kept wasn't taken with its close (${why})`;
	}
}
