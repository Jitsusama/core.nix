/**
 * The hypha a sprout's start made from its seed goes with its session,
 * where a cell asked the start and nothing was written under it.
 *
 * A sprout makes its hypha before its first turn (sprout-start.ts), so
 * a session that then does nothing leaves one behind: a record every
 * list still shows and a scratch folder a session's move still weighs.
 * On 16 December 1,130 scratch folders stood on 33 machines. So a quit
 * retires such a hypha, as abandoned and never as landed, and its
 * Journey says which session quit and that nothing was written.
 *
 * Only at a quit: a reload, a park and a swap end no work, and a
 * signal that took the session away is no end of its own, which its
 * record says (signal-stamp.ts). A session with no record is left
 * alone, since nothing then tells the two apart.
 *
 * Never where a person is behind the session: its log holds a line of
 * theirs, or its node says they asked its start or that the cell that
 * asked said they were behind it. The node is asked at the quit, and
 * its answer must name the cell that asked: a node that can't be
 * asked, or names none, leaves the hypha standing, since a start
 * nobody vouches for may be theirs. Nor where a close of it waits on
 * their word: its session tried one that was held on a row for their
 * yes, or they left it there to stay open (../verbs/seal-asked.ts).
 * They were asked, so a quit answers nothing in their place, and no
 * row is left standing over a hypha that is closed.
 *
 * Nothing written means all of: no tree, no session but this one, no
 * alias but the sprout's own marks and its seed's link, a Journey that
 * holds only its making, no file in its folder but its README, its
 * harness log, its Journey's and its sessions', and no file anywhere
 * in its scratch folder. Its README's own words are not weighed: a
 * mission stated and nothing done is still nothing written. A carry
 * leaves its done file in the scratch folder, so a hypha that went to
 * another machine stands.
 *
 * A pi that is killed runs none of this, so its empty hypha stays.
 */

