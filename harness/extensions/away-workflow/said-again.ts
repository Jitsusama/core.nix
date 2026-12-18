/**
 * The log's word that an ask was said again at a landing
 * (lands-resting.ts), apart from the code that says it, so the ask
 * sensor reads it from a bare checkout.
 */

import type { KeptKind } from "../../lib/internal/session/kept-wants.ts";

/** The log entry that says an ask was said again at a landing. */
export const SAID_AGAIN_ENTRY = "away-ask-said-again-at-landing";

/** What {@link SAID_AGAIN_ENTRY} says: the ask, its kind and when it first stood. */
export interface SaidAgainAtLanding {
	readonly kind: KeptKind;
	readonly asked: string;
	readonly since: string;
}
