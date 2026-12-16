/**
 * Where the soak's real-model slice sends its requests, and with which
 * key, as the machine it runs on tells it. The package holds no
 * proxy's name and no key's variable, so a slice asks its machine for
 * both:
 *
 *     "sections": { "workplace": { "modelProxy": "https://HOST/PATH" } }
 *
 * is the Anthropic-messages base each request goes to, as written, read
 * from the home folder's own config alone, which no fenced command
 * writes (`lib/internal/workplace/own-config.ts`): the key goes where
 * that file says and nowhere else. A machine that names none, or names
 * one that can't be read, runs no slice, and is told the setting and
 * the file.
 *
 * The key is the one the machine's host takes for its own requests,
 * read by the host's own reader (`host/service/gateway-key.ts`): the
 * harness's own variable, then a bearer in the header variable it
 * renews, then those the same config's host section names
 * (`keyVariables`), a value that is a command for a key never taken
 * as one, and one that is no single line of plain characters
 * refused, since fetch refuses such a header in words that say it.
 * It comes from the slice's own environment and is never written
 * anywhere, and a request the base answers by pointing elsewhere is
 * refused, not sent on with it (`soak-real.ts`).
 *
 * A test stands the script's own model in for the upstream by naming a
 * port on this machine's loopback in {@link STAND_IN_VARIABLE}. A
 * stand-in is sent a made-up key, never the environment's, and asks
 * nothing of the machine's config. The slice's own script takes none
 * (`real-ready.mts`), so a run it records as real reached the base the
 * machine named.
 */
import {
	AUTH_HEADER_VARIABLE,
	OWN_KEY_VARIABLE,
} from "../../../../host/engine/budget-keys.ts";
import { inheritedKey } from "../../../../host/service/gateway-key.ts";
import { readHostSection } from "../../../../host/service/settings.ts";
import type { ConfigLoadResult } from "../../../../lib/internal/config/loader.ts";
import { HOST_SECTION } from "../../../../lib/internal/gateway-key-variables.ts";
import { isRecord } from "../../../../lib/internal/record.ts";
import {
	STRAYED,
	strayed,
} from "../../../../lib/internal/workplace/own-config.ts";
import { settledTokenCommand } from "../../../../lib/internal/workplace/token-command.ts";
import {
	type KeyRead,
	meant,
	settledOne,
	whyKeyUnread,
} from "../../../../lib/internal/workplace/workplace.ts";
import type { Upstream } from "../soak-real.ts";

/** The key the base is told by, in the workplace section. */
const KEY = "modelProxy";

/** The variable a test names a stand-in for the upstream in. */
export const STAND_IN_VARIABLE = "PI_SOAK_STAND_IN";

/** A stand-in's only shape: a port on this machine's loopback. */
const STAND_IN = /^http:\/\/127\.0\.0\.1:\d{1,5}$/u;

/** The key a stand-in is sent, which opens nothing. */
const STAND_IN_KEY = "stand-in-key";

/** A key as a header carries one: plain characters, no space among them. */
const PLAIN_KEY = /^[\x21-\x7e]+$/u;

/** The longest base taken. */
const MOST_CHARACTERS = 2048;

/** The base's shape in words, as every sentence about it says. */
const MODEL_PROXY_RULE =
	"an Anthropic-messages base written as https://HOST or https://HOST/PATH, its host in lower case, with no port, user, query, fragment or closing slash";

/**
 * Whether `value` is a base in the shape read: one a URL parser hands
 * back letter for letter, so nothing in it reads otherwise to the
 * program that sends the key than to the person who wrote it.
 */
