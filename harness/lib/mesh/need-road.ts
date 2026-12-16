/**
 * The road harness code puts a need to the mesh by, without a
 * model's tool call.
 *
 * mesh_send's `need` is the model's road: it finds the live cell that
 * works on what a message is about and writes to it alone
 * (extensions/mesh-workflow/tools/need.ts). A line the person typed
 * that asks beyond its session's mission goes the same road, sent by
 * the harness itself, so the mesh extension answers here for whatever
 * asks, over the session's bus: the asker imports nothing of the mesh
 * extension, and a session off the mesh has no road, which its asker
 * says rather than sending nowhere.
 */

import type { EventBus } from "@earendil-works/pi-coding-agent";

/** What a need says: the words of the work it is about, and its text. */
export interface NeedPut {
	readonly about: string;
	readonly text: string;
}

/** What became of a need put on the road. */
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
export type NeedRoad = (need: NeedPut) => Promise<NeedWent>;

/** The channel a road is asked for on. */
const NEED_ROAD_ASK = "agentic-harness.pi/mesh/need-road";

/** The road, if the session is on the mesh, found now. */
export function findNeedRoad(
	bus: Pick<EventBus, "emit">,
): NeedRoad | undefined {
	let found: NeedRoad | undefined;
	bus.emit(NEED_ROAD_ASK, (road: NeedRoad) => {
		found ??= road;
	});
	return found;
}

/**
 * Answer every asker with the road `open` gives at that moment, which
 * is none while the session is off the mesh. Returns a disposer.
 */
export function announceNeedRoad(
	bus: EventBus,
	open: () => NeedRoad | undefined,
): () => void {
	return bus.on(NEED_ROAD_ASK, (answer) => {
		const road = open();
		if (road !== undefined && typeof answer === "function") answer(road);
	});
}
