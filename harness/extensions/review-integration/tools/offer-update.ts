/**
 * `review_offer update`: a pull's branch brought up from its base, as
 * the host's own update does.
 *
 * No tool here did it, so a session ran the host's CLI in its shell,
 * and on a machine the host refuses by its address that was refused
 * and the person's steward did it by hand. The one judge is
 * `lib/core/review/posting/home/update.ts`: the host says the pull is
 * open and its author is the account signed in, or the host is asked
 * for nothing. It runs on this machine first. Where the host refuses
 * this machine, the machine that made it is asked for the act
 * `pull-update` and runs the same judge there; a strict session asks
 * no act, and is told so.
 */

import type {
	ExtensionAPI,
	ExtensionToolContext,
} from "@earendil-works/pi-coding-agent";
import { saidMachineRefused } from "../../../lib/core/exec/machine-refused.ts";
import type { BoundTarget } from "../../../lib/core/review/index.ts";
import {
	HomeActRefused,
	strictRefusal,
} from "../../../lib/core/review/posting/home/acted.ts";
import {
	type Updated,
	updateAtHome,
	updateOf,
	updatingHome,
} from "../../../lib/core/review/posting/home/update.ts";
import {
	recordedIn,
	writtenForMachinesFile,
} from "../../../lib/core/review/posting/posted.ts";
import { sessionCwd } from "../../../lib/core/session/index.ts";
import type { HomeRoad } from "../../../lib/core/web/at-home.ts";
import { SANDBOX_VARIABLE } from "../../../lib/internal/sandbox/sandbox.ts";
import { homeRoad } from "../../../lib/internal/web/home.ts";
import { HOST_WRITES } from "../engine.ts";
import { GLYPH } from "../render.ts";
import { pageOf } from "./draft-at-home.ts";
import { confirmWrite } from "./offer-gates.ts";
import type { Answer } from "./shared.ts";
import {
	boundFor,
	declined,
	hostedChange,
	refuse,
	refuseFailure,
	say,
} from "./shared.ts";

/** What a call names: the change, or the checkout it is attached in. */
export interface UpdateParams {
	readonly change?: string;
	readonly repo?: string;
}

/** What the answer says of a branch the host was asked to bring up. */
function updatedSaid(label: string, updated: Updated, home?: string): string {
	const from =
		home === undefined
			? ""
			: `, asked from the person's own machine (${home}), since the host refuses this one`;
	return updated.upToDate
		? `${GLYPH.lands} ${label}'s branch holds its base already${from}. Nothing was changed.`
		: `${GLYPH.lands} ${label}'s branch is being brought up from its base by the host${from}. It stood at ${updated.was}; its new head is the host's to say, and no checkout here holds it until it is fetched.`;
}

/** The branch brought up from the person's own machine, or why not. */
async function fromHome(
	page: string,
	label: string,
	env: NodeJS.ProcessEnv,
	road: HomeRoad,
	signal: AbortSignal | undefined,
): Promise<Answer> {
	try {
		if (env[SANDBOX_VARIABLE]?.trim() === "strict") {
			throw strictRefusal(updateOf(page));
		}
		const { home, ...updated } = await updatingHome(road, page, signal);
		return say(updatedSaid(label, updated, home));
	} catch (error) {
		if (error instanceof HomeActRefused) return refuse(error.message);
		throw error;
	}
}

/** Do what a `review_offer update` call asks. */
export async function runUpdate(
	pi: ExtensionAPI,
	params: UpdateParams,
	ctx: ExtensionToolContext,
	signal?: AbortSignal,
	env: NodeJS.ProcessEnv = process.env,
	road: HomeRoad = homeRoad(env),
): Promise<Answer> {
	let bound: BoundTarget | undefined;
	try {
		bound = await boundFor(pi, params, sessionCwd(ctx));
		const change = hostedChange(bound);
		const page = pageOf(bound);
		if (change === undefined || page === undefined) {
			return refuse(
				"A branch is brought up from its base on a pull request, by its page, and this target has none. Name the change, by its page or as owner/repository#number.",
			);
		}
		const decision = await confirmWrite(
			ctx,
			`Bring the Branch of ${change.label} Up From Its Base`,
			`${GLYPH.target} ${change.label}\n\nThe host merges the base into the pull's branch, where it says the pull is open and the account signed in wrote it.`,
		);
		if (!decision.approved) return declined(decision, "Left as it was.");
		// The ask is a write to the pull's repository, so it runs in a
		// checkout of it, as the provider's writes do.
		const exec = await HOST_WRITES.execFor(change.repo);
		const here = await updateAtHome(
			{ exec, record: recordedIn(writtenForMachinesFile()) },
			["--host", new URL(page).hostname, page],
		);
		if ("out" in here) return say(updatedSaid(change.label, here.updated));
		return saidMachineRefused(here.why)
			? fromHome(page, change.label, env, road, signal)
			: refuse(
					`The branch of ${change.label} was not brought up: ${here.why}. Nothing was changed.`,
				);
	} catch (error) {
		return refuseFailure(error, bound);
	}
}