import { type Dirent, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import type { ExtensionContext } from "@earendil-works/pi-coding-agent";
import {
	LINES_SAID_ATTACHMENT,
	questRecordPath,
	SEAT_SESSIONS_ATTACHMENT,
} from "../../../lib/core/internal/quest/record.ts";
import { parseQuestFrontMatter } from "../../../lib/internal/quest/documents/frontmatter.ts";
import {
	journeyEntriesFrom,
	questJourneyLines,
} from "../../../lib/internal/quest/documents/journey.ts";
import { keptSeedIn } from "../../../lib/internal/quest/sessions/kept-seed.ts";
import { sessionsRead } from "../../../lib/internal/quest/sessions/seat-sessions.ts";
import {
	type SproutSeed,
	sproutAlias,
	sproutSeedFrom,
} from "../../../lib/internal/quest/sessions/sprout-seed.ts";
import { cacheWorkspacesRoot } from "../../../lib/internal/quest/workspace/workspace-root.ts";
import { personWroteIn } from "../../../lib/internal/session/person-behind.ts";
import { cellAloneStarted } from "../../../lib/mesh/started-own.ts";
import { workerSocket } from "../../../lib/mesh/worker-socket.ts";
import { logOf } from "../lifecycle.ts";
import type { QuestState } from "../state.ts";
import { sealWaitsOnWord } from "../verbs/seal-asked.ts";
import { sweepQuests } from "../verbs/sweep.ts";
import { defaultWorkspaceRoot, workspaceDirOf } from "../workspace.ts";
import { readRecord } from "./records.ts";
import { linkRef, replayedQuest } from "./sprout-start.ts";

/** What a hypha's Journey says of its making, and nothing else of it. */
const MADE = "Created.";

/** The mark a sprout's own hypha takes for a link an ended one holds. */
const LINK_MARK = "sprout-link";

/**
 * The most entries read under a hypha's folder, or its scratch folder,
 * before it is taken as written in: an empty one holds a handful.
 */
const MOST_ENTRIES = 256;

/**
 * Retire the hypha `session`'s sprout made, at its quit, where a cell
 * asked its start and nothing was written under it; answers the hypha
 * retired, or nothing where it stands. Whatever goes wrong leaves the
 * hypha standing and the quit as it was, and the host's log says why.
 */
export async function retireUntouchedAtQuit(
	state: QuestState,
	ctx: ExtensionContext,
	session: string,
): Promise<string | undefined> {
	try {
		return await retired(state, ctx, session);
	} catch (error) {
		const why = error instanceof Error ? error.message : String(error);
		process.stderr.write(
			`[hypha] a quit couldn't weigh the hypha its sprout made: ${why}\n`,
		);
		return undefined;
	}
}

/** {@link retireUntouchedAtQuit}, less its catch. */
async function retired(
	state: QuestState,
	ctx: ExtensionContext,
	session: string,
): Promise<string | undefined> {
	const log = logOf(ctx);
	const seed = sproutSeedFrom(keptSeedIn(log, session));
	if (!seed) return undefined;
	const made = replayedQuest(state, seed).made;
	if (!made?.dir || made.sealed) return undefined;
	if (personWroteIn(log)) return undefined;
	if (sealWaitsOnWord(ctx, made.id)) return undefined;
	if (writtenUnder(state, made.id, made.dir, session, seed)) return undefined;
	const socket = workerSocket();
	const cell = socket ? await cellAloneStarted(socket) : undefined;
	if (!cell) return undefined;
	// Read after the node's answer, by when a signal's own listener has
	// stamped the record: pi reports a signal as a quit.
	if (readRecord(session)?.endReason !== "quit") return undefined;
	const swept = await sweepQuests(state, "retire", {
		action: "retire",
		id: made.id,
		reason: `session ${session} quit and nothing was written under it; cell ${cell} asked its start, which made this hypha`,
	});
	if (!swept.ok) throw new Error(swept.guidance);
	return made.id;
}

/**
 * Whether anything was written under the hypha `id` at `dir` beyond
 * what its sprout's start and `session`'s own record left there. One
 * that can't be read, or holds more than can be read at a quit, is
 * taken as written in.
 */
function writtenUnder(
	state: QuestState,
	id: string,
	dir: string,
	session: string,
	seed: SproutSeed,
): boolean {
	const readme = readFileSync(join(dir, "README.md"), "utf8");
	const fm = parseQuestFrontMatter(readme)?.frontMatter;
	if (!fm) return true;
	if ((fm.trees ?? []).length > 0) return true;
	if (sessionsRead(dir, fm.sessions).some((one) => one.id !== session)) {
		return true;
	}
	const link = linkRef(seed);
	const own = [sproutAlias(seed), link].filter((one) => one !== undefined);
	const sprouts = (alias: { type: string; value: string }): boolean =>
		alias.type === LINK_MARK ||
		own.some((one) => one.type === alias.type && one.value === alias.value);
	if (!fm.aliases.every(sprouts)) return true;
	const journey = journeyEntriesFrom(questJourneyLines(dir, readme));
	if (journey.some((entry) => entry.prose !== MADE)) return true;
	const record = filesUnder(dir);
	if (!record?.every((file) => isStartsOwn(state.questsRoot, file))) {
		return true;
	}
	const roots = new Set([defaultWorkspaceRoot(), cacheWorkspacesRoot()]);
	return [...roots].some((root) => {
		const scratch = workspaceDirOf(root, id);
		return scratch === undefined || filesUnder(scratch)?.length !== 0;
	});
}

/**
 * Whether `file`, in a hypha's folder, is one a start and a session's
 * own record write: its README, its harness log, its Journey, whose
 * entries are weighed apart, a machine's sessions of it, and a
 * machine's words of the lines the person typed to them, which a
 * session's harness says where none was.
 */
function isStartsOwn(root: string, file: string): boolean {
	const at = questRecordPath(root, file);
	if (!at) return false;
	return (
		at.place === "readme" ||
		at.place === "log" ||
		at.place === "journey" ||
		SEAT_SESSIONS_ATTACHMENT.test(at.rel) ||
		LINES_SAID_ATTACHMENT.test(at.rel)
	);
}

/**
 * Every path under `dir` that is no folder, a link or a device as much
 * as a file; none where there is no such folder, and nothing where it
 * can't be listed or holds more than {@link MOST_ENTRIES}.
 */
function filesUnder(dir: string): string[] | undefined {
	const files: string[] = [];
	const folders = [dir];
	let read = 0;
	for (let folder = folders.pop(); folder; folder = folders.pop()) {
		let entries: Dirent[];
		try {
			entries = readdirSync(folder, { withFileTypes: true });
		} catch (error) {
			const gone = (error as NodeJS.ErrnoException).code === "ENOENT";
			if (gone && folder === dir) return [];
			return undefined;
		}
		read += entries.length;
		if (read > MOST_ENTRIES) return undefined;
		for (const entry of entries) {
			const path = join(folder, entry.name);
			if (entry.isDirectory()) folders.push(path);
			else files.push(path);
		}
	}
	return files;
}
