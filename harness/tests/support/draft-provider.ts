/**
 * A review provider for cases about a retiring quest's drafts: it
 * claims every link, reads each as an open draft one account wrote,
 * and keeps what it was told to close, so a case can say who spoke on
 * a draft and read back whether it was closed.
 */

import {
	type Change,
	type Message,
	registerReviewProvider,
} from "../../lib/core/review/index.ts";
import { signedInAs, stubProvider } from "./stub-provider.ts";

/** What a case says of the drafts its provider reads. */
export interface DraftsRead {
	/** The account signed in, which wrote every draft unless `over` says. */
	readonly writer: string;
	/** The accounts behind the reviews on each draft. */
	readonly reviews?: readonly string[];
	/** The accounts behind a comment on a line of each draft. */
	readonly threads?: readonly string[];
	/** The accounts behind the remarks on each draft. */
	readonly messages?: readonly string[];
	/** What each change reads as, in place of an open draft of the writer's. */
	readonly over?: Partial<Change>;
	/** The open changes whose base is each draft's head, by their links. */
	readonly stacked?: readonly string[];
	/** That no read of a change is ever answered. */
	readonly silent?: true;
}

/** A change the provider was told to close, and what was said on it. */
export interface DraftClosed {
	readonly url: string;
	readonly why: string | undefined;
}

/** A remark `id` left on a change. */
function remark(id: string): Message {
	return { id: `remark-by-${id}`, author: { id }, body: "A remark." };
}

/**
 * Register the provider, reading drafts as `read` says. Answers what
 * it is told to close, as it is told. The case clears the providers
 * when it ends.
 */
export function registerDraftProvider(read: DraftsRead): DraftClosed[] {
	const closed: DraftClosed[] = [];
	const never = async (): Promise<never> => {
		throw new Error("a retire only reads a draft and closes it");
	};
	registerReviewProvider(
		stubProvider({
			id: "drafts",
			priority: 100,
			claimReference: (input) => ({
				provider: "drafts",
				repo: { key: "acme/widgets" },
				id: input,
				label: input,
			}),
			facets: {
				changes: {
					fetch: (ref) =>
						read.silent
							? new Promise<Change>(() => {})
							: Promise.resolve({
									ref,
									title: "A draft of its own",
									body: "",
									state: "open",
									draft: true,
									author: { id: read.writer },
									base: "main",
									head: "topic",
									...read.over,
								}),
					diff: async () => "",
					list: async (repo, filter) =>
						filter.base !== "topic" || filter.state !== "open"
							? []
							: (read.stacked ?? []).map((url) => ({
									ref: { provider: "drafts", repo, id: url, label: url },
									title: "A change above it",
									body: "",
									state: "open" as const,
									draft: false,
									author: { id: read.writer },
									base: "topic",
									head: "above",
									url,
								})),
				},
				conversation: {
					...signedInAs(read.writer),
					reviews: async () =>
						(read.reviews ?? []).map((id) => ({
							id: `review-by-${id}`,
							author: { id },
							verdict: "comment" as const,
							body: "",
						})),
					threads: async () =>
						(read.threads ?? []).map((id) => ({
							id: `thread-by-${id}`,
							resolved: false,
							comments: [remark(id)],
						})),
					messages: async () => (read.messages ?? []).map(remark),
				},
				authoring: {
					propose: never,
					edit: never,
					merge: never,
					close: async (ref, why) => {
						closed.push({ url: ref.id, why });
					},
				},
			},
		}),
	);
	return closed;
}
