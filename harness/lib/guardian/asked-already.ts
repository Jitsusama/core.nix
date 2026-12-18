/**
 * One act, one ask: an act asked again while its first asking stands
 * is refused, and the person is asked nothing new.
 *
 * A script's call met an approval panel and the script moved to the
 * background as a job. Its session took the job for hung, stopped it
 * and made the same call again, and the person was asked a second
 * time for the one thing. A session that makes the call again
 * without the stop would leave two panels up for one act, and two
 * rows on the person's list.
 *
 * The act is the sum of its guard, title and body, as a hold taken
 * while the person is away already sums it
 * (lib/internal/away/state.ts): a byte's difference is another act,
 * and is asked. A gate that hands over no body, as one that names no
 * guard does, sums no act and each of its calls asks: a title alone
 * tells no act from another, and two reactions to two messages of
 * one conversation read the same by theirs.
 *
 * The second caller is refused at once and shares nothing with the
 * first: the person's yes runs the act once, in the call that asked
 * first. The refusal says where that asking stands, by its job where
 * its call has moved to the background, and to wait for it or stop
 * it. A call that asks its own act a second time is told that, and
 * not to wait for itself.
 */

import type { CallAsks } from "../core/exec/call-asks.ts";
import { fingerprintOf } from "../internal/away/state.ts";
import type { Stood } from "../ui/panel/panel-standing.ts";
import { reportGuard } from "./report.ts";

/** What a gate asks a yes for, as its guard hands it over. */
interface Act {
	readonly guard?: string;
	readonly title: string;
	/** What the panel shows, as markdown. */
	readonly body?: () => string;
}

/**
 * The sum an act is known by among its session's standing panels, or
 * nothing for a gate that names no guard or hands over no body.
 */
export function actOf(asking: Act): string | undefined {
	if (asking.guard === undefined || asking.body === undefined) return undefined;
	return fingerprintOf(asking.guard, asking.title, asking.body());
}

/** The panel among `standing` that asks a yes for `act` already. */
export function askedAlready(
	standing: readonly Stood[],
	act: string | undefined,
): Stood | undefined {
	if (act === undefined) return undefined;
	return standing.find((one) => one.act === act);
}

/**
 * Why a call is refused whose act `first` already asks the person,
 * with the one report that it was: counted as a refusal of its
 * guard's and drawn nowhere, since nothing new was asked. `said` is
 * its title as a refusal says one, and `asker` the note of the call
 * refused, where it runs in one that may move.
 */
export function refusedAsAsked(
	asking: Act,
	said: string,
	first: Stood,
	asker: CallAsks | undefined,
): string {
	const own = asker !== undefined && asker === first.under;
	const reason = stillStands(asking, said, first, own);
	reportGuard({
		guard: asking.guard ?? "",
		kind: "refused",
		title: asking.title,
		body: reason,
	});
	return reason;
}

/**
 * What the model is told when its call's act is asked already, by
 * another call or, where `own`, earlier by the refused call itself.
 */
function stillStands(
	asking: Act,
	said: string,
	first: Stood,
	own: boolean,
): string {
	const job = first.under?.job;
	const opening = `Not asked again (${said}): the ${asking.guard} guard's first asking of this same act still stands unanswered`;
	const nothing = "so the person was asked nothing new and nothing was sent";
	if (own) {
		const where =
			job === undefined
				? "in this same call"
				: `by this same ${job.noun} ${job.id}`;
		return [
			`${opening}, asked earlier ${where}, ${nothing}.`,
			"Their yes runs the act once, in the asking made first.",
			"This second asking ran nothing: where the act is wanted twice, make the second once the first has answered.",
		].join(" ");
	}
	if (job === undefined) {
		return [
			`${opening}, under a call of this session that has not answered yet, ${nothing}.`,
			"Their yes runs the act once, in the call that asked first.",
			`Wait for that call's answer, or take its asking back with the away tool (withdraw: ${said}) where the act is no longer wanted, and make the call again only then.`,
		].join(" ");
	}
	return [
		`${opening}, under ${job.noun} ${job.id}, ${nothing}.`,
		`Their yes runs the act once, in ${job.id}.`,
		`Wait for ${job.id}'s result, which arrives as a message of its own, or stop ${job.id} with the jobs tool where the act is no longer wanted, and make the call again only then.`,
	].join(" ");
}
