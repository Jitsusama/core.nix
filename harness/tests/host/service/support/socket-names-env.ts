/**
 * What a process a test starts with an environment of its own needs, so
 * it names a long socket as the test's own process does: where the run
 * keeps its sockets' short names (tests/setup/temp-root.ts), which the
 * harness reads from its environment (lib/internal/socket-name.ts).
 * Nothing where the run names no such folder, as where /tmp may not be
 * written.
 */

import { SOCKET_NAMES } from "../../../setup/temp-root.ts";

/** The run's folder of socket names, as an environment's own entry. */
export function socketNamesEnv(): Record<string, string> {
	const names = process.env[SOCKET_NAMES];
	return names ? { [SOCKET_NAMES]: names } : {};
}
