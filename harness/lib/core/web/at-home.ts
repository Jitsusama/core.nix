/**
 * A page behind a sign-in, read on the person's own machine for a
 * machine that holds no browser profile of theirs.
 *
 * A machine made for the work, as a cloud one, holds none of the
 * person's sign-ins, so a page behind one read there as its sign-in
 * page. The person, 17 December 2026: "how many times do I need to
 * say that cloud machines need the same level of access?!" The cookie
 * never crosses: the machine asks its own node for an act the machine
 * that made it declares, `mycelium act signed-in-page --on HOME --
 * URL`, that machine reads the page with the person's own browser's
 * cookies, and the page comes back. Which hosts it reads so is that
 * machine's to say: its act's row lists them, its node refuses any
 * other before anything runs, and the program the act runs
 * (`scripts/pi-page-at-home.ts`) refuses any other again, and holds
 * a host to the addresses the row names under it.
 *
 * Both ends of the answer are here, so they hold one form: `fitted`
 * writes it, under the bound the row gives, and `answerFrom` reads
 * it. What crosses toward home is the URL and nothing else.
 *
 * One act of a name runs on a machine at a time and its runs are held
 * apart, so an ask met by another's read is asked again a few times
 * before it is said as busy.
 */

import { isRecord } from "../../internal/record.ts";
import type { Article } from "./article.ts";
import { abortError } from "./bound.ts";
import type { Captured, Cut } from "./reader.ts";

/** The act a machine declares for reading a signed-in page for another. */
export const HOME_ACT = "signed-in-page";

/** How the program at home ends for a host its row does not list. */
export const ENDS_UNLISTED = 3;

/** How the program at home ends for a page that asks a sign-in there too. */
export const ENDS_SIGN_IN = 4;

/** How an answer ends that was cut short on its way, by what bounds it. */
const ENDS_CUT = 75;

/** How `mycelium act` ends where no act ran, its reason in one line. */
const ENDS_REFUSED = 255;

/**
 * How `mycelium` ends for words it does not read, as one from before
 * an act took a word ends for the URL.
 */
const ENDS_UNREAD = 64;

/** What a refusal mended by asking again says, in the node's words. */
const ASK_AGAIN = "ask it again";

/**
 * What the node of the person's own machine says of a word its act's
 * row does not take, before it names the hosts the row lists.
 */
const HOST_ONE_OF = "whose host is one of";

/** What the node's own line opens with, which a quote of it leaves out. */
const NODE_OPENS = /^mycelium(?: act)?: /;

/** How many times one read asks a home that is reading for others. */
export const ASKS_MOST = 6;

/** How long a read waits before it asks a busy home again. */
export const ASK_AGAIN_MS = 20_000;

/** The most of another machine's line a refusal quotes. */
const QUOTE_MOST = 300;

/** How a run of `mycelium` ended, and what it wrote. */
export interface Ran {
	/** Its exit code, or nothing where a signal ended it. */
	readonly code: number | null;
	readonly stdout: string;
	readonly stderr: string;
}

/** The road from this machine to the person's own, through its node. */
export interface HomeRoad {
	/** The machine that made this one, or nothing where none did. */
	home(signal?: AbortSignal): Promise<string | undefined>;
	/**
	 * Run `mycelium` with `words`, and say how it ended. `input` is
	 * written to its standard input, for an act whose row takes one.
	 */
	acts(
		words: readonly string[],
		signal?: AbortSignal,
		input?: string | Uint8Array,
	): Promise<Ran>;
	/** Wait `ms`; a test's road waits no time. */
	pause?(ms: number, signal?: AbortSignal): Promise<void>;
}

/** Why no page came back from the person's own machine. */
export type HomeRefusal =
	/** The host is not on the list that machine's configuration keeps. */
	| "unlisted"
	/** The page asked that machine to sign in too. */
	| "sign-in"
	/** That machine was reading for others each time it was asked. */
	| "busy"
	/** The answer was cut short on its way, or was no page. */
	| "cut"
	/** The node began no read: home not reached, or no such ask taken. */
	| "node"
	/** That machine could not read the page. */
	| "failed";

