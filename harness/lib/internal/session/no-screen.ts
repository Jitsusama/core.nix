/**
 * A session whose pi draws nothing.
 *
 * A host can bind a conversation with no screen of pi's: its extensions
 * get no interface, and until 16 December a panel there answered as if
 * cancelled, since nobody could see it. Such a session's person still
 * has a window, one that is not pi's: it reads the session from its
 * machine's node and draws what it finds there. So a session bound
 * this way says what it would have drawn, whole, where the node reads
 * it, and takes each answer back by its id (lib/ui/panel/panel-said.ts).
 *
 * What is said so far is one question (extensions/ask-workflow). Every
 * gate still answers as it did with no interface: most decide on that
 * before they reach a prompt, and a prompt that names no choices is
 * not said. A session on a quest kept home says no word of its want
 * past its machine (lib/mesh/peer.ts), its panel and its choices among
 * them, so a question asked there waits unanswered until its asker
 * takes it back.
 *
 * Only its host says so, as it binds the conversation
 * (host/engine/headless.ts). A session with no interface for another
 * reason, a print run or a subagent, has nobody reading its node for
 * panels, and waits on none.
 */

import { type SessionRef, sessionCell } from "../../core/session/index.ts";

/** The session's cell that holds whether it was bound with no screen. */
const BOUND = "agentic-harness.session-no-screen";

/** Say the session `ref` names, or the ambient one, was bound with no screen. */
export function boundWithNoScreen(ref?: SessionRef): void {
	sessionCell<true>(BOUND, ref).set(true);
}

/**
 * Whether the session `ref` names, or the ambient one, was bound with
 * no screen, so what it draws is said.
 */
export function drawsNothing(ref?: SessionRef): boolean {
	return sessionCell<true>(BOUND, ref).get() === true;
}

/** Forget how the session was bound. For tests. */
export function forgetNoScreen(): void {
	sessionCell<true>(BOUND).clear();
}
