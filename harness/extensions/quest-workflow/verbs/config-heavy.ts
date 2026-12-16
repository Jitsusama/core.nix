/**
 * The heavy work `quest config` says the machine's config tells: its
 * heavy builders and heavy checkouts
 * (`lib/internal/workplace/heavy.ts`), so the person who set them can
 * see they took. A key the config doesn't tell, or tried to and can't
 * be read, says so, with what the queue reads in its place
 * (`lib/internal/priority/told-workplace.ts`), rather than pass for
 * one told.
 */

import { heavyOf } from "../../../lib/internal/priority/told-workplace.ts";
import {
	type Heavy,
	type HeavyBuilder,
	type HeavyCheckout,
	type HeavyKey,
	type SettledHeavy,
	whyNoHeavy,
} from "../../../lib/internal/workplace/heavy.ts";

/** One builder as a line names it: its program and what its verbs do. */
function builderSaid(builder: HeavyBuilder): string {
	const { program, builds, tests, environments, evaluates } = builder;
	const does = [
		builds?.length ? `builds ${builds.join(", ")}` : undefined,
		tests?.length ? `tests ${tests.join(", ")}` : undefined,
		environments?.length
			? `environments ${environments.join(", ")}`
			: undefined,
		evaluates
			? `evaluates ${evaluates.verb} of a target ending ${evaluates.target}`
			: undefined,
	].filter((one) => one !== undefined);
	return `${program} (${does.join("; ")})`;
}

/** One checkout as a line names it: its folder and what it tells of it. */
function checkoutSaid(checkout: HeavyCheckout): string {
	const { home, git, roots, apart } = checkout;
	const has = [
		git === undefined ? undefined : `git ${git}`,
		roots?.length ? `roots ${roots.join(", ")}` : undefined,
		apart === undefined ? undefined : `apart ${apart}`,
	].filter((one) => one !== undefined);
	return has.length === 0 ? `~/${home}` : `~/${home} (${has.join("; ")})`;
}

/** One key's line: what is told, or why none is and what is read instead. */
function keySaid<One>(
	label: string,
	key: HeavyKey,
	settled: SettledHeavy,
	told: readonly One[] | undefined,
	read: readonly One[],
	said: (one: One) => string,
): string {
	const listed = (list: readonly One[]) => list.map(said).join(", ");
	if (told !== undefined) {
		return told.length > 0
			? `${label}: ${listed(told)}`
			: `${label}: none, as told`;
	}
	const how = settled.unread?.[key];
	const none =
		how === undefined
			? `${label}: none told`
			: `${label}: none read, since ${whyNoHeavy(how, key)}`;
	return read.length > 0
		? `${none}, so read as the queue knew them before a config told any: ${listed(read)}`
		: none;
}

/**
 * The heavy builders and checkouts as `settled` tells them, a line
 * each. `read` is what the queue reads where a key isn't told.
 */
export function heavySaid(
	settled: SettledHeavy,
	read: Required<Heavy> = heavyOf(settled),
): string[] {
	return [
		keySaid(
			"Heavy builders",
			"heavyBuilders",
			settled,
			settled.heavyBuilders,
			read.heavyBuilders,
			builderSaid,
		),
		keySaid(
			"Heavy checkouts",
			"heavyCheckouts",
			settled,
			settled.heavyCheckouts,
			read.heavyCheckouts,
			checkoutSaid,
		),
	];
}