/** A read the person's own machine did not hand back, said in words. */
export class HomeReadRefused extends Error {
	readonly kind: HomeRefusal;

	constructor(kind: HomeRefusal, said: string) {
		super(said);
		this.name = "HomeReadRefused";
		this.kind = kind;
	}
}

/**
 * Asks the person's own machine for the page at a URL: the page it
 * read, nothing where no machine made this one, and a
 * {@link HomeReadRefused} where one did and no page came.
 */
export type AsksHome = (
	url: string,
	signal?: AbortSignal,
) => Promise<Captured | undefined>;

/** One line of another machine's words, short enough to quote. */
function quoted(said: string): string {
	const line = said.replace(NODE_OPENS, "").replace(/\s+/g, " ").trim();
	return line.length <= QUOTE_MOST
		? line
		: `${line.slice(0, QUOTE_MOST - 3)}...`;
}

/** The host a URL names, or the URL where it names none. */
function hostOf(url: string): string {
	try {
		return new URL(url).hostname;
	} catch {
		// No URL: said as it was asked.
		return url;
	}
}

/** What each refusal says: the machine, the cause, then a way on. */
function refused(url: string, ran: Ran, asks: number): HomeReadRefused {
	const host = hostOf(url);
	const line = quoted(ran.stderr);
	if (ran.code === ENDS_UNLISTED) {
		return new HomeReadRefused(
			"unlisted",
			`The person's own machine reads no page of ${host} for another machine: ${host} is not on the list its configuration keeps, so ${url} was not read. Read a page of a host on that list, or say to the person once that this page wants ${host} added to it.`,
		);
	}
	if (ran.code === ENDS_SIGN_IN) {
		return new HomeReadRefused(
			"sign-in",
			`The person's own machine asked for ${url} and was asked to sign in too, so the page was not read. It is read once the person has signed in to ${host} in the browser there: say so to the person once, and read the page again after.`,
		);
	}
	if (ran.code === ENDS_UNREAD) {
		return new HomeReadRefused(
			"node",
			`This machine's mycelium took no such ask: it reads no word with an act yet, so ${url} was not asked of the person's own machine. A read of the page works once this machine's mycelium takes a word with an act; until then, tell the session that asked for this work that the page can't be read from here.`,
		);
	}
	if (ran.code === ENDS_REFUSED && ran.stderr.includes(HOST_ONE_OF)) {
		return new HomeReadRefused(
			"unlisted",
			`The person's own machine reads no page for another machine at the address it was asked, so ${url} was not read: "${line}". Read a page of a host that line names, by an https address, or say to the person once that this page wants ${host} added to that list.`,
		);
	}
	if (ran.code === ENDS_REFUSED && ran.stderr.includes(ASK_AGAIN)) {
		return new HomeReadRefused(
			"busy",
			`The person's own machine reads one page at a time for other machines and was reading for others each of the ${asks} times this machine asked, so ${url} was not read: "${line}". Read the page again in a few minutes.`,
		);
	}
	if (ran.code === ENDS_REFUSED) {
		return new HomeReadRefused(
			"node",
			`This machine asked its node to have ${url} read on the person's own machine, and no read began there: "${line}". Read the page again where that line says an ask works; where it says none does, tell the session that asked for this work that the page can't be read from here.`,
		);
	}
	if (ran.code === 0 || ran.code === ENDS_CUT) {
		return new HomeReadRefused(
			"cut",
			`The person's own machine read ${url} and its answer was cut short on the way here, so no page was laid. Read the page again; where it is cut again, tell the session that asked for this work that the bound on that machine's answer is under what its reader writes.`,
		);
	}
	return new HomeReadRefused(
		"failed",
		`The person's own machine could not read ${url}: "${line}". Read the page again; where it fails the same way, the page can't be read there either.`,
	);
}

