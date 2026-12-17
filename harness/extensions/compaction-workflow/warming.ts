/**
 * Both of a session's warmings, registered together: its own idle
 * cache entry (warm.ts) and the carries of its parked neighbours
 * (warm-neighbours.ts). The workflow asks for them in one call, since
 * a session that warms at all warms both.
 */

import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import {
	type IdleWarming,
	type IdleWarmingOptions,
	registerIdleWarming,
} from "./warm.ts";
import { registerNeighbourWarming } from "./warm-neighbours.ts";

/** Keep this session's idle cache warm, and its parked neighbours'. */
export function registerWarming(
	pi: ExtensionAPI,
	options: IdleWarmingOptions = {},
): IdleWarming {
	const warming = registerIdleWarming(pi, options);
	registerNeighbourWarming(pi);
	return warming;
}
