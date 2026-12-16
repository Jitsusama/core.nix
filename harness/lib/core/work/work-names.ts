/**
 * The names the harness writes in the work state folder and in a
 * tree's place, one list.
 *
 * Whatever judges what a folder holds, a sweep taking leftovers or a
 * cut asking whether a tree's place is free, reads a name here as the
 * harness's own and never as a hand's work. A writer of a new name
 * adds its row in the same change, and
 * `tests/core/work/tree-taken-live.test.ts` holds the `tree` rows
 * against each writer's own name for its file.
 *
 * `in` says where a name is written: `state` for an entry of the work
 * state folder, or of the folder the trees lie in where a room keeps
 * them apart; `tree` for a name written in a tree's own place.
 */
export const WORK_NAMES = {
	".pi-tree-taken": {
		in: "tree",
		what: "Where a taken tree's work is and how to cut it again, for a session parked in the folder a sweep made again there (tree-taken-file.ts).",
	},
} as const satisfies Readonly<
	Record<string, { readonly in: "state" | "tree"; readonly what: string }>
>;
