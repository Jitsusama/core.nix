/**
 * The live sessions on a quest beside one, on any machine, for the
 * overlap a session is told of (overlap.ts).
 *
 * Only a session known to be there counts: one the machine or its node
 * says runs. One that can't be told, as past a link that is down, and
 * one at rest are left out, since a stale record named as a live peer
 * teaches a reader to pass over the telling, and a session at rest can
 * say nothing until it wakes. Whether a process runs is asked only
 * when some presence names the quest, which for most sessions none
 * does.
 */

import { answeringTo } from "./address.ts";
import { census, livenessOf } from "./liveness.ts";
import { type AskNode, askNode } from "./node.ts";
import type { OnQuest } from "./overlap.ts";
import type { Presence } from "./presence.ts";

/** How the machine is asked who is there, which a test stands in for. */
export interface LivenessAsked {
	census(everyone: readonly Presence[]): Promise<{
		readonly present: readonly Presence[];
	}>;
	liveness(one: Presence): Promise<string>;
}

/** The machine and its node, the node asked once however many it judges. */
function asMachineSays(): LivenessAsked {
	let answer: ReturnType<AskNode> | undefined;
	const node: AskNode = () => {
		answer ??= askNode();
		return answer;
	};
	return {
		census: (everyone) => census(everyone, undefined, node),
		liveness: (one) => livenessOf(one, undefined, node),
	};
}

/**
 * The sessions on `self`'s quest that are surely live and not at rest,
 * among `everyone`'s presences, by the address each signs with.
 */
export async function othersOnQuest(
	self: { readonly session: string; readonly quest: string },
	everyone: readonly Presence[],
	asked: LivenessAsked = asMachineSays(),
): Promise<OnQuest[]> {
	const named = (one: Presence) =>
		one.session !== self.session &&
		one.quest === self.quest &&
		one.ended === undefined &&
		one.state !== "parked";
	if (!everyone.some(named)) return [];
	const { present } = await asked.census(
		everyone.map((one) => ({
			...one,
			addresses: answeringTo(one, everyone),
		})),
	);
	const sure: OnQuest[] = [];
	for (const one of present) {
		if (!named(one) || one.addresses.length === 0) continue;
		if ((await asked.liveness(one)) !== "present") continue;
		sure.push({
			session: one.session,
			addresses: one.addresses,
			...(one.machine !== undefined ? { machine: one.machine } : {}),
		});
	}
	return sure.sort((one, other) =>
		(one.addresses[0] ?? "").localeCompare(other.addresses[0] ?? ""),
	);
}
