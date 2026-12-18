/**
 * Cutting a request's standing text before the session's folder
 * (lib/compaction/folder-breakpoint.ts says why): the wiring, and how
 * a session keeps to the shape its first request went in.
 *
 * Anthropic binds an answer's thinking to the blocks that led it, so
 * a session sends its standing text the same way on every turn: cut,
 * where its first request went cut, and whole otherwise. The first
 * turn cut writes one entry in the session's log, and each later turn
 * reads the branch for it, folded as it grows rather than walked
 * whole. Nothing else is kept: the log is what a
 * restart, a park, a carry to another machine and a rolled log all
 * bring back, and a branch that leads away from the entry holds no
 * answer made under the cut. The entry holds nothing but its name: it
 * is read only for being there, and a time in it made two runs of one
 * conversation differ, which the host's parity with pi is told by.
 *
 * Only the session's own turns keep to it, told apart by `context`,
 * which pi fires before each agent-loop call and before nothing else.
 * A warm passes through the same hook with another session's request,
 * and a summary with the kept one: each goes by what it holds alone,
 * so a request that went whole is sent whole again.
 */

import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import {
	BORN_CUT_ENTRY,
	bornCut,
	withBornCut,
	withFolderBreakpoint,
} from "../../lib/compaction/folder-breakpoint.ts";

/**
 * Cut each request's standing text before the folder as its session's
 * first went. Registered after the last end is marked, so the cut's
 * marker takes only the room that left.
 */
export function registerFolderCut(pi: ExtensionAPI): void {
	let turnPending = false;
	pi.on("context", () => {
		turnPending = true;
		return undefined;
	});
	pi.on("agent_end", () => {
		turnPending = false;
	});
	pi.on("before_provider_request", (event, ctx) => {
		const turn = turnPending;
		turnPending = false;
		const first = withFolderBreakpoint(event.payload);
		if (!turn) return first;
		// The log is read only for a request whose standing text can be
		// cut: one of another API's shape, or with caching off, asks it
		// nothing.
		const cut = first ?? withBornCut(event.payload);
		if (cut === undefined) return undefined;
		const born = bornCut(ctx.sessionManager);
		if (first === undefined) return born ? cut : undefined;
		if (!born) pi.appendEntry(BORN_CUT_ENTRY);
		return first;
	});
}
