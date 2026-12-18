/**
 * What a session is told of a close held for the person's word: where
 * it stands, what their answer does and how to take it back.
 *
 * A close held while another act of its session waits on them stands
 * behind that one, and their launcher shows the first alone
 * (lib/guardian/rows-in-order.ts). So the telling says how many it
 * waits behind, and promises a row they see only where it is the one
 * shown. It is a file of its own since the file that holds a close
 * (extensions/quest-workflow/verbs/seal-asked.ts) is at its length.
 */

import type { ExtensionContext } from "@earendil-works/pi-coding-agent";
import { saidSeal } from "../../core/quest/said.ts";
import { behindTold, heldBehind } from "../../guardian/held-behind.ts";
import { takeBackDoor } from "../../guardian/wanted.ts";

/**
 * What the refusal of the close `action`, held under `key`, says of
 * its row. `fresh` where this call raised the row or said it anew,
 * or only reads what a call would be told: a call that did neither
 * is told the row keeps the words it had.
 */
export function heldCloseTold(
	session: ExtensionContext,
	key: string,
	action: "conclude" | "retire",
	fresh: boolean,
): string {
	const close = saidSeal(action);
	const ahead = heldBehind(session, key);
	const stands =
		ahead > 0
			? behindTold(ahead, `The ${close}`)
			: `The ${close} is held on a row in their launcher`;
	return `${stands}, and you are told their answer at once: on their yes, ${close} by the same call. Don't ask them another way.${fresh ? "" : " It is the row raised when this was first asked, and it keeps the words it had then: calling again changes nothing on it."} ${takeBackDoor(key)}`;
}
