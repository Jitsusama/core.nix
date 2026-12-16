/**
 * This peer's door for a need the harness itself puts to the mesh
 * (lib/mesh/need-door.ts): the road mesh_send's `need` takes, with no
 * model's call between.
 *
 * It goes as a finding to the one live cell that works on what it is
 * about. A finding starts that cell's turn once the mesh settles and
 * owes its sender no answer, which fits a line the person typed: the
 * session it was typed to waits on nothing, and the cell that takes it
 * has to act. Whatever the send answers, sent or refused, is handed
 * back as it was said, so the asker can tell its session where the
 * need went or why it went nowhere.
 */

import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { isRecord } from "../../../lib/internal/record.ts";
import { shortId } from "../../../lib/mesh/message.ts";
import {
	announceNeedDoor,
	type NeedWent,
} from "../../../lib/mesh/need-door.ts";
import type { Local } from "../tools/local.ts";
import { send } from "../tools/send.ts";

/** What a send's answer says of a need: whether it went, and where. */
function wentAs(answered: Awaited<ReturnType<typeof send>>): NeedWent {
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
 * Answer the session's askers with this peer's door, while it is a
 * peer. It listens as long as the bus lasts, as the mesh's other
 * answers on it do: once the session is no peer it has no door to
 * give, and answers nobody.
 */
export function openNeedDoor(
	pi: ExtensionAPI,
	local: () => Local | undefined,
): void {
	if (!pi.events) return;
	announceNeedDoor(pi.events, () => {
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
				}),
			);
	});
}