function isModelProxy(value: unknown): value is string {
	if (typeof value !== "string" || value.length > MOST_CHARACTERS) return false;
	if (!value.startsWith("https://") || value.endsWith("/")) return false;
	// A closing ? or # parses as no query and no fragment, and would
	// be sent on as written, before the path each request adds.
	if (/[?#]/u.test(value)) return false;
	let url: URL;
	try {
		url = new URL(value);
	} catch {
		return false;
	}
	const plain =
		url.username === "" &&
		url.password === "" &&
		url.port === "" &&
		url.search === "" &&
		url.hash === "";
	return plain && (url.pathname === "/" ? url.origin : url.href) === value;
}

/** `modelProxy` as `section` tells it, untold where it names none. */
function modelProxyIn(section: Record<string, unknown>): KeyRead<string> {
	if (Object.keys(section).some((key) => meant(KEY, key))) {
		return { ok: false };
	}
	const { modelProxy } = section;
	if (modelProxy === undefined) return { ok: true, value: undefined };
	return isModelProxy(modelProxy)
		? { ok: true, value: modelProxy }
		: { ok: false };
}

/** A refusal in the soak's words for one asked wrongly. */
function usage(said: string): Error {
	return new Error(`usage: ${said}`);
}

/** The base `loaded` names, or the refusal that says why it names none. */
function baseOf(loaded: ConfigLoadResult): string {
	const told = settledOne(loaded, modelProxyIn);
	if (told.value !== undefined) return told.value;
	if (told.unread === undefined) {
		throw usage(
			`--real needs the base it sends each request to, and ${loaded.path} names none: set sections.workplace.${KEY} there to ${MODEL_PROXY_RULE}`,
		);
	}
	const why = strayed(loaded)
		? STRAYED
		: `${whyKeyUnread(told.unread, KEY, MODEL_PROXY_RULE, loaded.path)}. Mend it there, then run again.`;
	throw usage(`--real can't tell where to send its requests: ${why}`);
}

/**
 * How many key variables `section` names that the host, which `took`
 * the rest, won't take, or that it names them in no shape the host
 * reads: a section or a list that is none. Told by counting alone
 * and by the host's rules for a name, in one line for them all where
 * the host says a line for each, and quoting none, as the host quotes
 * none: the slip that leaves a slice with no key is a key written
 * where its variable's name goes.
 * The harness's own variable and a name written twice are no slip,
 * and aren't counted.
 */
function untaken(section: unknown, took: readonly string[]): string {
	if (section === undefined) return "";
	if (!isRecord(section)) {
		return "is written as no object, the one shape the host reads it in, so no variable it names is looked in";
	}
	const named = section.keyVariables;
	if (named === undefined) return "";
	if (!Array.isArray(named)) {
		return "names its keyVariables in no shape the host reads, a list of variables' names, so none of them is looked in";
	}
	const written = new Set(
		named.filter((name: unknown) => name !== OWN_KEY_VARIABLE),
	);
	const refused = written.size - took.length;
	if (refused <= 0) return "";
	const those = refused === 1 ? "it isn't" : "they aren't";
	return `names ${refused} in keyVariables that the host won't take, so ${those} looked in: each name there is to be a variable's, not one of the harness's own, which start PI_, and to say it holds a credential, as one ending _KEY or TOKEN does, never a key itself`;
}

/**
 * The key `env` holds for the machine `loaded` describes, as its host
 * reads one, or the refusal naming where it looked and that the host
 * section names variables the host won't take, where it does.
 */
function keyOf(
	env: Readonly<Record<string, string | undefined>>,
	loaded: ConfigLoadResult,
): string {
	const section = loaded.ok ? loaded.config.sections[HOST_SECTION] : undefined;
	const { settings } = readHostSection(section);
	const key = inheritedKey(env, settings.keyVariables);
	const names = [
		OWN_KEY_VARIABLE,
		`a bearer in ${AUTH_HEADER_VARIABLE}`,
		...settings.keyVariables,
	].join(" or ");
	if (key !== undefined) {
		if (PLAIN_KEY.test(key)) return key;
		// A line break is refused by what sends the request, in words
		// that quote the key; a space or a letter of another script is
		// sent, and is a slip in what was released all the same.
		throw usage(
			`--real holds a key, in the first of ${names} to hold one, that is no single line of plain characters: a line break, a space or a character no key holds is inside it, as when more than the key was released. Release the key alone there, as one line.`,
		);
	}
	const slip = untaken(section, settings.keyVariables);
	const unread =
		slip === ""
			? ""
			: ` The ${HOST_SECTION} section of ${loaded.path} ${slip}. Mend it there.`;
	// A host with no key in its environment runs the launcher's command
	// for one, which a test's gate doesn't: where the machine names
	// one the host takes, read by the host's own reader, the refusal
	// says where a key comes from, never the command.
	const byCommand =
		settledTokenCommand(loaded).value === undefined
			? ""
			: ` A host on this machine gets one by the command sections.workplace.tokenCommand names in ${loaded.path}.`;
	throw usage(
		`--real needs the key its requests carry, in ${names}, as the key itself and not a command for one: release it to this command, never to a file.${byCommand}${unread}`,
	);
}

/**
 * Where a slice on `model` sends its requests and with which key, by
 * the slice's environment `env` and the home folder's own config as
 * `own` loads it. Throws the soak's usage refusal, ending by what
 * mends it, where the machine names no base, names one that can't be
 * read or holds no key, or where a stand-in is named in another shape
 * than a port on this machine.
 */
export function upstreamOf(
	model: string,
	env: Readonly<Record<string, string | undefined>>,
	own: () => ConfigLoadResult,
): Upstream {
	const standIn = env[STAND_IN_VARIABLE];
	if (standIn !== undefined) {
		if (!STAND_IN.test(standIn)) {
			throw usage(
				`${STAND_IN_VARIABLE} names a stand-in only as http://127.0.0.1:PORT: name it so, or unset it`,
			);
		}
		return { baseUrl: standIn, key: STAND_IN_KEY, model };
	}
	const loaded = own();
	return { baseUrl: baseOf(loaded), key: keyOf(env, loaded), model };
}
