// Given to node with --import ahead of pi-fence by tests/scripts/pi-fence.test.ts: the census the script loads is told sudo's road stands by the file SUDO_ROAD names, which a case lays or doesn't, never by the image of the machine the test runs on.
import { existsSync } from "node:fs";
import { registerHooks } from "node:module";
import {
	type CensusAsk,
	censusHere as machines,
} from "../../../lib/internal/fence/fence-census-here.ts";

/** The census's module, as the script's own import of it resolves. */
const CENSUS = import.meta.resolve(
	"../../../lib/internal/fence/fence-census-here.ts",
);

// The script's import of the census is answered with this module. Its own
// import above was resolved before the hook went in, so it is the real one.
registerHooks({
	resolve(specifier, context, next) {
		const found = next(specifier, context);
		return found.url === CENSUS ? { ...found, url: import.meta.url } : found;
	},
});

/** The census as pi-fence asks it, where sudo's road stands only once a case has laid its file. */
export function censusHere(
	ask: CensusAsk,
	write: (text: string) => void,
): number {
	const laid = process.env.SUDO_ROAD;
	return machines(
		ask,
		write,
		undefined,
		undefined,
		() => laid !== undefined && existsSync(laid),
	);
}
