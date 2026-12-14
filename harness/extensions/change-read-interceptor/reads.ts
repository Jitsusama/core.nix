/**
 * Which of GitHub's changes a tool call reads the state of.
 *
 * A session waiting on CI or a merge by looking reads the same change
 * again and again. The commonest forms on GitHub are told here by the
 * command's own words, so the change is known without running
 * anything: `gh pr view` and `gh pr checks` with the repository
 * named, or the pull request given by its address. Another host's
 * forms are its own package's to tell, registered beside these
 * (`lib/change-reads`).
 *
 * Only a read of what a watch tells counts: a change's checks, its
 * state and its place in a merge queue. A `view` asked for its
 * comments, for the browser or for fields that hold none of those is
 * a session reading something else.
 *
 * A read is named as the node's receptors name its change:
 * `changes/github.com/OWNER/NAME/N`. One whose change can't be told
 * from its words, a number filled in by xargs or a repository taken
 * from the folder, is passed over rather than guessed at, and so are
 * digits the shell joins to more, as a branch's `12-mend`.
 */

import {
	type ChangeRead,
	type ChangeReadHost,
	ENDS_A_NUMBER,
	ENDS_A_WORD,
	readsChangeState,
	STARTS_A_PROGRAM,
} from "../../lib/change-reads/index.ts";
import { stripHeredocBodies, stripShellData } from "../../lib/shell/index.ts";

/** The rest of one command: up to what ends it. */
const REST = String.raw`[^;&|\n]*`;

/** One part of a repository's name on GitHub. */
const PART = "[A-Za-z0-9][A-Za-z0-9._-]{0,99}";

/** A unit of GitHub's: its groups the owner, the name and the number. */
const GITHUB_UNIT = new RegExp(
	String.raw`^changes/github\.com/(${PART})/(${PART})/([1-9]\d*)$`,
);

/** GitHub's pull request `number` in `owner`'s `name`. */
function github(owner: string, name: string, number: string): ChangeRead {
	return {
		unit: `changes/github.com/${owner}/${name}/${number}`,
		label: `${owner}/${name}#${number}`,
	};
}

/** `gh pr view N` or `checks N`, and the rest of its command. */
const GH_READ = new RegExp(
	String.raw`${STARTS_A_PROGRAM}gh\s+pr\s+(view|checks)\s+(\d+)${ENDS_A_NUMBER}(${REST})`,
	"g",
);

/** Each repository a `gh` command names. */
const GH_REPO = new RegExp(
	String.raw`(?:-R|--repo)[=\s]\s*(${PART})/(${PART})${ENDS_A_WORD}`,
	"g",
);

/** Each time a `gh` command names a repository, read or not. */
const GH_REPO_FLAG = /(?:^|\s)(?:-R|--repo)(?=[=\s]|$)/g;

/** The host `gh` is told by its environment, wherever it is set. */
const GH_HOST_SET = /\bGH_HOST=([^\s;&|)`]*)/g;

/** The one host whose pull requests these forms name. */
const GITHUB_HOST = "github.com";

/**
 * The repository the `rest` of a `gh` command names: none where it
 * names two that differ, or one this can't read, since gh takes the
 * last and this won't guess.
 */
function repositoryIn(rest: string): [owner: string, name: string] | undefined {
	const named = [...rest.matchAll(GH_REPO)].map(
		([, owner = "", name = ""]) => [owner, name] as [string, string],
	);
	const [first] = named;
	if (first === undefined) return undefined;
	if ([...rest.matchAll(GH_REPO_FLAG)].length !== named.length)
		return undefined;
	return named.every(([owner, name]) => owner === first[0] && name === first[1])
		? first
		: undefined;
}

/** `gh pr view` or `checks` of a pull request by its address. */
const GH_ADDRESS = new RegExp(
	String.raw`${STARTS_A_PROGRAM}gh\s+pr\s+(view|checks)\s+https://github\.com/(${PART})/(${PART})/pull/(\d+)(?:(?=[/?#])|${ENDS_A_WORD})(${REST})`,
	"g",
);

/** The changes a bash command reads, by its own words. */
function inBash(command: string): ChangeRead[] {
	const text = stripShellData(stripHeredocBodies(command));
	const reads: ChangeRead[] = [];
	// A command that sets gh's host to another, or to one this can't
	// read, reads no pull request of GitHub's by its number.
	const elsewhere = [...text.matchAll(GH_HOST_SET)].some(
		([, host]) => host !== GITHUB_HOST,
	);
	for (const [, verb = "", number = "", rest = ""] of text.matchAll(GH_READ)) {
		if (elsewhere || !readsChangeState(verb, rest)) continue;
		const [owner, name] = repositoryIn(rest) ?? [];
		if (owner !== undefined && name !== undefined) {
			reads.push(github(owner, name, number));
		}
	}
	for (const [
		,
		verb = "",
		owner = "",
		name = "",
		number = "",
		rest = "",
	] of text.matchAll(GH_ADDRESS)) {
		if (readsChangeState(verb, rest)) reads.push(github(owner, name, number));
	}
	return reads;
}

/** GitHub's forms, which the reader asks whatever else registers. */
export const GITHUB_READS: ChangeReadHost = {
	id: "github",
	reads: (tool, input) =>
		tool === "bash" && typeof input.command === "string"
			? inBash(input.command)
			: [],
	readOf(unit) {
		const [, owner, name, pull] = GITHUB_UNIT.exec(unit) ?? [];
		return owner !== undefined && name !== undefined && pull !== undefined
			? github(owner, name, pull)
			: undefined;
	},
};
