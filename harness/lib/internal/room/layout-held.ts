/**
 * The one home folder a test suite has read as the layout held before
 * a config could tell one, whatever the machine's config tells.
 *
 * It stands apart from the reader (`layout.ts`) so the suite's setup,
 * which every lane loads, imports this file and nothing the reader
 * reads a config with.
 */

import { homedir } from "node:os";
import { processGlobal } from "../process/process-global.ts";

/** The home folder so held, one for the process, or none. */
const held = (): { home?: string } =>
	processGlobal("room-layout-held", (): { home?: string } => ({}));

/**
 * Has the suite's own home folder read as the layout held before,
 * whatever the machine the tests run on tells in its config, so a case
 * that leaves the layout unsaid is the same case on every machine. A
 * case that tells a layout names a home folder of its own.
 */
export function holdRoomLayoutForTests(): void {
	held().home = homedir();
}

/** Whether `home` is the folder a suite has so held. */
export function roomLayoutHeld(home: string): boolean {
	return held().home === home;
}
