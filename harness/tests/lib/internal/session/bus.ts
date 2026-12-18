/**
 * A bus as pi's, for the tests of what a session says and hears on one:
 * what is emitted on a channel reaches each handler put on it, until the
 * handler's disposer is called.
 */

import { EventEmitter } from "node:events";

/** A bus as pi's: emit and on, with a disposer. */
export function bus() {
	const emitter = new EventEmitter();
	return {
		emit: (channel: string, data: unknown) => emitter.emit(channel, data),
		on: (channel: string, handler: (data: unknown) => void) => {
			emitter.on(channel, handler);
			return () => emitter.off(channel, handler);
		},
	};
}
