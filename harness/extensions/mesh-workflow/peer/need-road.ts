/**
 * This peer's road for a need the harness itself puts to the mesh
 * (lib/mesh/need-road.ts): the road mesh_send's `need` takes, with no
 * model's call between.
 *
 * It goes as a finding to the one live cell that works on what it is
 * about. A finding owes its sender no answer, which fits a line the
 * person typed: the session it was typed to waits on nothing, and the
 * cell that takes it has to act. The message says it bears a typed
 * line, so a node can judge whether it may leave its machine, and so
 * the cell it is put to takes a turn for it once the mesh settles where
 * it is idle, reads it before its next step mid-run and is woken for it
 * where it parked (lib/mesh/attention.ts); any other finding waits for
 * the turn something else starts. What must be done with the line
 * whether or not a turn reads it, as its hypha keeping it whole, is
 * done from what the mesh says it hands (lib/mesh/handed.ts).
 * Whatever the send answers, sent or refused, is handed back as it
 * was said, so the asker can tell its session where the need went or
 * why it went nowhere.
 */

import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { isRecord } from "../../../lib/internal/record.ts";
import { BEARS_TYPED_LINE, shortId } from "../../../lib/mesh/message.ts";
import {
	announceNeedRoad,
	type NeedWent,
} from "../../../lib/mesh/need-road.ts";
import type { Local } from "../tools/local.ts";
import { send } from "../tools/send.ts";

/** What a send's answer says of a need: whether it went, and where. */
export function wentAs(answered: Awaited<ReturnType<typeof send>>): NeedWent {
	const said = answered.content.map((part) => part.text).join("\n");
	const details = isRecord(answered.details) ? answered.details : {};
	const message = isRecord(details.message) ? details.message : undefined;
	const reached = Array.isArray(details.reached)
		? details.reached.filter((one): one is string => typeof one === "string")
		: [];
	return {
		sent: details.sent === true,
		...(message !== undefined && typeof message.id === "string"
			? { message: shortId({ id: message.id }) }
			: {}),
		reached,
		said,
	};
}

/**
 * Answer the session's askers with this peer's road, while it is a
 * peer. It listens as long as the bus lasts, as the mesh's other
 * answers on it do: once the session is no peer it has no road to
 * give, and answers nobody.
 */
export function openNeedRoad(
	pi: ExtensionAPI,
	local: () => Local | undefined,
): void {
	if (!pi.events) return;
	announceNeedRoad(pi.events, () => {
		const at = local();
		if (at === undefined) return undefined;
		return async (need) =>
			wentAs(
				await send(at, {
					to: "need",
					intent: "finding",
					about: need.about,
					text: need.text,
					answersNothing: true,
					// A node that reads it asks its judge of what leaves a
					// machine before it carries the line over a link.
					bears: BEARS_TYPED_LINE,
				}),
			);
	});
}
