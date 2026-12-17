/**
 * What the mesh hands a session, said on the session's bus as it is
 * handed.
 *
 * pi tells an extension of a message only where a run reads it: the
 * events of its agent loop. A note the mesh puts in while the session
 * rests, or at a turn's end, goes into the log and to the screen and
 * is told to no extension, so one that must act on what a message
 * carries, with no model's turn, never hears of it. On 17 December a
 * resting cell was handed two needs that each bore a line the person
 * typed, and its hypha kept neither. So the mesh extension says here
 * what it hands, each message whole as the mesh keeps it, whether or
 * not it starts a turn and though the model is shown one line of it;
 * the hearer imports nothing of the mesh extension.
 */

import type { EventBus } from "@earendil-works/pi-coding-agent";
import { isRecord } from "../internal/record.ts";
import { type Message, messageFrom } from "./message.ts";

/** The channel what is handed is said on. */
const HANDED = "agentic-harness.pi/mesh/handed";

/** Say that `messages` were handed to the session; nothing for none. */
export function sayHanded(
	bus: Pick<EventBus, "emit">,
	messages: readonly Message[],
): void {
	if (messages.length > 0) bus.emit(HANDED, { messages });
}

/**
 * Hear what the mesh hands the session, each time it hands something;
 * returns a disposer. What is said there that is no message is left
 * out, and a saying that holds none is not heard.
 */
export function onHanded(
	bus: EventBus,
	listener: (messages: readonly Message[]) => void,
): () => void {
	return bus.on(HANDED, (data) => {
		if (!isRecord(data) || !Array.isArray(data.messages)) return;
		const messages = data.messages.flatMap((one: unknown) => {
			const message = messageFrom(one);
			return message === undefined ? [] : [message];
		});
		if (messages.length > 0) listener(messages);
	});
}
