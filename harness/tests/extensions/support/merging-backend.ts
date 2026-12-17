/**
 * What the cases of a merge share: one open change of the session's
 * own person, and a backend that does nothing but fetch it and merge
 * it, ending each merge as the case says.
 */

import type {
	Change,
	CommitStatus,
	ReviewProvider,
} from "../../../lib/core/review/index.ts";
import {
	MERGES_ONLY,
	signedInAs,
	stubProvider,
	unused,
} from "../../support/stub-provider.ts";

/** The repo the change is of, as its backend keys it. */
const KEY = "delta:quay/world";

/** How a stubbed merge ends: merged, taken by a queue, or refused in the host's words. */
export type MergeEnding = "merged" | "enqueued" | { readonly refused: string };

/** quay/world#438, open and ready, standing at `headCommit` and bound for main. */
export function panelChange(headCommit: string, body = ""): Change {
	return {
		ref: {
			provider: "delta",
			repo: { key: KEY },
			id: "438",
			label: "quay/world#438",
		},
		title: "Make a Panel Cover What It Is Drawn Over",
		body,
		state: "open",
		draft: false,
		author: { id: "Jitsusama" },
		base: "main",
		head: "jitsusama/validate-pr-arc",
		headCommit,
		url: "https://example.invalid/438",
	};
}

/**
 * A backend of quay/world whose every change reads as `change` and
 * whose merge ends as `ending` says. `merges` keeps what each merge
 * that went through was asked with, its trailer left out, and `edits`
 * what each edit of the change was asked with. Given `statuses`, it
 * answers for a commit's statuses as that says; given none, it is a
 * host that reads no commit's statuses.
 */
export function mergingBackend(
	change: Change,
	ending: MergeEnding,
	statuses?: (commit: string) => Promise<CommitStatus[]>,
): { provider: ReviewProvider; merges: unknown[]; edits: unknown[] } {
	const merges: unknown[] = [];
	const edits: unknown[] = [];
	const provider = stubProvider({
		id: "delta",
		priority: 50,
		claimRepo: () => ({ key: KEY }),
		claimReference: (input) => ({
			provider: "delta",
			repo: { key: KEY },
			id: input,
			label: `quay/world#${input}`,
		}),
		capabilities: { authoring: MERGES_ONLY },
		facets: {
			conversation: signedInAs("Jitsusama"),
			changes: {
				fetch: async () => change,
				diff: unused("diff a change"),
				...(statuses === undefined
					? {}
					: {
							statuses: (_ref: unknown, commit: string) => statuses(commit),
						}),
			},
			authoring: {
				propose: unused("propose a change"),
				edit: async (_change: unknown, edit: unknown) => {
					edits.push(edit);
					return change;
				},
				close: unused("close a change"),
				merge: async (
					_change: unknown,
					{ trailer: _trailer, ...request }: { trailer?: string },
				) => {
					if (typeof ending === "object") throw new Error(ending.refused);
					merges.push(request);
					return ending === "merged"
						? { kind: "merged" as const, commit: "deadbeefcafe" }
						: { kind: "enqueued" as const };
				},
			},
		},
	});
	return { provider, merges, edits };
}
