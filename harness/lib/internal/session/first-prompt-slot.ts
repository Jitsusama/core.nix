/**
 * The conversation's record of its first prompt, kept apart from pi's
 * argument parser so the host's engine, which node loads without pi's
 * module aliases, can admit a conversation's first words and say when it
 * has handed them on. first-prompt.ts reads the same record to say
 * whether that prompt is still on its way.
 *
 * A host's open hands a conversation its first words as text, which
 * the host's own command line never holds, so the record keeps them:
 * whoever reads whose a line is (person-behind.ts) takes them for the
 * start's until the machine's node vouches that the person typed them
 * (lib/mesh/typed-mark.ts), which is kept here too.
 */

import {
	ambientSession,
	hosted,
	type SessionRef,
	sessionSlot,
} from "../../core/session/index.ts";

/** What the conversation has seen of its first prompt, across reloads. */
export interface FirstPromptSlot {
	/** A run started, or the host handed its first words to pi. */
	ran: boolean;
	hasInitialWords?: boolean;
	/** The first words a host's open handed it, whole and as they came. */
	words?: string;
	/** Its node vouched those words as ones the person typed. */
	theirs?: true;
	/** Who is told once it is on its way no longer, each once. */
	waiting?: Set<() => void>;
}

/**
 * A conversation's record, made on first use: the one `session` names,
 * else the one whose hook or tool the host is running. A hook pi calls
 * outside that wrapping, as it does an input hook, names its own.
 */
export function firstPromptSlot(session?: SessionRef): FirstPromptSlot {
	return sessionSlot("agentic-harness.pi/first-prompt", session, () => ({
		ran: false,
	}));
}

/** Admit hosted initial words once, before extension loading; no-op on pi. */
export function noteFirstPrompt(words: string | undefined): void {
	if (!hosted()) return;
	const current = firstPromptSlot();
	current.hasInitialWords = words !== undefined;
	current.ran = false;
	if (words === undefined) delete current.words;
	else current.words = words;
	delete current.theirs;
}

/**
 * The first words a host's open handed `session`, or none: none on a
 * pi of its own, whose start hands it words by its command line or
 * its environment, and none where nothing names the conversation.
 */
export function openedWith(session?: SessionRef): string | undefined {
	if (!hosted()) return undefined;
	if (session === undefined && ambientSession() === undefined) return undefined;
	return firstPromptSlot(session).words;
}

/** Whether its node vouched the words {@link openedWith} says as the person's. */
export function openedTheirs(session?: SessionRef): boolean {
	return (
		openedWith(session) !== undefined &&
		firstPromptSlot(session).theirs === true
	);
}

/** `session`'s node vouched the first words its host's open handed it; no-op on pi. */
export function noteOpenedTheirs(session: SessionRef): void {
	if (!hosted()) return;
	firstPromptSlot(session).theirs = true;
}

/**
 * The host has handed the conversation's first words to pi, which holds
 * them or took them as a command, so they are on their way no longer;
 * no-op on pi. Words that never become a run, as a command's don't, end
 * their wait here rather than on a clock.
 */
export function firstPromptHandedOn(): void {
	if (!hosted()) return;
	firstPromptOver(firstPromptSlot());
}

/**
 * `current`'s first prompt is on its way no longer: a run started, or
 * its host handed it to pi. Whoever waited on that is told, each once
 * and in the order they began to wait; one that throws costs none
 * after it its word, nor whoever says the prompt is over its own step.
 */
export function firstPromptOver(current: FirstPromptSlot): void {
	current.ran = true;
	const waiting = current.waiting;
	if (waiting === undefined) return;
	delete current.waiting;
	for (const told of waiting) {
		try {
			told();
		} catch {
			// A waiter gone with a reload, or one whose own step failed: the
			// run that began, or the host's open, goes on without it.
		}
	}
}

/**
 * Has `told` called once `current`'s first prompt is on its way no
 * longer ({@link firstPromptOver}); answers what stops it waiting.
 */
export function awaitFirstPromptOver(
	current: FirstPromptSlot,
	told: () => void,
): () => void {
	current.waiting ??= new Set();
	current.waiting.add(told);
	return () => {
		current.waiting?.delete(told);
	};
}
