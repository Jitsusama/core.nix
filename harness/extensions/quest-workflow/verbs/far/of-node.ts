/**
 * Which reading through the node a call comes to, once this machine's
 * own files answered it: the verbs that read a hypha another machine
 * keeps (far.ts), and a close, which only says where one is kept
 * (close.ts).
 */

import type { QuestState } from "../../state.ts";
import type { QuestResult, QuestToolParams } from "../shared.ts";
import { closeFar } from "./close.ts";
import { asksNode, loadFar, locateFar, readFar, showFar } from "./far.ts";

/**
 * What `here` came to, or, where it was refused for an id this
 * machine's files hold nothing by and the machine has a node to ask,
 * what the node's answer comes to (far.ts), for the verbs that only
 * read. `locate` answers that no hypha owns an id rather than
 * refusing it, so it is asked for then. A close refused for such an
 * id says where the hypha is kept, and on a machine with no node to
 * ask says that (close.ts).
 */
export async function orOfNode(
	state: QuestState,
	params: QuestToolParams,
	here: QuestResult,
	signal?: AbortSignal,
): Promise<QuestResult> {
	if (params.action === "locate") {
		return asksNode(state, params.id ?? params.query)
			? locateFar(state, params, here, undefined, signal)
			: here;
	}
	if (params.action === "conclude" || params.action === "retire") {
		return closeFar(state, params, here, undefined, signal);
	}
	if (here.ok || !asksNode(state, params.id)) return here;
	switch (params.action) {
		case "load":
			return loadFar(here, params.id);
		case "show":
		case "status":
			return showFar(state, params, here, undefined, signal);
		case "sessions":
		case "expand":
		case "ancestors":
			return readFar(state, params, here, undefined, signal);
		default:
			return here;
	}
}
