/**
 * How the environment's credentials are listed: by its names, with a
 * value read only where its name says it is a credential, and once for
 * a piece of work of many scrubs rather than once a scrub. Each
 * credential is made as its case runs, so the repository holds none.
 */
import { randomBytes } from "node:crypto";
import { describe, expect, expectTypeOf, it } from "vitest";
import {
	knownSecrets,
	scrubbedMark,
	scrubSecrets,
	withSecretsListedOnce,
} from "../../../../lib/internal/secrets/secrets.ts";

const fresh = () => `z9${randomBytes(19).toString("hex")}`;
const KESTRELS = scrubbedMark("KESTREL_TOKEN");
const OSPREYS = scrubbedMark("OSPREY_TOKEN");

/** An environment that says how often it was listed and which values were read. */
function counted(held: Record<string, string>) {
	const read: string[] = [];
	let listings = 0;
	const env = new Proxy(held, {
		get(target, name) {
			if (typeof name === "string") read.push(name);
			return Reflect.get(target, name);
		},
		ownKeys(target) {
			listings += 1;
			return Reflect.ownKeys(target);
		},
	});
	return { env, read, listings: () => listings };
}

describe("the environment's credentials, listed", () => {
	it("reads no variable's value but one whose name says it is a credential", () => {
		const token = fresh();
		const { env, read } = counted({
			HOME: "/home/kestrel",
			PATH: "/bin:/usr/bin",
			KESTREL_TOKEN: token,
			XDG_DATA_DIRS: "/usr/share",
		});

		const known = knownSecrets(env);

		expect(known).toEqual([{ name: "KESTREL_TOKEN", value: token }]);
		expect(read).toEqual(["KESTREL_TOKEN"]);
	});

	it("names each word of a value that could be one, the longest first", () => {
		const [short, long] = [fresh(), `${fresh()}${fresh()}`];

		const known = knownSecrets({ OSPREY_SECRET: `${short} ${long}` });

		expect(known.map((one) => one.value)).toEqual([
			`${short} ${long}`,
			long,
			short,
		]);
	});
});

describe("one listing for a piece of work", () => {
	it("serves every scrub in it that names no credentials of its own", () => {
		const token = fresh();
		const { env, listings } = counted({ KESTREL_TOKEN: token });

		const texts = withSecretsListedOnce(
			() => [
				scrubSecrets(`landed with ${token}`).text,
				scrubSecrets(`now ${token}`).text,
				scrubSecrets("waiting on nothing").text,
			],
			env,
		);

		expect(listings()).toBe(1);
		expect(texts).toEqual([
			`landed with ${KESTRELS}`,
			`now ${KESTRELS}`,
			"waiting on nothing",
		]);
	});

	it("is the outer work's listing in work begun inside it", () => {
		const token = fresh();
		const { env, listings } = counted({ KESTREL_TOKEN: token });

		const text = withSecretsListedOnce(
			() => withSecretsListedOnce(() => scrubSecrets(token).text, {}),
			env,
		);

		expect(listings()).toBe(1);
		expect(text).toBe(KESTRELS);
	});

	it("is listed afresh for the next work, so a credential set since is hidden", () => {
		const [first, second] = [fresh(), fresh()];
		const held: Record<string, string> = { KESTREL_TOKEN: first };
		const scrubbed = () =>
			withSecretsListedOnce(
				() => scrubSecrets(`${first} ${second}`).text,
				held,
			);

		const before = scrubbed();
		held.OSPREY_TOKEN = second;

		expect(before).toBe(`${KESTRELS} ${second}`);
		expect(scrubbed()).toBe(`${KESTRELS} ${OSPREYS}`);
	});

	it("ends with work that throws, so the scrub after lists for itself", () => {
		const token = fresh();
		const failing = () =>
			withSecretsListedOnce(
				() => {
					throw new Error("the work failed");
				},
				{ KESTREL_TOKEN: token },
			);

		expect(failing).toThrow("the work failed");
		expect(scrubSecrets(`said ${token}`).text).toBe(`said ${token}`);
	});

	it("refuses work that answers with something to wait for, and ends with it", () => {
		const token = fresh();
		// Asked as a caller whose work's type isn't known would ask it.
		const untyped: (work: () => unknown, env: NodeJS.ProcessEnv) => unknown =
			withSecretsListedOnce;
		const waiting = () =>
			untyped(() => Promise.resolve(scrubSecrets(token).text), {
				KESTREL_TOKEN: token,
			});

		// By its type, work that answers with a promise answers with nothing.
		type Waiting = Parameters<typeof withSecretsListedOnce<Promise<string>>>[0];
		expectTypeOf<ReturnType<Waiting>>().toBeNever();
		expect(waiting).toThrow("answers at once");
		expect(scrubSecrets(`said ${token}`).text).toBe(`said ${token}`);
	});

	it("stands until the outermost work ends, whatever ends inside it", () => {
		const token = fresh();
		const { env, listings } = counted({ KESTREL_TOKEN: token });

		const after = withSecretsListedOnce(() => {
			withSecretsListedOnce(() => scrubSecrets(token).text, {});
			return scrubSecrets(`after ${token}`).text;
		}, env);

		expect(after).toBe(`after ${KESTRELS}`);
		expect(listings()).toBe(1);
	});
});
