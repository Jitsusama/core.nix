/**
 * mesh_sprout's `stays`: the word a call gives that the session it
 * starts stays on the machine it starts on, as the tool declares it.
 *
 * What the word is, how long it stands and how many a machine takes
 * are said in lib/mesh/presence-stays.ts, and how it goes to mycelium
 * in lib/mesh/sprout-stays.ts. The declaration stands here, apart
 * from the tool, because every session sends it on every turn: what
 * it says of the word is the one sentence a starter acts on, shared
 * with `hypha inoculate`, and what a sprout adds is only where
 * nothing starts.
 */

import { Type } from "@sinclair/typebox";
import { STAYS_SAID } from "../../../lib/mesh/presence-stays.ts";

/** The parameter as the tool declares it. */
export const STAYS = Type.Optional(
	Type.String({
		description: `Say ${STAYS_SAID}. Nothing starts where this machine's mycelium or its node takes no such word, or where the start lands on a cloud machine`,
	}),
);
