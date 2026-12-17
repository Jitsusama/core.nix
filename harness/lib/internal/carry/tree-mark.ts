/**
 * The mark a hypha's tree on a room bears in its folder, as an
 * arrival reads and leaves one.
 */

import type { HeldFolder } from "./held-folder.ts";

/** The file a hypha's cut leaves in its tree's folder, naming the hypha. */
export const MARK = ".quest";

/** The hypha the carry at `from` is of, or nothing where it is of none. */
export function markedFor(_from: string): string | undefined {
	return undefined;
}

/**
 * Why no tree of `hypha` is put in `folder` for the mark it bears, as
 * a place's refusal says it; nothing where it bears that hypha's.
 */
export function markRefused(
	_folder: string,
	_hypha: string | undefined,
): string | undefined {
	return undefined;
}

/** Marks the folder held as `into` with `hypha`; answers why it isn't. */
export function markFolder(
	_into: Pick<HeldFolder, "at">,
	_hypha: string,
): string | undefined {
	return undefined;
}
