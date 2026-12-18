/**
 * The layout a test suite has stand where the one held before a
 * config could tell stood, and the one home folder it reads as that
 * layout whatever the machine's config tells.
 *
 * It stands apart from the reader (`layout.ts`) so the suite's setup,
 * which every lane loads, imports this file and nothing the reader
 * reads a config with. The layout's shape is written out here for the
 * same reason; it is the reader's own (`../workplace/room.ts`).
 */

import { homedir } from "node:os";
import { processGlobal } from "../process/process-global.ts";

/** A layout a suite holds. */
interface HeldLayout {
	readonly root: string;
	readonly store: string;
	readonly repositories: readonly (readonly string[])[];
	readonly machines?: string;
	readonly link?: readonly string[];
}

/** What a suite holds: its layout and the home folder read as it. */
interface Held {
	readonly home: string;
	readonly layout: HeldLayout;
}

/** What is held, one for the process, or nothing. */
const held = (): { now?: Held } =>
	processGlobal("room-layout-held", (): { now?: Held } => ({}));

/**
 * Has `layout` stand for the rest of the process where the layout
 * held before a config could tell stood, so a case that leaves the
 * layout unsaid, in the suite's own home folder or in one a case
 * makes, is the same case on every machine, a cloud one among them.
 * The suite's own home folder is read as it whatever the machine's
 * config tells; a home folder a case makes still tells its own.
 */
export function holdRoomLayoutForTests(layout: HeldLayout): void {
	held().now = { home: homedir(), layout };
}

/** Lets go of what {@link holdRoomLayoutForTests} held. */
export function releaseRoomLayoutForTests(): void {
	held().now = undefined;
}

/** What a suite holds, where one holds anything. */
export function roomLayoutHeld(): Held | undefined {
	return held().now;
}
