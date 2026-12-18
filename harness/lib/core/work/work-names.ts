/**
 * The names the harness writes in the work state folder and in a
 * tree's place, one list.
 *
 * A sweep names every folder beside the trees that isn't on it, since
 * what nothing here wrote is nothing here's to take: on 26 November a
 * session moved a tree of 6,122 MiB into a folder of its own naming
 * there, and no line of any sweep said so for twenty days. A writer
 * that makes a new folder there adds its row in the same change.
 * `tests/core/work/set-aside/folders.test.ts` holds the rows against
 * the name each writer it lists gives its folder, so a rename shows; a
 * new writer nobody lists there shows only as its folder named in a
 * sweep's line, which takes nothing of it.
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
	cut: {
		in: "state",
		what: "The broker's records of the trees it cut (lib/internal/work-records.ts).",
	},
	trees: {
		in: "state",
		what: "The trees the broker cuts (lib/internal/work-records.ts).",
	},
	stranded: {
		in: "state",
		what: "The trees git won't read, set aside whole (stranded.ts).",
	},
	"stranded-kept": {
		in: "state",
		what: "What a tree set aside held that was no checkout's, moved out before the rest went (set-aside/taken.ts).",
	},
	"aside-refs": {
		in: "state",
		what: "The notes naming each checkout whose repository holds an ended tree's work under refs/pi-aside/, for the sweep that takes it past its days (kept-work/aside-refs.ts).",
	},
	"kept-branches": {
		in: "state",
		what: "The notes of branches kept for sessions whose tree a sweep took (sweep-kept-branches.ts).",
	},
	"sweep-untold": {
		in: "state",
		what: "What a sweep took and couldn't tell its holders of, kept for the next sweep to say (extensions/work-integration/sweep-untold.ts).",
	},
	"from-home": {
		in: "state",
		what: "The bare stores of commits the machine that made this one fetched for a snapshot, where the repository's host refuses this machine (snapshot-home.ts).",
	},
	".writing": {
		in: "state",
		what: "Where a file written whole is staged before it is renamed in (lib/internal/write-whole.ts).",
	},
	".pi-tree-taken": {
		in: "tree",
		what: "Where a taken tree's work is and how to cut it again, for a session parked in the folder a sweep made again there (tree-taken-file.ts).",
	},
} as const satisfies Readonly<
	Record<string, { readonly in: "state" | "tree"; readonly what: string }>
>;

/** A name of {@link WORK_NAMES} written in the work state folder. */
export type WorkStateName = {
	[Name in keyof typeof WORK_NAMES]: (typeof WORK_NAMES)[Name]["in"] extends "state"
		? Name
		: never;
}[keyof typeof WORK_NAMES];
