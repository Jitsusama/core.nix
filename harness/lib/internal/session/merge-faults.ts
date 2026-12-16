/**
 * A merge that failed in the tool, said on the bus so the shell lets
 * that one merge through.
 *
 * A merge typed in the shell is refused where `review_offer merge`
 * reaches the repository, since it tells the person nothing
 * (lib/core/github-cli). That left a session whose `review_offer
 * merge` itself broke with a finished change and no way to land it
 * but the person typing a guard off: an act of theirs, for a fault of
 * the tool's. So the tool says here when a merge it was making
 * failed, as a fault and not a refusal, and the shell's rule lets
 * that session merge that change, at that head, once.
 *
 * It is said on the bus and kept in memory alone, never in a file:
 * only an extension's code reaches the bus, so no session opens the
 * road by saying its merge failed. A session that starts again has
 * none, and gets one by the merge failing again.
 */

import type { EventBus } from "@earendil-works/pi-coding-agent";
import type { FaultedMerge } from "../../core/github-cli/index.ts";
import { isRecord } from "../record.ts";

/** Said on the bus when a merge the tool was making failed. */
const MERGE_FAULTED = "session:merge-faulted:v1";

/** Said on the bus when a faulted merge the shell let through ends clean. */
const FAULT_ROAD_TAKEN = "session:fault-road-taken:v1";

/** A head as a host names one, whole. */
const WHOLE_HEAD = /^[0-9a-f]{40,64}$/i;

/** Whether a payload is a faulted merge, as this version says one. */
function isFaultedMerge(data: unknown): data is FaultedMerge {
	if (!isRecord(data)) return false;
	const { owner, repo, number, head } = data;
	return (
		typeof owner === "string" &&
		owner !== "" &&
		typeof repo === "string" &&
		repo !== "" &&
		typeof number === "number" &&
		Number.isInteger(number) &&
		number > 0 &&
		typeof head === "string" &&
		WHOLE_HEAD.test(head)
	);
}

/**
 * Say on `bus` that the merge of `fault` failed in the tool: true
 * where it was said, and false where it names no whole head, since a
 * merge in the shell could then be held to none.
 */
export function sayMergeFaulted(
	bus: Pick<EventBus, "emit">,
	fault: FaultedMerge,
): boolean {
	if (!isFaultedMerge(fault)) return false;
	bus.emit(MERGE_FAULTED, fault);
	return true;
}

/** Hear every merge that failed in the tool. Returns a disposer. */
export function onMergeFaulted(
	bus: EventBus,
	listener: (fault: FaultedMerge) => void,
): () => void {
	return bus.on(MERGE_FAULTED, (data) => {
		if (isFaultedMerge(data)) listener(data);
	});
}

/**
 * Say on `bus` that the merge of `fault` the shell let through ended
 * clean: what marks the change as merged by the tool's fault, so it
 * is not said of a typed merge that ended in error.
 */
export function sayFaultRoadTaken(
	bus: Pick<EventBus, "emit">,
	fault: FaultedMerge,
): void {
	bus.emit(FAULT_ROAD_TAKEN, fault);
}

/** Hear every faulted merge the shell let through that ended clean. Returns a disposer. */
export function onFaultRoadTaken(
	bus: EventBus,
	listener: (fault: FaultedMerge) => void,
): () => void {
	return bus.on(FAULT_ROAD_TAKEN, (data) => {
		if (isFaultedMerge(data)) listener(data);
	});
}
