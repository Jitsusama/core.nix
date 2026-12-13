/**
 * Asks whether this machine can run a real-model slice, before the
 * slice's script waits on the machine's memory for up to an hour:
 * whether its own config names where the slice sends its requests, and
 * its environment holds the key (`soak-upstream.ts`). Where it can't,
 * it says the refusal the soak itself would say after the wait and
 * ends 2; where it can, it says nothing. A stand-in named in the
 * environment is refused too: the soak would take it, as its test
 * needs, and the slice's script would record as real a run no model
 * saw.
 *
 *     node --no-warnings tests/host/soak/upstream/real-ready.mts
 */
import { ownConfig } from "../../../../lib/internal/workplace/own-config.ts";
import { STAND_IN_VARIABLE, upstreamOf } from "./soak-upstream.ts";

try {
	if (process.env[STAND_IN_VARIABLE] !== undefined) {
		throw new Error(
			`${STAND_IN_VARIABLE} is set, which sends every request to a stand-in on this machine and no model: unset it, then run again`,
		);
	}
	upstreamOf("asked-only", process.env, ownConfig);
} catch (error) {
	const said = error instanceof Error ? error.message : String(error);
	process.stderr.write(`soak-real: ${said}\n`);
	process.exitCode = 2;
}
