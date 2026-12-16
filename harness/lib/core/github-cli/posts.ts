/**
 * The comments and reviews a bash command would post on a pull
 * request with `gh`, past the review tools. Nothing is read yet: the
 * cases that want it stand first.
 */

/** A comment or a review one `gh` command would post. */
export interface ShellPost {
	readonly kind: "comment" | "review";
	/** The change as the command names it. */
	readonly change?: string;
	/** The repository `--repo` names, as the command wrote it. */
	readonly repo?: string;
	/** Where in the command it starts. */
	readonly at: number;
}

/** What a command would post, and how many of its commands were read for it. */
export interface ShellPosts {
	readonly posts: readonly ShellPost[];
	readonly read: number;
}

/** Whether `command` says `gh pr comment` or `gh pr review` anywhere. */
export function mayPostByGh(_command: string): boolean {
	return false;
}

/** The comments and reviews `command` would post with `gh`. */
export function postsByGh(
	_command: string,
	_env: { readonly GH_HOST?: string | undefined } = process.env,
): ShellPosts {
	return { posts: [], read: 0 };
}
