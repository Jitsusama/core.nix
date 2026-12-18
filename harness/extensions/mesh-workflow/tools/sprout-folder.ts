/**
 * mesh_sprout's answer where a cloud machine's node refused the folder
 * a lane was to begin in, or a start that named a machine beside its
 * own and no folder: the node's own words of what was wrong, then what
 * to ask in its place, where each refusal once ended on asking again
 * with the same folder.
 */

import type { SproutAnswer } from "../../../lib/mesh/sprout.ts";

/** What of a call a folder's refusal is judged by. */
interface Asked {
	readonly folder?: string;
	readonly machine?: string;
}

/** Whether the session asking reaches its node through the worker socket. */
interface From {
	readonly worker: boolean;
}

/**
 * The words only a room's node says, and only where it refuses the
 * folder a lane below its asker's hold was to begin in, one that
 * isn't there, isn't a folder or isn't within that hold's tree. They
 * stand in the sentence its refusal ends on, after what was wrong and
 * a colon, which says how mycelium's own command names a folder:
 * words no tool here takes. A node of 17 December 2026 words that
 * sentence anew and keeps these, so they are all that is matched.
 */
const FOLDER_REFUSED = " a folder within its asker's tree";

/**
 * What a room's session is told to ask in place of a folder its node
 * refused. On 16 December 2026 one was refused three folders running
 * before a fourth took: a zone's path, which mycelium joins to the
 * session's own folder, its home; its own tree, which only its
 * account reads and its node runs as another; and the room's
 * checkout, which lies outside its hold's tree. Each refusal ended on
 * asking again with the same folder, and none said that the folder
 * left out begins the lane.
 *
 * A node of 17 December 2026 begins a lane in a tree its machine cuts
 * of a repository named by its host, so that is said too, as
 * `repository`: but not of a `folder` that itself spells one, which
 * only a node from before that day refuses as a folder.
 */
function leaveFolderOut(folder: string): string {
	const repository = SPELLS_REPOSITORY.test(folder.trim())
		? ""
		: " To begin it in another repository, name that repository as folder by its host, such as github:owner/repo.";
	return `Don't ask again with this folder. From a session on a cloud machine that names no machine, call mesh_sprout with folder left out: the lane begins in a tree its machine cuts for it of what this session's own tree is cut of, its zone or its repository, or, where none is cut for it, with no repository where that machine cuts its trees, its session then cutting a tree of its own; so say the repository or zone in the words all the same. This machine's node takes a folder only within where it cuts its trees and only one its own account can read, which a zone's path, a session's own tree and the machine's checkout are not.${repository} To have a tree cut for a zone before the lane starts, name a cloud machine beside this one in machine, with the zone as folder.`;
}

/**
 * A folder that spells a repository by its host, `<host>:<owner>/<repo>`,
 * as mycelium reads one (its sprout/spelled.rs): a word before a colon,
 * then an owner and a name with one slash between.
 */
const SPELLS_REPOSITORY = /^[^:/\s]+:[^/\s]+\/[^/\s]+$/u;

/**
 * What is said where the node of a worker's session, `from`, refused
 * the folder `asked` names for a lane on its own machine: the node's
 * own words of what was wrong with it, then what to ask in its place.
 * Nothing where the refusal is of anything else, which is said as any
 * is. No name is made for it: the node judged the folder before it
 * started anything, and the ask that works is another ask. A name
 * the call brought is said on by its caller ({@link keptUnder}).
 */
export function folderRefused(
	answered: Extract<SproutAnswer, { ok: false }>,
	asked: Asked,
	from: From,
): string | undefined {
	if (!from.worker || answered.mayLand) return undefined;
	const folder = asked.folder?.trim();
	if (!folder || asked.machine?.trim()) return undefined;
	const named = answered.reason.indexOf(FOLDER_REFUSED);
	if (named < 0) return undefined;
	// The colon that opens the sentence those words stand in.
	const ends = answered.reason.lastIndexOf(": ", named);
	if (ends < 0) return undefined;
	return `${answered.reason.slice(0, ends)}. ${leaveFolderOut(folder)}`;
}

/**
 * What goes after such an answer where the call brought the name
 * `given`, an earlier answer's: that earlier ask may have begun a
 * lane, which only an ask under its name joins, so the name stays in
 * the words and in the details, and a next ask draws no fresh one
 * that would begin a second lane beside it.
 */
export function keptUnder(given: string): string {
	return ` This ask came under name: "${given}", an earlier answer's: ask under it again only with what that earlier ask named, so a lane it began is joined and none begun twice.`;
}

/**
 * Words a node says where a start on a machine beside its asker's
 * names nothing that machine cuts a tree of, as mycelium writes them
 * (`names_none` in its node's worker/sprout/repository.rs). It says
 * them of a folder named that is no zone too, so they answer a start
 * with no folder only by {@link folderOwed}'s own guard on the
 * folder. A node of 17 December 2026 goes on to name a repository
 * too and keeps these, so they are all that is matched; reworded
 * there, the refusal is said as it came.
 */
const NAMES_NOTHING_BESIDE =
	" names a zone, a path of plain parts within its checkout";

/**
 * What a cloud machine's session is told to name where it named a
 * machine beside its own and no folder. On 17 December 2026 one
 * machine counted five such starts refused in a day, in four
 * sessions: the folder's own words said it may be left out, each
 * refusal ended on asking again with the same words, folder and
 * machine, and no refusal named the word for no repository.
 */
const NAME_ONE_OF_THREE =
	"Don't ask again with folder left out. With a cloud machine beside this one named, folder says what the lane begins in there, since nothing of this session's is on that machine, and it is one of three: a zone, as a path within that machine's checkout, which it cuts a tree for; a repository by its host, such as github:owner/repo, where that machine cuts trees of one; or the word none, for work with no repository, which begins there in a folder of its own. To keep it on this machine, name this machine in machine with folder left out; with machine left out too, the node chooses a cloud machine.";

/**
 * What is said where the node of a worker's session, `from`, refused a
 * start `asked` names a machine for and no folder, since it named
 * nothing that machine begins a lane in: the node's own words, then
 * what to name. Nothing where a folder was named, which the node's
 * words judge as it is, or where the refusal is of anything else. No
 * name is made for it: the node judged the start before it began
 * anything, and the ask that works is another ask. A name the call
 * brought is said on by its caller ({@link keptUnder}).
 */
export function folderOwed(
	answered: Extract<SproutAnswer, { ok: false }>,
	asked: Asked,
	from: From,
): string | undefined {
	if (!from.worker || answered.mayLand) return undefined;
	if (asked.folder?.trim() || !asked.machine?.trim()) return undefined;
	if (!answered.reason.includes(NAMES_NOTHING_BESIDE)) return undefined;
	return `${answered.reason}. ${NAME_ONE_OF_THREE}`;
}
