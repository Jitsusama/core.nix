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
 * A refusal so asked says it was, where the whole shell would have
 * passed: the soak's own words name every place a key may lie, the
 * ones not passed among them. One the whole shell is refused too,
 * as where the machine names no base, is said as it is, since moving
 * a key mends none of it; where the whole shell is refused
 * otherwise than the names passed are, as for a key no header
 * carries, its own refusal is said between, and what mends this
 * one is said last, where a reader ends: a usable key under a name
 * passed that the key is read from, for the one command. The
 * shell's reader stops at the first key it finds, so nothing is
 * said of any other it holds, and that first one is one to move
 * only once it is mended. The stand-in is asked of the whole shell either way: a
 * stand-in it holds is a slip to mend before anything real is
 * started from it.
 */
import { ownConfig } from "../../../../lib/internal/workplace/own-config.ts";
import { STAND_IN_VARIABLE, upstreamOf } from "./soak-upstream.ts";

const PASSED = "--passed=";

/** What follows a refusal asked of the passed names alone. */
const ASKED_OF_PASSED = `This was asked of the variables ${PASSED} names and no other, as a service passed only those would ask it: put a key this shell holds as a bearer or under another name under PI_PROXY_API_KEY for this command alone, as tests/host/soak/README.md shows, then run again.`;

/** What comes between a refusal of the names passed and the whole shell's other one. */
const WHOLE_SHELL_OTHERWISE =
	"Asked of every variable this shell holds it is refused as well, and otherwise. The shell's own refusal:";

/** What follows the whole shell's other refusal: the mend that passes, said last. */
const MENDS_BOTH =
	"Mending the shell's refusal where it lies leaves the names passed with no key still: put a usable key under a name passed that the key is read from, for this command alone, as tests/host/soak/README.md shows, then run again.";

/** What something thrown says. */
const saidBy = (thrown: unknown): string =>
	thrown instanceof Error ? thrown.message : String(thrown);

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
	try {
		upstreamOf("asked-only", env, ownConfig);
	} catch (error) {
		if (word === undefined) throw error;
		try {
			upstreamOf("asked-only", process.env, ownConfig);
		} catch (whole) {
			if (saidBy(whole) === saidBy(error)) throw error;
			throw new Error(
				`${saidBy(error)} ${WHOLE_SHELL_OTHERWISE} ${saidBy(whole)} ${MENDS_BOTH}`,
			);
		}
		throw new Error(`${saidBy(error)} ${ASKED_OF_PASSED}`);
	}
} catch (error) {
	process.stderr.write(`soak-real: ${saidBy(error)}\n`);
	process.exitCode = 2;
}
