/**
 * How a room's seat ends its pi for its hold to start it again, and
 * how the pi that start made knows itself by the entry the quit left
 * (room.ts makes the start and reads both).
 */

import type { ExtensionContext } from "@earendil-works/pi-coding-agent";
import { PARKED_EXIT } from "../../lib/internal/session/park.ts";
import {
	exitWith,
	takeBackExit,
} from "../../lib/internal/session/parked-exit.ts";
import {
	askQuit,
	takeBackQuit,
} from "../../lib/internal/session/quit-asker.ts";
import { RESTARTING_ENTRY } from "./start-over.ts";

/** Who asks pi to quit as the seat starts again. */
const QUIT_BY = "reload-workflow, starting again on the harness its node laid";

/**
 * Whether the newest entry a start-again left in `branch` was for the
 * harness at `laid`: this process is then the one that start made, and
 * it runs another all the same. One that says the seat stayed, its quit
 * not having held, was left by this process and is no start.
 */
export function startedFor(branch: readonly unknown[], laid: string): boolean {
	for (let at = branch.length - 1; at >= 0; at--) {
		const entry = branch.at(at);
		if (
			typeof entry !== "object" ||
			entry === null ||
			!("type" in entry) ||
			entry.type !== "custom" ||
			!("customType" in entry) ||
			entry.customType !== RESTARTING_ENTRY
		) {
			continue;
		}
		const data = "data" in entry ? entry.data : undefined;
		return (
			typeof data === "object" &&
			data !== null &&
			"laid" in data &&
			data.laid === laid &&
			!("stayed" in data && data.stayed === true)
		);
	}
	return false;
}

/**
 * End this pi with the code that says it parked: its node wrote the
 * hold's wake with the command it named, so that exit starts the
 * command at once, and any other exit would end the hold and its window.
 */
export function quitAsParked(ctx: ExtensionContext, stayed: () => void): void {
	// It stays up after all: a later quit is a quit, not a park.
	const takeBack = () => {
		takeBackExit();
		takeBackQuit(QUIT_BY);
		stayed();
	};
	exitWith(PARKED_EXIT);
	askQuit(QUIT_BY);
	try {
		void Promise.resolve(ctx.shutdown()).catch(takeBack);
	} catch {
		takeBack();
	}
}
