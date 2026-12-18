/**
 * The road a session's trees go by beside a pass of its scratch
 * sent ahead (scratch-ahead-asked.ts's `TreesAhead`): what names
 * them on the machine the session runs on, and what cuts them on
 * the machine its passes are sent to.
 *
 * A pass names the trees the work tool's records say the session
 * holds, read afresh as its carry reads them, each named only
 * where a landing could cut it (trees-ahead-named.ts). Those of its
 * hypha that would go along with it are not named: which do is
 * read through the session's own pi, which no script may load, so
 * they are made by their arrival as they always were. Where the
 * session's can't be read the pass names none and is written all
 * the same: a
 * scratch goes ahead whatever its trees do, and a tree no pass
 * names is made by its arrival as it always was. The landing then
 * takes away what it cut for the session before, and the next pass
 * that reads them has them cut again.
 *
 * Each git that reads a tree puts the tree's own settings aside, as
 * the git that cuts one does (trees-ahead-git.ts): a pass is asked
 * by a node, at no word of the session's person, in trees whatever
 * works in them may write.
 */

import { homedir } from "node:os";
import { type Exec, spawnExec } from "../../core/exec/index.ts";
import { cutTreeDir, treesHeldByNow } from "../work-records.ts";
import { treesCutBeside } from "./trees-ahead-asked.ts";
import { noProgramOfTheirs } from "./trees-ahead-git.ts";
import { treesNamedAhead } from "./trees-ahead-named.ts";

/** Whose trees: a session and the hypha it has loaded. */
interface Whose {
	readonly quest: string;
	readonly session: string;
}

/** Where a session's trees are named: the machine it runs on. */
export interface NamingAt {
	readonly exec: Exec;
	readonly home: string;
	/** Where the work tool cuts trees. */
	readonly trees: string;
	/** The trees the session holds, as paths. */
	readonly taken: (whose: Whose) => Promise<readonly string[]>;
}

/** This machine, as a session that runs on it has its trees named. */
const here = (): NamingAt => ({
	exec: spawnExec({ env: { LC_ALL: "C" } }),
	home: homedir(),
	trees: cutTreeDir(),
	taken: ({ session }) => treesHeldByNow(session),
});

/**
 * What `whose` session's ahead file says under `trees`, read `at`
 * the machine it runs on: its trees as a landing could cut them, or
 * nothing where it holds none such or they couldn't be read.
 */
export async function treesNamedFor(
	whose: Whose,
	at: NamingAt = here(),
): Promise<unknown> {
	let taken: readonly string[];
	try {
		taken = await at.taken(whose);
	} catch {
		// Unread, so none is named: the pass is written without them.
		return undefined;
	}
	const { exec } = noProgramOfTheirs(at.exec);
	const named = await treesNamedAhead(exec, taken, at);
	return named.length === 0 ? undefined : named;
}

/** The trees' road on this machine, as a pass ahead calls it. */
export const treesAheadRoad = () => ({
	named: (whose: Whose) => treesNamedFor(whose),
	cut: treesCutBeside,
});
