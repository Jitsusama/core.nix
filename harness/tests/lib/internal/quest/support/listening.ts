/**
 * A test's stand-in server listening at a path, by the path's socket
 * name (lib/internal/socket-name.ts), since a test's folder may lie
 * deeper than a Unix address holds.
 */

import type { Server } from "node:net";
import { socketName } from "../../../../../lib/internal/socket-name.ts";

/** Resolves once `server` listens at `path`. */
export function listening(server: Server, path: string): Promise<void> {
	return new Promise((resolve) => {
		server.listen(socketName(path), resolve);
	});
}
