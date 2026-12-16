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
 *       { "host": "docs.example", "path": "/handbook",
 *         "command": ["mint", "token", "docs.example"] },
 *       { "host": "data.example", "cookie": "NAME",
 *         "command": ["mint", "token", "data.example"] }
 *     ] } }
 *
 * `host` is the host's name, and with `under` every host under it
 * too: for a host whose every name is its owner's, since a name
 * under it that another party serves is sent the token as well.
 * `command` is run as written, with no shell, and what it prints is
 * the token; its program is a bare name, found as the machine finds
 * any, or a whole path, never one that starts from the folder a read
 * happens to run in. `cookie` names the cookie the token is sent as;
 * left out, it is sent as `Authorization: Bearer`. `path` names the
 * one part of the host a read may ask for with the token: that path
 * and what is under it, a folder at a time. It holds which address
 * is lent a token, not what the page there then asks of its origin,
 * which goes with the token wherever in the origin it asks.
 * `browser` says a browser sent to the host is lent the token too;
 * left out, only a page read is. A read shows a page and is gone. A
 * browser stays, and its session clicks, types and runs script
 * there, so what the page then asks carries the token, a write as
 * much as a read: say it only for a host where a session may act as
 * the machine does.
 *
 * A rule that can't be taken as written, or a key of the section
 * that is not read, leaves the whole section unread, so that a slip
 * sends a token nowhere it wasn't meant for. So each key added, to
 * the section or to a rule, is a breaking one for a session still
 * on a version before it: a config that says the new key sends that
 * session's reads no token at all, and says so under each, until
 * the session starts again on the version that reads it. A key is
 * added knowing that, and said as breaking where it lands.
 */

import type { SectionParse } from "../../internal/config/loader.ts";
import { isRecord } from "../../internal/record.ts";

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
	/** The path a read must be of or under, with no closing slash. */
	readonly path?: string;
	/** Whether a browser sent there is lent the token, as a read is. */
	readonly browser?: true;
}

/** Who asks for a host's token: a page read, or a browser sent there. */
export type Asks = "read" | "browser";

/** What the section holds. */
export interface WebSettings {
	readonly tokens: readonly TokenRule[];
}

/** A host's name: labels of letters, digits and dashes, two or more. */
const HOST =
	/^[a-z0-9]([a-z0-9-]*[a-z0-9])?(\.[a-z0-9]([a-z0-9-]*[a-z0-9])?)+$/;

/** A cookie's name, as a header takes one unquoted. */
const COOKIE = /^[A-Za-z0-9_.-]+$/;

/**
 * A path a rule may name: one folder or more of plain letters, none
 * of them dots alone, with or without a closing slash.
 */
const PATH = /^(\/(?!\.+(\/|$))[A-Za-z0-9._~-]+)+\/?$/;

/** A slash or a backslash written as an escape, which a host may read as one. */
const ESCAPED_SLASH = /%(2f|5c)/i;

/**
 * The keys of a rule that are read. One more is a breaking key for a
 * session on a version before it, as the file's opening says.
 */
const RULE_KEYS = new Set([
	"host",
	"under",
	"command",
	"cookie",
	"path",
	"browser",
]);

/** A word a command can be started with: some letters, none a NUL. */
const isWord = (word: unknown): word is string =>
	typeof word === "string" && word !== "" && !word.includes("\0");

/** Whether `program` is a bare name or a whole path. */
const isFound = (program: string): boolean =>
	!program.includes("/") || program.startsWith("/");

/** One rule as written, or why it isn't taken. */
function ruleIn(value: unknown, where: string): TokenRule | string {
	if (!isRecord(value)) return `${where} must be an object`;
	const stray = Object.keys(value).find((key) => !RULE_KEYS.has(key));
	if (stray !== undefined) return `${where}.${stray} is not a key of a rule`;
	const { host, under, command, cookie, path, browser } = value;
	if (typeof host !== "string" || !HOST.test(host)) {
		return `${where}.host must be a host's name in lower case, with no port`;
	}
	if (under !== undefined && typeof under !== "boolean") {
		return `${where}.under must be true or false`;
	}
	if (
		!Array.isArray(command) ||
		command.length === 0 ||
		!command.every(isWord)
	) {
		return `${where}.command must be a list of words, the program first`;
	}
	if (!isFound(command[0] ?? "")) {
		return `${where}.command must name its program bare or by its whole path`;
	}
	if (
		cookie !== undefined &&
		(typeof cookie !== "string" || !COOKIE.test(cookie))
	) {
		return `${where}.cookie must be a cookie's name: letters, digits, dots, dashes and underscores`;
	}
	if (path !== undefined && (typeof path !== "string" || !PATH.test(path))) {
		return `${where}.path must be a path of the host: folders of letters, digits, dots, dashes, underscores and tildes, each after a slash`;
	}
	if (browser !== undefined && typeof browser !== "boolean") {
		return `${where}.browser must be true or false`;
	}
	return {
		host,
		...(under === true ? { under } : {}),
		...(browser === true ? { browser } : {}),
		command,
		...(cookie === undefined ? {} : { cookie }),
		...(path === undefined ? {} : { path: path.replace(/\/$/, "") }),
	};
}

/** Read the section, absent or not. */
export const parseWebSettings: SectionParse<WebSettings> = (value) => {
	if (value === undefined) return { ok: true, value: { tokens: [] } };
	if (!isRecord(value)) {
		return { ok: false, error: `${WEB_SECTION} must be an object` };
	}
	// Every key but `tokens` is refused, so the section's next key is
	// a breaking one, as the file's opening says.
	const stray = Object.keys(value).find((key) => key !== "tokens");
	if (stray !== undefined) {
		return {
			ok: false,
			error: `${WEB_SECTION}.${stray} is not a key of the section`,
		};
	}
	const { tokens } = value;
	if (tokens === undefined) return { ok: true, value: { tokens: [] } };
	if (!Array.isArray(tokens)) {
		return { ok: false, error: `${WEB_SECTION}.tokens must be a list` };
	}
	const rules: TokenRule[] = [];
	for (const [index, written] of tokens.entries()) {
		const rule = ruleIn(written, `${WEB_SECTION}.tokens[${index}]`);
		if (typeof rule === "string") return { ok: false, error: rule };
		rules.push(rule);
	}
	return { ok: true, value: { tokens: rules } };
};

/**
 * Whether `asked`, an address's path as its URL holds it, is `path`
 * or under it. A URL's path has its climbing folders taken out as it
 * is read; one that writes a slash as an escape is under no path,
 * since a host that reads the escape as a slash would be climbed.
 */
function isUnder(asked: string, path: string): boolean {
	if (ESCAPED_SLASH.test(asked)) return false;
	return asked === path || asked.startsWith(`${path}/`);
}

/**
 * The rule a read of `url` goes by, the first that names its host
 * and, where it names a path, that path or one under it: none for a
 * URL that is not https on its usual port, so a token never leaves
 * in the clear or for another program on the host. Where a browser
 * asks, a rule that doesn't say `browser` is passed over.
 */
export function ruleFor(
	rules: readonly TokenRule[],
	url: string,
	asks: Asks = "read",
): TokenRule | undefined {
	let read: URL;
	try {
		read = new URL(url);
	} catch {
		return undefined;
	}
	if (read.protocol !== "https:" || read.port !== "") return undefined;
	const host = read.hostname.toLowerCase();
	return rules.find(
		(rule) =>
			(asks === "read" || rule.browser === true) &&
			(rule.host === host || (rule.under && host.endsWith(`.${rule.host}`))) &&
			(rule.path === undefined || isUnder(read.pathname, rule.path)),
	);
}
