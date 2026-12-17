/**
 * A stand-in for GitHub as `gh api graphql` reaches it, answering the
 * one query that asks how a quest's own pull requests stand
 * (lib/mesh/looks/own-landed.ts): what a test of anything that asks
 * that host hands over in `gh`'s place.
 */

/** How a pull request stands, as GitHub says it. */
export type PullState = "OPEN" | "MERGED" | "CLOSED";

/** When every pull request the stand-in knows as merged did so. */
export const PULLS_MERGED_AT = "2026-12-08T11:30:00Z";

/** What one query asked: the name each pull request was asked under. */
export function pullsAskedIn(
	query: string,
): { name: string; number: number }[] {
	const asked =
		/(p\d+): repository\([^)]*\) \{[^(]*pullRequest\(number: (\d+)\)/g;
	return [...query.matchAll(asked)].map(([, name = "", number = ""]) => ({
		name,
		number: Number(number),
	}));
}

/**
 * GitHub's answer to a query: each pull request asked of answered
 * under the name it was asked under, as `pulls` say by number, and
 * one GitHub doesn't know answered with nothing and an error, as gh
 * does, exiting 1.
 */
export function pullsAnswer(
	query: string,
	pulls: Readonly<Record<number, PullState>>,
) {
	const data: Record<string, unknown> = {};
	const errors: unknown[] = [];
	for (const { name, number } of pullsAskedIn(query)) {
		const state = pulls[number];
		if (state === undefined) {
			data[name] = { defaultBranchRef: { name: "main" }, pullRequest: null };
			errors.push({
				path: [name, "pullRequest"],
				message: `Could not resolve to a PullRequest with the number of ${number}.`,
			});
			continue;
		}
		data[name] = {
			defaultBranchRef: { name: "main" },
			pullRequest: {
				state,
				baseRefName: "main",
				headRefName: `someone/change-${number}`,
				...(state === "MERGED" ? { mergedAt: PULLS_MERGED_AT } : {}),
			},
		};
	}
	return {
		code: errors.length > 0 ? 1 : 0,
		stdout: JSON.stringify({
			data,
			...(errors.length > 0 ? { errors } : {}),
		}),
		stderr: errors.length > 0 ? "gh: Could not resolve to a PullRequest" : "",
		killed: false,
	};
}

/**
 * GitHub knowing the pull requests `pulls` name, by number, and no
 * other: `run` answers as `gh` does, and `asked` keeps each call's
 * arguments as one line.
 */
export function pullsHost(pulls: Readonly<Record<number, PullState>>) {
	const asked: string[] = [];
	const run = async (args: readonly string[]) => {
		asked.push(args.join(" "));
		const query = args.find((one) => one.startsWith("query=")) ?? "";
		return pullsAnswer(query, pulls);
	};
	return { asked, run };
}
