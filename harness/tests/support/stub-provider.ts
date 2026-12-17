import type {
	Actor,
	AuthoringCapabilities,
	Capabilities,
	Change,
	ChangeRef,
	ChangesFacet,
	ConversationFacet,
	Message,
	RepoLocator,
	RepoProbe,
	ReviewProvider,
} from "../../lib/core/review/index.ts";
import { registerReviewProvider } from "../../lib/core/review/index.ts";

/** Overrides a test cares about; the rest is inert. */
export interface StubOptions {
	id: string;
	priority: number;
	/** Recognize a reference, or claim nothing by default. */
	claimReference?: (input: string, repo?: RepoLocator) => ChangeRef | null;
	/** Recognize a repo, or claim nothing by default. */
	claimRepo?: (probe: RepoProbe) => RepoLocator | null;
	capabilities?: Capabilities;
	facets?: Partial<
		Pick<ReviewProvider, "changes" | "stacking" | "conversation" | "authoring">
	>;
}

/**
 * A provider that claims nothing and does nothing unless a
 * test says otherwise. Tests of resolution care only about
 * claiming, so everything else stays absent rather than
 * being stubbed into existence.
 */
export function stubProvider(options: StubOptions): ReviewProvider {
	return {
		id: options.id,
		priority: options.priority,
		claimReference: options.claimReference ?? (() => null),
		claimRepo: options.claimRepo ?? (() => null),
		capabilities: () => options.capabilities ?? {},
		...options.facets,
	};
}

/** Who a stub host says is signed in. */
export const SIGNED_IN: Actor = { id: "joel" };

/**
 * Changes read back as the signed-in person's own. A session posts on
 * another's change only where its author is on the person's list, so a
 * stub host whose test posts, and is about something else, says the
 * change is theirs: these, and `viewer: async () => SIGNED_IN` on its
 * conversation.
 */
export const ownChanges: ChangesFacet = {
	fetch: async (ref) => ({
		ref,
		title: "A change of their own",
		body: "",
		state: "open",
		draft: false,
		author: SIGNED_IN,
		base: "main",
		head: "topic",
	}),
	diff: async () => "",
};

/**
 * A conversation that says only who is signed in. `review_offer` acts
 * on a hosted change only where it is the signed-in person's own, so a
 * stub host whose test acts on one, and is about something else, says
 * with this that its change's author is who is signed in.
 */
export function signedInAs(id: string): ConversationFacet {
	const unused = async (): Promise<never> => {
		throw new Error("this stub's conversation says only who is signed in");
	};
	return {
		reviews: unused,
		threads: unused,
		messages: unused,
		postReview: unused,
		reply: unused,
		resolve: unused,
		comment: unused,
		viewer: async () => ({ id }),
	};
}

/** What a host that merges a change, and does nothing else to one, says it can do. */
export const MERGES_ONLY: AuthoringCapabilities = {
	propose: false,
	proposeStack: false,
	reviewersAt: "never",
	retarget: "never",
	setDraft: false,
	close: false,
	reopen: false,
	merge: true,
	labels: false,
	assignees: false,
	identifies: "login",
	rerunChecks: false,
	refusesWhileEnqueued: false,
};

/** A provider's method a test never reaches, which says so where it is asked. */
export const unused = (method: string) => async (): Promise<never> => {
	throw new Error(`this test never asks a provider to ${method}`);
};

/** A provider that claims any reference for one repo. */
export function claimingProvider(
	id: string,
	priority: number,
	repo: RepoLocator,
): ReviewProvider {
	return stubProvider({
		id,
		priority,
		claimReference: (input) => ({
			provider: id,
			repo,
			id: input,
			label: `${repo.key}#${input}`,
		}),
		claimRepo: () => repo,
	});
}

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
 * Register a provider for cases about a retiring quest's drafts: it
 * claims every link, reads each as an open draft one account wrote,
 * as `read` says, and answers what it is told to close, as it is
 * told, so a case can say who spoke on a draft and read back whether
 * it was closed. The case clears the providers when it ends.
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
