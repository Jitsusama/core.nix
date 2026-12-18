/**
 * `review_offer ready` and `unready`: moving a change between a draft
 * and ready, and what its size asks of its writer as it is put before
 * people.
 *
 * Apart from `offer.ts` because it changes with what a change's size
 * asks and how its why is said, not with what a call is checked for.
 */

import type {
	ExtensionAPI,
	ExtensionToolContext,
} from "@earendil-works/pi-coding-agent";
import type { BoundTarget } from "../../../lib/core/review/index.ts";
import { firstText } from "../../../lib/ui/tool-result.ts";
import { GLYPH } from "../render.ts";
import { refusalOf } from "./ask-place.ts";
import { readySize, whyKeptOn } from "./change-size.ts";
import { cautioned, confirmWrite, missingMethod } from "./offer-gates.ts";
import type { OfferParams } from "./offer-request.ts";
import { sayOn } from "./say.ts";
import {
	type Answer,
	declined,
	type hostedChange,
	refuse,
	say,
} from "./shared.ts";

/** An opening a why's writer gave it, which the remark is given anew. */
const OPENING_GIVEN = /^Size at [0-9a-f]{7,40}:\s*/;

/** What a ready or unready call is made on, and by what. */
export interface Readying {
	readonly bound: BoundTarget;
	readonly change: NonNullable<ReturnType<typeof hostedChange>>;
	readonly authoring: NonNullable<BoundTarget["provider"]["authoring"]>;
	readonly params: OfferParams;
	/** Whether the change is the person's own, so its why is theirs to say. */
	readonly own: boolean;
	/** What the gate must say beside the change, when anything. */
	readonly caution?: string;
}

/**
 * Move a change to ready, or back to a draft where the call says
 * `unready`.
 *
 * Its size is read as it is put before people, which is when it is
 * theirs to read, and before it is marked: a change whose other lines
 * outweigh its program says why first, on the change. The call gives
 * that why as `comment`, and it is said there as the remark at the
 * change's head, so a change over the measure is marked in one call:
 * its counts and its head are this tool's to fill in, where five
 * sessions in a day learned them from a refusal first. The why is its
 * writer's to say, so asked of the person's own alone: on another's,
 * marked on a line they typed, it would be a comment under a
 * colleague's change in their name. Its size is said either way.
 */
export async function setReady(
	pi: ExtensionAPI,
	ctx: ExtensionToolContext,
	{ bound, change, authoring, params, own, caution }: Readying,
): Promise<Answer> {
	const wanted = params.action === "unready";
	// Asked first, ahead of the why said on the change and the approval.
	const refused = await authoring.setDraftRefused?.(change, wanted);
	if (refused !== undefined) return refuse(refused);
	const sized = wanted
		? undefined
		: await readySize(() => bound.diffModel(), whyKeptOn(bound, change));
	const why = (params.comment ?? "").trim().replace(OPENING_GIVEN, "");
	let said = "";
	if (sized?.opens !== undefined && own) {
		if (why === "") {
			return refuse(`${change.label} isn't marked ready: ${sized.asks}`);
		}
		const unsaid = await whyUnsaid(pi, ctx, bound, `${sized.opens}${why}`);
		if (unsaid !== undefined) {
			return refuse(
				`${change.label} isn't marked ready: its why was not said on the change. ${unsaid}`,
			);
		}
		said = `\n   Its why is said on the change, as the remark that opens "${sized.opens}".`;
	} else if (sized !== undefined && why !== "") {
		said =
			"\n   No why is asked at this head, so comment was not said on the change.";
	}
	const decision = await confirmWrite(
		ctx,
		`Move ${change.label} to ${wanted ? "Draft" : "Ready"}`,
		cautioned(`${GLYPH.target} ${change.label}`, caution),
	);
	if (!decision.approved) return declined(decision, `Left as it was.${said}`);
	if (authoring.setDraft === undefined) {
		return refuse(
			missingMethod(bound.provider.id, "move a change between draft and ready"),
		);
	}
	await authoring.setDraft(change, wanted);
	return say(
		`${GLYPH.lands} ${change.label} is now ${wanted ? "a draft" : "ready for review"}.${sized === undefined ? "" : `\n   ${sized.line}`}${said}`,
	);
}

/**
 * Say a change's why on it as `remark`, down the road every remark
 * takes (`sayOn`) and so under a remark's own holds, since marking
 * ready is granted as an act that posts nothing. Answers what kept it
 * off the change, in that road's own words, its host's failure
 * among them, or nothing once it is there.
 */
async function whyUnsaid(
	pi: ExtensionAPI,
	ctx: ExtensionToolContext,
	bound: BoundTarget,
	remark: string,
): Promise<string | undefined> {
	let landed = 0;
	const answer = await sayOn(
		pi,
		bound,
		{ action: "comment", body: remark },
		ctx,
		(count) => {
			landed = count;
		},
	);
	return landed > 0 ? undefined : (refusalOf(answer) ?? firstText(answer));
}
