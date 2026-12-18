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
 * What is said so far is one question (extensions/ask-workflow) and a
 * command guard's approval: a risky history command, a commit, a pull
 * request and an issue (lib/guardian/gate-prompt.ts). Every other
 * gate is not said: most decide on having no interface before they
 * reach a prompt, and a prompt that names no choices is not said. So
 * such a gate, refusing for want of a screen, says that it could not
 * ask (`CANT_ASK_HERE`), never that nobody is there or that its person
 * cancelled.
 *
 * A session on a quest kept home says no word of its want past its
 * machine (lib/mesh/peer.ts), its panel and its choices among them, so
 * a question asked there waits unanswered until its asker takes it
 * back.
 *
 * Only its host says so, as it binds the conversation
 * (host/engine/headless.ts). A session with no interface for another
 * reason, a print run or a subagent, has nobody reading its node for
 * panels, and waits on none.
 *
 * Its presence says it too, as `drawsNothing` beside its host
 * (extensions/mesh-workflow/in-place.ts), so that window shows the
 * session's record where joining it would show a blank hold. The word
 * grants nothing, and nothing here acts on it.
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

/**
 * Why a session bound with no screen can't put a gate to its person,
 * as the clause a refusal carries after what waits on them.
 */
export const CANT_ASK_HERE =
	"this session has no screen of pi's to ask it on: so far only a question with its choices and a command guard's approval are answered from the window that reads it";

/** Forget how the session was bound. For tests. */
export function forgetNoScreen(): void {
	sessionCell<true>(BOUND).clear();
}
