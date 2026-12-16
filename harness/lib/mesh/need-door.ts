/**
 * The door harness code puts a need to the mesh through, without a
 * model's tool call.
 *
 * mesh_send's `need` is the model's road: it finds the live cell that
 * works on what a message is about and writes to it alone
 * (extensions/mesh-workflow/tools/need.ts). A line the person typed
 * that asks beyond its session's mission goes the same road, sent by
 * the harness itself, so the mesh extension answers here for whatever
 * asks, over the session's bus: the asker imports nothing of the mesh
 * extension, and a session off the mesh has no door, which its asker
 * says rather than sending nowhere.
 */

import type { EventBus } from "@earendil-works/pi-coding-agent";

/** What a need says: the words of the work it is about, and its text. */
export interface NeedPut {
	readonly about: string;
	readonly text: string;
}

/** What became of a need put through the door. */
export interface NeedWent {
	readonly sent: boolean;
	/** The id of the message that carries it, when it went. */
	readonly message?: string;
	/** The cells it reached, by address, when it went. */
	readonly reached: readonly string[];
	/** What the mesh said of it: where it went, or why it didn't. */
	readonly said: string;
}

/** Puts a need to the mesh as this session. */
export type NeedDoor = (need: NeedPut) => Promise<NeedWent>;

/** The channel a door is asked for on. */
const NEED_DOOR_ASK = "agentic-harness.pi/mesh/need-door";

/** The door, if the session is on the mesh, found now. */
export function findNeedDoor(
	bus: Pick<EventBus, "emit">,
): NeedDoor | undefined {
	let found: NeedDoor | undefined;
	bus.emit(NEED_DOOR_ASK, (door: NeedDoor) => {
		found ??= door;
	});
	return found;
}

/**
 * Answer every asker with the door `open` gives at that moment, which
 * is none while the session is off the mesh. Returns a disposer.
 */
export function announceNeedDoor(
	bus: EventBus,
	open: () => NeedDoor | undefined,
): () => void {
	return bus.on(NEED_DOOR_ASK, (answer) => {
		const door = open();
		if (door !== undefined && typeof answer === "function") answer(door);
	});
}