/** Wait `ms`, or until `signal` stops the read. */
function waited(ms: number, signal?: AbortSignal): Promise<void> {
	return new Promise((wake, stop) => {
		const timer = setTimeout(wake, ms);
		signal?.addEventListener(
			"abort",
			() => {
				clearTimeout(timer);
				stop(abortError(signal));
			},
			{ once: true },
		);
	});
}

/** The asker of the person's own machine that goes by `road`. */
export function askingHome(road: HomeRoad): AsksHome {
	const pause = road.pause ?? waited;
	return async (url, signal) => {
		const home = await road.home(signal);
		if (home === undefined) return undefined;
		const words = ["act", HOME_ACT, "--on", home, "--", url];
		for (let asks = 1; ; asks++) {
			const ran = await road.acts(words, signal);
			const page = ran.code === 0 ? answerFrom(ran.stdout) : undefined;
			if (page !== undefined) return page;
			const busy = ran.code === ENDS_REFUSED && ran.stderr.includes(ASK_AGAIN);
			if (!busy || asks >= ASKS_MOST) throw refused(url, ran, asks);
			await pause(ASK_AGAIN_MS, signal);
		}
	};
}

/** The page as its answer names each piece of it. */
type Written = Omit<Captured, "home"> & { cut: Cut[] };

/** How many bytes `answer` is as written. */
function bytesOf(answer: Written): number {
	return Buffer.byteLength(JSON.stringify(answer));
}

/** `text` cut until `answer`, which holds it under `key`, fits `most`. */
function cutToFit(
	answer: Written,
	key: "html" | "innerText",
	most: number,
): void {
	while (bytesOf(answer) > most && answer[key].length > 0) {
		const over = bytesOf(answer) - most;
		// A character is at most six bytes as JSON writes it, so this
		// never cuts less than what is over and ends in a few rounds.
		const keep = answer[key].length - Math.max(1, Math.ceil(over / 6));
		answer[key] = answer[key].slice(0, Math.max(0, keep));
	}
}

/**
 * A script element as a serialised DOM writes it, its opening tag's
 * quoted values read whole, to its closing tag or, where it has none,
 * the end.
 */
