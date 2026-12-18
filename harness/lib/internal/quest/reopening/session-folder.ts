/**
 * The folder pi keeps a session's record in, by where the session
 * runs.
 *
 * It is a file of its own, importing nothing of the package, so that
 * what asks only where a record lies loads nothing more: a room's
 * launcher waits on such a question before every start of a session by
 * its id (lib/internal/carry/begins-hand.ts), and beside the placing
 * of carried sessions (carried.ts) it loaded 196 files.
 */

import { join } from "node:path";

/** The session folder pi keeps for `cwd`, under the store `sessions`. */
export function sessionFolderOf(sessions: string, cwd: string): string {
	return join(
		sessions,
		`--${cwd.replace(/^[/\\]/, "").replace(/[/\\:]/g, "-")}--`,
	);
}
