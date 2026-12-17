/**
 * The one home folder a test suite has read as a layout of its own
 * telling, whatever the machine's config tells.
 *
 * It stands apart from the reader (`layout.ts`) so the suite's setup,
 * which every lane loads, imports this file and nothing the reader
 * reads a config with. The layout's shape is written out here for the
 * same reason; it is the reader's own (`../workplace/room.ts`).
 */

import { homedir } from "node:os";
import { processGlobal } from "../process/process-global.ts";

/** A layout a suite holds its home folder to. */
interface HeldLayout {
	readonly root: string;
	readonly store: string;
	readonly repositories: readonly (readonly string[])[];
	readonly machines?: string;
}

/** The home folder so held and its layout, one for the process, or none. */
const held = (): { home?: string; layout?: HeldLayout } =>
	processGlobal(
		"room-layout-held",
		(): { home?: string; layout?: HeldLayout } => ({}),
	);

/**
 * Has the suite's own home folder read as `layout`, whatever the
 * machine the tests run on tells in its config, so a case that leaves
 * the layout unsaid is the same case on every machine, a cloud one
 * among them. A case that tells a layout names a home folder of its
 * own.
 */
export function holdRoomLayoutForTests(layout: HeldLayout): void {
	const now = held();
	now.home = homedir();
	now.layout = layout;
}

/** The layout a suite holds `home` to, where it holds that folder. */
export function roomLayoutHeld(home: string): HeldLayout | undefined {
	const now = held();
	return now.home === home ? now.layout : undefined;
}
