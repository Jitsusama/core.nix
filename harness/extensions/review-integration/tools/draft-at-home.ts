/**
 * A `review_draft` publish on a change whose host refuses this
 * machine: the review is sent to the person's own machine, which
 * posts it (lib/core/review/posting/home/asked.ts says the road).
 *
 * A machine made for the work has an address its repositories' owner
 * does not list, so the host answers it nothing of the change: not
 * its author, its head or its diff. The draft is still whole here,
 * so the plan is compiled without the diff, as one review of line
 * remarks, and whether it is posted is judged at the person's own
 * machine, which reads the change with their sign-in. Since nothing
 * here can read the head the review is of, the call names it.
 *
 * That machine is not always there to take a review, so a publish
 * keeps it first and, where the first round of asking began nothing
 * there, leaves it kept with a job that asks on (`../kept-home.ts`).
 */

import type { BoundTarget } from "../../../lib/core/review/index.ts";
import {
	draftOf,
	type PostsHome,
	postedFromHome,
} from "../../../lib/core/review/posting/home/asked.ts";
import type { HomePosted } from "../../../lib/core/review/posting/home/wire.ts";
import {
	GITHUB_PROVIDER_ID,
	ownerRepoFromKey,
} from "../../../lib/core/review/providers/github/claims.ts";
import { postsHome, type Sent } from "../kept-home.ts";
import { hostedChange } from "./shared.ts";

/** A commit's whole name, as the person's own machine holds a head to. */
const WHOLE_COMMIT = /^[0-9a-f]{40}$/;

/** What a plan of such a review says after it, of how it would go. */
export const GOES_HOME =
	"The change's host refuses this machine by its address, so nothing of the change was read here: no line was checked against its diff. On publish the review is sent to the person's own machine, which posts it with their sign-in where the change's author is on the list kept there, or the person arranged it; a remark whose line is not in the diff goes into the summary there. Publish with head set to the whole name of the commit the review read. Where that machine does not take it at once the review is kept and asked of it again until it posts or is refused for cause, and this session is told as it ends. Only the review goes so: a reply, a resolution or a reaction in the draft asks the host from here and is refused.";

/** A change on a host that refuses this machine, bound to go home. */
export interface BoundHome {
	/** The target whose review is sent to the person's own machine. */
	readonly bound: BoundTarget;
	/** The change's page. */
	readonly page: string;
	/** What that machine posted, once it has. */
	posted(): HomePosted | undefined;
	/** The review as it is kept, where that machine took none of it yet. */
	kept(): Kept | undefined;
}

/** A review kept for the person's own machine, not yet posted. */
export type Kept = Extract<Sent, { kept: unknown }>;

/**
 * How a review is sent by one round of asking, `posts`: kept first,
 * and left with a job where that round began nothing
 * (`../kept-home.ts`).
 */
export type Keeps = (
	posts: PostsHome,
) => (
	page: string,
	change: string,
	draft: ReturnType<typeof draftOf>,
	signal?: AbortSignal,
) => Promise<Sent>;

/** The page of the pull `bound` is, where its host is one this road knows. */
export function pageOf(bound: BoundTarget): string | undefined {
	const change = hostedChange(bound);
	if (change === undefined || change.provider !== GITHUB_PROVIDER_ID) {
		return undefined;
	}
	const owned = ownerRepoFromKey(change.repo.key);
	return owned === null || !/^[1-9]\d*$/.test(change.id)
		? undefined
		: `https://github.com/${owned.owner}/${owned.repo}/pull/${change.id}`;
}

/**
 * `bound`, a change whose host refuses this machine, as a target
 * whose review goes to the person's own machine as one read at the
 * commit `head`; or why it can't, in words for the session. A plan
 * needs no head, since it sends nothing. With `keeps`, the review is
 * kept before it is asked and may end the call kept and not posted.
 */
export function boundHome(
	bound: BoundTarget,
	head: string | undefined,
	sends: boolean,
	signal: AbortSignal | undefined,
	env: NodeJS.ProcessEnv = process.env,
	asks: (env: NodeJS.ProcessEnv) => PostsHome = postsHome,
	keeps?: Keeps,
): BoundHome | { readonly refusal: string } {
	const page = pageOf(bound);
	if (page === undefined) {
		return {
			refusal:
				"The change's host refuses this machine by its address, and the person's own machine posts a review for another machine only on a pull request by its page, which this target has none of here. Nothing was sent. Render the review (review_draft render) and send it, with its verdict, to the person's steward (mesh_send to: person), which posts it from a machine the host answers.",
		};
	}
	if (sends && (head === undefined || !WHOLE_COMMIT.test(head))) {
		return {
			refusal: `The host of ${page} refuses this machine by its address, so the review is posted from the person's own machine, which posts it only while the change still stands at the commit the review read. Nothing was sent. Publish again with head set to that commit's whole name, all forty letters, as the road that read the change here gave it.`,
		};
	}
	let landed: HomePosted | undefined;
	let waiting: Kept | undefined;
	const send = asks(env);
	const label = hostedChange(bound)?.label ?? page;
	return {
		page,
		posted: () => landed,
		kept: () => waiting,
		bound: postedFromHome(bound, async (review) => {
			const draft = draftOf(review, head ?? "");
			if (keeps === undefined) {
				landed = await send(page, draft, signal);
			} else {
				const sent = await keeps(send)(page, label, draft, signal);
				if ("kept" in sent) {
					// It left the draft as a review that landed does, and is
					// said as kept, never as posted (`draft-publish.ts`).
					waiting = sent;
					return {};
				}
				landed = sent.posted;
			}
			return landed.url === undefined ? {} : { url: landed.url };
		}),
	};
}
