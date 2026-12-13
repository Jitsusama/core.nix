/**
 * Asks whether this machine can run a real-model slice, before the
 * slice's script waits on the machine's memory for up to an hour:
 * whether its own config names where the slice sends its requests, and
 * its environment holds the key (`soak-upstream.ts`). Where it can't,
 * it says the refusal the soak itself would say after the wait and
 * ends 2; where it can, it says nothing.
 *
 *     node --no-warnings tests/host/soak/real-ready.mts
 */
import { ownConfig } from "../../../lib/internal/workplace/own-config.ts";
import { upstreamOf } from "./soak-upstream.ts";

try {
	upstreamOf("asked-only", process.env, ownConfig);
} catch (error) {
	const said = error instanceof Error ? error.message : String(error);
	process.stderr.write(`soak-real: ${said}\n`);
	process.exitCode = 2;
}
