/** A complete, idle machine for tests of what git and the broker keep. */
import { afterEach, beforeEach, vi } from "vitest";
import * as machine from "../../../../lib/core/work/busy-among.ts";

/** A fenced test process cannot see the machine's process table. */
export function idleMachine(): void {
	beforeEach(() => {
		vi.spyOn(machine, "busyAmong").mockResolvedValue(new Set());
	});
	afterEach(() => {
		vi.restoreAllMocks();
	});
}
