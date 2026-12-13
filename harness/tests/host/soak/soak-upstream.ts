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
 * The key is the one the machine's host hands its conversations: the
 * first set of the variables the same config's host section names
 * (`keyVariables`), then the harness's own. It comes from the slice's
 * own environment and is never written anywhere.
 *
 * A test stands the script's own model in for the upstream by naming a
 * port on this machine's loopback in {@link STAND_IN_VARIABLE}. A
 * stand-in is sent a made-up key, never the environment's, and asks
 * nothing of the machine's config.
 */
import { keyVariablesOf } from "../../../host/engine/budget-keys.ts";
import {
	HOST_SECTION,
	readHostSection,
} from "../../../host/service/settings.ts";
import type { ConfigLoadResult } from "../../../lib/internal/config/loader.ts";
import {
	STRAYED,
	strayed,
} from "../../../lib/internal/workplace/own-config.ts";
import {
	type KeyRead,
	meant,
	settledOne,
	whyKeyUnread,
} from "../../../lib/internal/workplace/workplace.ts";
import type { Upstream } from "./soak-real.ts";

/** The key the base is told by, in the workplace section. */
const KEY = "modelProxy";

/** The variable a test names a stand-in for the upstream in. */
export const STAND_IN_VARIABLE = "PI_SOAK_STAND_IN";

/** A stand-in's only shape: a port on this machine's loopback. */
const STAND_IN = /^http:\/\/127\.0\.0\.1:\d{1,5}$/u;

/** The key a stand-in is sent, which opens nothing. */
const STAND_IN_KEY = "stand-in-key";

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

/** The key `env` holds for the machine `loaded` describes, or the refusal naming where it looked. */
function keyOf(
	env: Readonly<Record<string, string | undefined>>,
	loaded: ConfigLoadResult,
): string {
	const section = loaded.ok ? loaded.config.sections[HOST_SECTION] : undefined;
	const names = keyVariablesOf(readHostSection(section).settings.keyVariables);
	for (const name of names) {
		const key = env[name];
		if (key) return key;
	}
	throw usage(
		`--real needs the key its requests carry, in ${names.join(" or ")}: release it to this command, never to a file`,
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
