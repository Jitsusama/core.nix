/**
 * A session's first system message, kept at the head of every request
 * it sends, so a tool change costs its own words and not the whole
 * context again.
 *
 * pi says a later tool change in place, after the conversation, and
 * leaves the request's own tool list as the first system message
 * declared it, so the provider's cached prefix survives a tool that
 * is loaded, dropped or reworded. It does so only where the first
 * message of the transcript is that system message: its Anthropic
 * transport reads the request's prompt and tools from the message at
 * the head, and one that finds no system message there sends the
 * tools as they are now. Each later tool change then moves the list
 * that opens the request, the provider finds no cached prefix, and
 * the call writes the whole context again.
 *
 * pi writes a session's first system message at its first run, so a
 * message sent to a session before that run, as the mesh's word of
 * who else is working is, is logged ahead of it and heads the
 * transcript. On one cloud machine, 14 to 17 December 2026, 9 of the
 * 65 sessions that changed a tool before their first compaction held
 * such a message, and each of the 9 wrote its context again at its
 * first tool change, 7 of them reading nothing from the cache; of the
 * 56 whose system message led, 53 never did. Those rewrites were 16
 * of the 293 misses the ledger calls "prompt changed", and $34.94 of
 * their $86.64 at list prices.
 *
 * Only what a request sends is put in order: the log keeps the order
 * its messages were written in. A session that already sent requests
 * headed by another message writes its context once more, at its
 * first request on this code, and no more at each tool change after.
 * A compaction's snapshot already leads its transcript, so nothing
 * moves there.
 */

import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";

/** A message, as far as its place in a request is decided. */
interface Placed {
	readonly role: string;
}

/**
 * `messages` with their first system message at the head and the rest
 * in the order they had, or undefined where it leads already or there
 * is none to lead.
 */
export function systemMessageLeading<T extends Placed>(
	messages: readonly T[],
): T[] | undefined {
	const at = messages.findIndex((message) => message.role === "system");
	const system = messages[at];
	if (at <= 0 || system === undefined) return undefined;
	return [system, ...messages.slice(0, at), ...messages.slice(at + 1)];
}

/**
 * Put the first system message at the head of each request `pi` sends.
 * Never from `context`: pi hands that event the conversation with its
 * system messages taken out, so a handler there finds none to move and
 * the request goes as logged.
 */
export function keepSystemMessageLeading(pi: Pick<ExtensionAPI, "on">): void {
	pi.on("context_with_system", (event) => {
		const messages = systemMessageLeading(event.messages);
		return messages ? { messages } : undefined;
	});
}
