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
 *
 * `--passed=NAMES` asks as a service passed only those variables
 * would, their names between commas: a shell that starts the slice as
 * a service holds more than the service is given, and a key it holds
 * under a name it doesn't pass would pass here and be refused there.
 */
import { ownConfig } from "../../../../lib/internal/workplace/own-config.ts";
import { STAND_IN_VARIABLE, upstreamOf } from "./soak-upstream.ts";

const PASSED = "--passed=";

try {
	const [word, ...more] = process.argv.slice(2);
	if (more.length > 0 || (word !== undefined && !word.startsWith(PASSED))) {
		throw new Error(
			`the one word it takes is ${PASSED}NAMES, the variables a service is passed, between commas: say it so, or say none`,
		);
	}
	const env =
		word === undefined
			? process.env
			: Object.fromEntries(
					word
						.slice(PASSED.length)
						.split(",")
						.map((name) => [name, process.env[name]]),
				);
	if (process.env[STAND_IN_VARIABLE] !== undefined) {
		throw new Error(
			`${STAND_IN_VARIABLE} is set, which sends every request to a stand-in on this machine and no model: unset it, then run again`,
		);
	}
	upstreamOf("asked-only", env, ownConfig);
} catch (error) {
	const said = error instanceof Error ? error.message : String(error);
	process.stderr.write(`soak-real: ${said}\n`);
	process.exitCode = 2;
}
