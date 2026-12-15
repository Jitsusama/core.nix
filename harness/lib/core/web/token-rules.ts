/**
 * Which hosts a read sends a token to, and how each is asked for.
 *
 * Some pages let a reader in by a token a command on the machine
 * hands out, where no cookie of a signed-in browser is to be had: a
 * machine with no browser profile of the person's has only that. The
 * package's config names each such host:
 *
 *     "sections": { "web": { "tokens": [
 *       { "host": "pages.example", "under": true,
 *         "command": ["mint", "token", "pages.example"] },
 *       { "host": "data.example", "cookie": "NAME",
 *         "command": ["mint", "token", "data.example"] }
 *     ] } }
 *
 * `host` is the host's name, and with `under` every host under it
 * too. `command` is run as written, with no shell, and what it
 * prints is the token. `cookie` names the cookie the token is sent
 * as; left out, it is sent as `Authorization: Bearer`.
 *
 * A rule that can't be taken as written leaves the whole section
 * unread, so that a slip in one sends a token nowhere it wasn't
 * meant for.
 */

import type { SectionParse } from "../../internal/config/loader.ts";

/** The section of the package's config the rules are in. */
export const WEB_SECTION = "web";

/** One host's rule. */
export interface TokenRule {
	/** The host's name, in lower case, with no port. */
	readonly host: string;
	/** Whether every host under it is meant too. */
	readonly under?: true;
	/** The command that prints the token, run with no shell. */
	readonly command: readonly string[];
	/** The cookie it is sent as; left out, a bearer header. */
	readonly cookie?: string;
}

/** What the section holds. */
export interface WebSettings {
	readonly tokens: readonly TokenRule[];
}

/** Read the section, absent or not. */
export const parseWebSettings: SectionParse<WebSettings> = (_value) => ({
	ok: true,
	value: { tokens: [] },
});

/**
 * The rule a read of `url` goes by, the first that names its host:
 * none for a URL that is not https on its usual port, so a token
 * never leaves in the clear or for another program on the host.
 */
export function ruleFor(
	_rules: readonly TokenRule[],
	_url: string,
): TokenRule | undefined {
	return undefined;
}
