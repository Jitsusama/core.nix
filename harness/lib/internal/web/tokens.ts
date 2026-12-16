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
 * runs is told to no window.
 */

import { minted, type TokenFor } from "../../core/web/token.ts";
import {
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

/** One read's lending: what it asks its token of, and what went unsent. */
export interface Lending {
	readonly tokenFor: TokenFor;
	/**
	 * The read's answer, whether a page or why none, with what went
	 * unsent said under it: where a rule's command gave no token, and
	 * where the section can't be taken.
	 */
	said(answer: string): string;
}

/** What a read says of a host whose rule's command gave no token. */
function unsentNote(host: string, program: string): string {
	return `Note: ${host} is read with a token this machine hands out, and \`${program}\` gave none, so the page was asked for without one. A sign-in page or a refusal below may be for want of it.`;
}

/** The lending of one read. */
export function lending(
	load: () => Promise<ConfigLoadResult> = loadPackageConfig,
	mint: typeof minted = minted,
): Lending {
	let unsent: string | undefined;
	return {
		tokenFor: async (url, signal) => {
			const { rules, warning } = await tokenRules(load);
			if (warning !== undefined) unsent = `Note: ${warning}`;
			const rule = ruleFor(rules, url);
			if (rule === undefined) return undefined;
			const token = await mint(rule.command, signal);
			if (token === undefined) {
				unsent = unsentNote(new URL(url).hostname, rule.command[0] ?? "");
				return undefined;
			}
			return {
				token,
				...(rule.cookie === undefined ? {} : { cookie: rule.cookie }),
			};
		},
		said: (answer) =>
			unsent === undefined ? answer : `${answer}\n\n${unsent}`,
	};
}

/** The lending of one going of a browser. */
export const browserLending: typeof lending = (load, mint) =>
	lending(load, mint);
