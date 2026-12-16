/**
 * The token a read is lent, by the package's config as it stands at
 * that read (`lib/core/web/token-rules.ts` says the section's shape).
 *
 * The config is read at each read and the command asked at each, so
 * a rule written while a session runs counts at its next read, and no
 * token is kept between two. A read whose host has a rule and whose
 * command gave no token goes on without one, and its answer says so,
 * whether it read a page or failed: the page it then shows is most
 * often a sign-in page, which reads as the page asked for, and a
 * failure that asks for a browser's cookies names the wrong cure.
 * So does a read made while the section can't be taken, since which
 * hosts it meant is then unknown, and a slip made while a session
 * runs is told to no window. A read that was given a token says so
 * in a line too, so the session and its log can tell a read let in
 * as the machine from a plain one.
 *
 * A browser sent somewhere is lent by the same rules, where the
 * host's rule says `browser`; where it lends to page reads alone,
 * no command is asked and the going's answer says why.
 */

import { minted, type TokenFor } from "../../core/web/token.ts";
import {
	type Asks,
	parseWebSettings,
	ruleFor,
	type TokenRule,
	WEB_SECTION,
} from "../../core/web/token-rules.ts";
import {
	type ConfigLoadResult,
	getSection,
	loadPackageConfig,
} from "../config/loader.ts";

/** The rules a machine's config holds, or why none of them is taken. */
export interface Rules {
	readonly rules: readonly TokenRule[];
	/** What the window is told, where the section can't be taken. */
	readonly warning?: string;
	/**
	 * What each read says, where the config itself can't be read: told
	 * to no window here, since what loads the config first tells it.
	 */
	readonly unread?: string;
}

/** What a section that sends no token is said as. */
const unsentFor = (why: string): string =>
	`Web read: ${why}; no page is sent a token.`;

/**
 * The rules the package's config names. A config that won't load
 * names none and is said by what loads it first; a section that
 * can't be taken as written names none either, and is said here,
 * as is one written beside `sections`, where nothing reads it.
 */
export async function tokenRules(
	load: () => Promise<ConfigLoadResult> = loadPackageConfig,
): Promise<Rules> {
	const loaded = await load();
	if (!loaded.ok) return { rules: [] };
	const section = getSection(loaded.config, WEB_SECTION, parseWebSettings);
	if (section.warning !== undefined) {
		return { rules: [], warning: unsentFor(section.warning) };
	}
	const rules = section.value.tokens;
	if (rules.length > 0 || !loaded.strays?.includes(WEB_SECTION)) {
		return { rules };
	}
	return {
		rules,
		warning: unsentFor(
			`${WEB_SECTION} is written beside "sections" in ${loaded.path}, not in it, where nothing reads it`,
		),
	};
}

/** One read's lending: what it asks its token of, and what became of it. */
export interface Lending {
	readonly tokenFor: TokenFor;
	/**
	 * The read's answer, whether a page or why none, with what became
	 * of its token said under it: that one was sent, that a rule's
	 * command gave none, that the host's rule lends to page reads
	 * alone, or that the section can't be taken.
	 */
	said(answer: string): string;
}

/** What a read says of a host whose rule's command gave no token. */
function unsentNote(host: string, program: string): string {
	return `Note: ${host} is read with a token this machine hands out, and \`${program}\` gave none, so the page was asked for without one. A sign-in page or a refusal below may be for want of it.`;
}

/** What a going says of a host whose rule lends to page reads alone. */
function readsAloneNote(host: string): string {
	return `Note: ${host}'s token is lent to page reads alone on this machine, since its rule does not say \`browser\`, so the browser was sent there without one. A sign-in page or a refusal below may be for want of it.`;
}

/** What an answer says of a host that was sent a token. */
function sentNote(host: string): string {
	return `Note: ${host} was sent a token this machine hands out.`;
}

/** The lending of one read, or of whatever else `asks`. */
export function lending(
	load: () => Promise<ConfigLoadResult> = loadPackageConfig,
	mint: typeof minted = minted,
	asks: Asks = "read",
	_home: () => boolean = () => true,
): Lending {
	let noted: string | undefined;
	return {
		tokenFor: async (url, signal) => {
			const { rules, warning } = await tokenRules(load);
			if (warning !== undefined) noted = `Note: ${warning}`;
			const rule = ruleFor(rules, url, asks);
			if (rule === undefined) {
				if (ruleFor(rules, url) !== undefined) {
					noted = readsAloneNote(new URL(url).hostname);
				}
				return undefined;
			}
			const token = await mint(rule.command, signal);
			if (token === undefined) {
				noted = unsentNote(new URL(url).hostname, rule.command[0] ?? "");
				return undefined;
			}
			noted = sentNote(new URL(url).hostname);
			return {
				token,
				...(rule.cookie === undefined ? {} : { cookie: rule.cookie }),
			};
		},
		said: (answer) => (noted === undefined ? answer : `${answer}\n\n${noted}`),
	};
}

/**
 * The lending of one going of a browser: a read's, of the rules that
 * say a browser may be lent their token.
 */
export const browserLending = (
	load?: () => Promise<ConfigLoadResult>,
	mint?: typeof minted,
): Lending => lending(load, mint, "browser");