const SCRIPT =
	/<script\b(?:[^>"']|"[^"]*"|'[^']*')*>[\s\S]*?(?:<\/script\s*>|$)/gi;

/**
 * `html` without its script elements. A page writes its tokens and
 * signed addresses into them for its own code to read, and one of
 * those is used with no cookie, so none leaves the machine that holds
 * the person's sign-in. The page's text and article hold no script.
 */
function withoutScripts(html: string): string {
	return html.replace(SCRIPT, "");
}

/** An input's or a meta's opening tag, its quoted values read whole. */
const INPUT = /<input\b(?:[^>"']|"[^"]*"|'[^']*')*>/gi;
const META = /<meta\b(?:[^>"']|"[^"]*"|'[^']*')*>/gi;

/** One attribute of an opening tag: its name, then its value if any. */
const ATTRIBUTE = /\s+([^\s"'<>/=]+)(?:\s*=\s*("[^"]*"|'[^']*'|[^\s"'>]*))?/g;

/** The inputs a page shows nobody, whose value is the page's own. */
const UNSHOWN = new Set(["hidden", "password"]);

/** The attributes a meta tag is named by, and a name that says a token. */
const NAMES = new Set(["name", "property", "id", "itemprop", "http-equiv"]);
const TOKEN = /csrf|xsrf|authenticity|token|nonce/i;

/** Each attribute of `tag`, its name in small letters, and where it is. */
function attributes(
	tag: string,
): { name: string; value: string; at: number; length: number }[] {
	return [...tag.matchAll(ATTRIBUTE)].map((found) => ({
		name: (found[1] ?? "").toLowerCase(),
		value: (found[2] ?? "").replace(/^(["'])(.*)\1$/s, "$2"),
		at: found.index,
		length: found[0].length,
	}));
}

/**
 * `html` without the tokens a page keeps for its own forms: a hidden
 * or password input's value, and a meta tag whose name says a token.
 * The ruling that asked for it, 18 December 2026: "they are
 * credentials of the signed-in page and no reader needs them". An
 * input keeps its
 * name, so a reader still sees the form's shape. Any other attribute
 * crosses as the page wrote it.
 */
function withoutTokens(html: string): string {
	return html
		.replace(META, (tag) =>
			attributes(tag).some(
				(one) => NAMES.has(one.name) && TOKEN.test(one.value),
			)
				? ""
				: tag,
		)
		.replace(INPUT, (tag) => {
			const all = attributes(tag);
			const unshown = all.some(
				(one) => one.name === "type" && UNSHOWN.has(one.value.toLowerCase()),
			);
			if (!unshown) return tag;
			return all
				.filter((one) => one.name === "value")
				.reduceRight(
					(left, one) =>
						left.slice(0, one.at) + left.slice(one.at + one.length),
					tag,
				);
		});
}

/**
 * A page as the program at home writes it: one JSON object of at most
 * `most` bytes, its DOM without the page's scripts and its forms'
 * tokens (`withoutScripts` and `withoutTokens` say why). Where the
 * whole page is more, the screenshot tiles are
 * left out first, then the DOM is cut short, then the text and the
 * article, and `cut` names each, so its reader says what is missing
 * rather than taking a part for the whole.
 */
export function fitted(captured: Captured, most: number): string {
	const { home: _home, ...page } = captured;
	const answer: Written = {
		...page,
		html: withoutTokens(withoutScripts(page.html)),
		cut: [],
	};
	if (bytesOf(answer) > most) {
		answer.tiles = [];
		answer.cut.push("tiles");
	}
	if (bytesOf(answer) > most) {
		answer.cut.push("dom");
		cutToFit(answer, "html", most);
	}
	if (bytesOf(answer) > most) {
		answer.cut.push("text");
		answer.article = null;
		cutToFit(answer, "innerText", most);
	}
	return JSON.stringify(answer);
}

/** Whether `value` is a list of strings. */
function isStrings(value: unknown): value is string[] {
	return Array.isArray(value) && value.every((one) => typeof one === "string");
}

/** The article an answer holds, nothing where it holds none or no article. */
function articleFrom(value: unknown): Article | null | undefined {
	if (value === null) return null;
	if (
		!isRecord(value) ||
		typeof value.title !== "string" ||
		typeof value.markdown !== "string" ||
		typeof value.wordCount !== "number"
	) {
		return undefined;
	}
	return {
		title: value.title,
		markdown: value.markdown,
		wordCount: value.wordCount,
	};
}

/** The pieces of a page that may be named as cut. */
const CUTS: readonly Cut[] = ["tiles", "dom", "text"];

/**
 * The page an answer from home holds, or nothing where it is no page:
 * cut short, another program's words, or a piece in no shape. Every
 * piece is the page's own, a stranger's text, so each is taken as data
 * of its kind and nothing else of the answer is read.
 */
export function answerFrom(stdout: string): Captured | undefined {
	let answer: unknown;
	try {
		answer = JSON.parse(stdout);
	} catch {
		// Cut short, or no JSON at all: no page.
		return undefined;
	}
	if (!isRecord(answer)) return undefined;
	const article = articleFrom(answer.article);
	if (
		typeof answer.url !== "string" ||
		typeof answer.title !== "string" ||
		typeof answer.html !== "string" ||
		typeof answer.innerText !== "string" ||
		typeof answer.truncated !== "boolean" ||
		!isStrings(answer.tiles) ||
		!isStrings(answer.cut) ||
		article === undefined
	) {
		return undefined;
	}
	const said = answer.cut;
	return {
		url: answer.url,
		title: answer.title,
		html: answer.html,
		innerText: answer.innerText,
		article,
		tiles: answer.tiles,
		truncated: answer.truncated,
		home: { cut: CUTS.filter((cut) => said.includes(cut)) },
	};
}
