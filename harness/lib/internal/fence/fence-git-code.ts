/**
 * A git folder's entries by what they are to the fence: those that make
 * git run code, which it keeps read-only, those a commit writes, which
 * it binds back writable in a repository it keeps whole, and those of a
 * worktree's own git folder that send git elsewhere.
 */

/**
 * What in a git folder makes git run code, read-only: its settings, a
 * worktree's own, its hooks and `info` (attributes naming filters).
 * Objects, refs and the index stay writable, so commits still work.
 */
export const GIT_CODE = ["config", "config.worktree", "hooks", "info"] as const;

/**
 * What a commit in a worktree writes in its repository's git folder,
 * bound back writable in a repository home the fence keeps read-only:
 * the rest of the folder stays read-only, so no command can add a
 * `commondir` that sends git to settings elsewhere, or a submodule's
 * git folder under `modules`.
 */
export const GIT_WRITTEN = [
	"objects",
	"refs",
	// Where a repository keeps its refs as tables, a commit writes them
	// here rather than in `refs`.
	"reftable",
	"logs",
	"lfs",
	"rr-cache",
] as const;

/**
 * What in a worktree's own git folder, under its repository's
 * `worktrees`, sends git to another folder or holds settings of the
 * tree's own: where its repository is, where its tree is, and what git
 * reads beside the repository's settings once those turn it on.
 */
export const WORKTREE_LINKS = [
	"commondir",
	"gitdir",
	"config.worktree",
] as const;
