/**
 * The host a machine's changes live on, as its config tells it:
 *
 *     "sections": { "workplace": { "changeHost": "HOST" } }
 *
 * The package holds no host's name. Where a place of work keeps its
 * changes on a host of its own, the machine names it here, and two
 * readers take it: the fence, which asks for that host's token outside
 * and hands it to each fenced command with the host's name
 * (`../sandbox/host-token.ts`), and the script that asks which files a
 * pull request there touches (`scripts/void-owner.ts`). Both take it
 * from the home folder's own config alone ({@link toldChangeHost}),
 * which no fenced command writes (`own-config.ts`), so none can move
 * the host a token is asked for.
 *
 * It is settled as the section's other keys are (`workplace.ts`): on
 * its own, a key spelt another way refused rather than passed over, and
 * a section written beside `sections` told apart from none. It differs
 * from the places a machine hides in what an unread key costs. A hide
 * that can't be read would leave a fence hiding less than its machine
 * asked, so nothing fenced runs. A host that can't be read leaves a
 * fenced command without that host's token, as on a machine told none:
 * it takes less, never more, so nothing is refused for it, and
 * `quest config` says why none was read.
 */

import { homedir } from "node:os";
import type { ConfigLoadResult } from "../config/loader.ts";
import { ownConfig } from "./own-config.ts";
import {
	type KeyRead,
	type KeyUnread,
	meant,
	type SettledKey,
	settledOne,
	whyKeyUnread,
} from "./workplace.ts";

/** The key the host is told by. */
const KEY = "changeHost";

/**
 * A host's name: labels of lower-case letters, digits and hyphens,
 * parted by dots, at most 253 long. It is handed to a program as an
 * argument and to fenced commands as a variable's value, so nothing
 * else is taken: no scheme, port or path, and no label led by a
 * hyphen, which a program would read as a flag.
 */
const CHANGE_HOST =
	/^(?=.{1,253}$)[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?(?:\.[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?)*$/u;

/** The shape in words, as every sentence about it says. */
const CHANGE_HOST_RULE =
	"a host's name in lower case (labels of letters, digits and hyphens parted by dots, at most 253 long) with no scheme, port or path";

/** `changeHost` as `section` tells it, untold where it names none. */
function changeHostIn(section: Record<string, unknown>): KeyRead<string> {
	if (Object.keys(section).some((key) => meant(KEY, key))) {
		return { ok: false };
	}
	const { changeHost } = section;
	if (changeHost === undefined) return { ok: true, value: undefined };
	return typeof changeHost === "string" && CHANGE_HOST.test(changeHost)
		? { ok: true, value: changeHost }
		: { ok: false };
}

/** The host `loaded` settles: told, untold, or unread and how. */
export function settledChangeHost(
	loaded: ConfigLoadResult,
): SettledKey<string> {
	return settledOne(loaded, changeHostIn);
}

/**
 * The change host the home folder's own config names now, as the
 * program that prints its token takes it, or nothing where the config names none
 * or can't be read. It is the home's own config, whatever config home
 * this pi was started with, and only where no link leads it out of the
 * home's settings.
 */
export function toldChangeHost(home: string = homedir()): string | undefined {
	return settledChangeHost(ownConfig(home)).value;
}

/**
 * Why the config left its change host unread, in fixed words a model
 * may read: what failed and what would mend it, with nothing of the
 * config's own text. `config` is what the file is called, where it
 * isn't the machine's own.
 */
export function whyNoChangeHost(how: KeyUnread, config?: string): string {
	return whyKeyUnread(how, KEY, CHANGE_HOST_RULE, config);
}
