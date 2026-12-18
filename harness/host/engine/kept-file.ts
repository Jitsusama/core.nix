/**
 * The log of a conversation held before its first message, written at its
 * start so a restart brings the same conversation back.
 */
import { existsSync, mkdirSync, writeFileSync } from "node:fs";
import { dirname } from "node:path";
import type { SessionManager, SessionManagerStatics } from "./pi-session.ts";

/**
 * The session manager over a kept file. pi writes a session's file only
 * once it holds a message, and pi opening a file that isn't there names a
 * new conversation, so a conversation held before its first message would
 * come back from a restart as another. What pi holds of it so far (its
 * header, and a fork's branch) is written at start, as pi would write it,
 * and the file opened as pi opens any other. A file already written is
 * pi's to keep, as it is.
 *
 * Its folder is made first, as pi's own first write makes it: pi 1.6
 * made a new conversation's folder as it named the file, but pi 1.10
 * makes it only at that first write, so a folder no conversation has yet
 * written into isn't there.
 */
export function keptFile(
	sessions: { readonly SessionManager: Pick<SessionManagerStatics, "open"> },
	manager: SessionManager,
): SessionManager {
	const file = manager.getSessionFile();
	if (!file) throw new Error("pi named no file for the conversation");
	if (existsSync(file)) return manager;
	const entries = [manager.getHeader(), ...manager.getEntries()];
	mkdirSync(dirname(file), { recursive: true });
	writeFileSync(
		file,
		entries.map((entry) => `${JSON.stringify(entry)}\n`).join(""),
		{ flag: "wx" },
	);
	return sessions.SessionManager.open(file);
}
