/**
 * The words a close held for the person's word says of why the hypha
 * is read as theirs.
 *
 * They sit beside the seal (`../verbs/seal-asked.ts`) and not in it:
 * that file reads who a hypha is whose and holds its close, and is
 * kept under the length a file may reach without saying why.
 */

/**
 * Why a hypha is held as the person's: how the refusal that holds
 * `named` opens, and what its row says after its own «since».
 */
export const HELD_AS_THEIRS = {
	asked: {
		opens: (named: string) => `The person asked for ${named}`,
		since: "you asked for this hypha",
	},
	start: {
		opens: (named: string) =>
			`The person may have asked for ${named}: its record names no asker, and this session's node names no cell as the one that asked its start`,
		since: "you may have asked for it",
	},
	unread: {
		opens: (named: string) =>
			`The person may have written in a session of ${named}: one of its sessions has no log this machine can read`,
		since: "you may have written in one of its sessions",
	},
	wrote: {
		opens: (named: string) => `The person wrote in the session of ${named}`,
		since: "you wrote in its session",
	},
} as const;
