/**
 * What a conversation kept on disk goes with it when its host closes
 * it for good.
 *
 * A plain pi removes its session's stored results and page bundles as
 * it quits. A hosted conversation's quit removes nothing, since a host
 * stop quits every conversation it will resume, so until 16 December
 * one closed for good left both folders standing until some session's
 * start on the machine reaped them (`ownership.ts`), and where no
 * roster could be read, for good. The host knows the one moment that
 * tells a close from a stop: a close asked of it has committed and
 * its hold is dropped. It asks this then.
 *
 * The folder is named by the conversation's id alone, as its makers
 * name it (`../../result/location.ts`, `../../web/envelope/sink.ts`),
 * so nothing here reads an ownership record: the host that held the
 * conversation is the one saying it is over. What that costs is the
 * cost of a plain pi's quit: a conversation taken up again from its
 * log names handles and paths that went, and the tool is run again.
 */

import { lstat } from "node:fs/promises";
import { join } from "node:path";
import { removeTreeOff } from "../../../internal/files/remove-tree.ts";

/** What a close for good took, and what it left. */
export interface ArtifactsTaken {
	/** Each folder removed, by path. */
	readonly took: readonly string[];
	/** Each folder that stands all the same, and why. */
	readonly left: readonly { readonly dir: string; readonly why: string }[];
}

/**
 * Remove the folder named for `sessionId` from each of `roots`, off
 * the thread a host's conversations share. A root with no such folder
 * is passed over, and none is made. One that is a link, or no folder,
 * is left and said: nothing a conversation wrote stands so. Rejects
 * only for an id that names no single folder, before anything is
 * touched; a folder that won't go is said in `left`.
 */
export async function takeArtifactsOf(
	sessionId: string,
	roots: readonly string[],
): Promise<ArtifactsTaken> {
	const name = encodeURIComponent(sessionId);
	if (name === "" || name === "." || name === "..")
		throw new Error(`${JSON.stringify(sessionId)} is no conversation's id`);
	const took: string[] = [];
	const left: { dir: string; why: string }[] = [];
	for (const root of roots) {
		const dir = join(root, name);
		try {
			if (!(await lstat(dir)).isDirectory()) {
				left.push({ dir, why: "it is no folder of its own" });
				continue;
			}
		} catch {
			// Nothing there: the conversation kept none in this root.
			continue;
		}
		try {
			await removeTreeOff(dir);
			took.push(dir);
		} catch (error) {
			left.push({
				dir,
				why: error instanceof Error ? error.message : String(error),
			});
		}
	}
	return { took, left };
}
