/**
 * What a reader keeps of a text its parse scrubbed: the value it read
 * as, only while the credentials known are those it was scrubbed by.
 * A value kept from before a credential was learnt still shows it.
 * Each credential is made as its case runs, so the repository holds
 * none.
 */
import { randomBytes } from "node:crypto";
import { describe, expect, it } from "vitest";
import { rereadsScrubbed } from "../../../../lib/internal/secrets/scrubbed-reread.ts";
import {
	knownSecrets,
	scrubbedMark,
	scrubSecrets,
} from "../../../../lib/internal/secrets/secrets.ts";

const fresh = () => `z9${randomBytes(19).toString("hex")}`;
const KESTRELS = scrubbedMark("KESTREL_TOKEN");

/** A reader of a line by `env`'s credentials, and how many texts it has parsed. */
function counted(env: NodeJS.ProcessEnv) {
	let parses = 0;
	const read = rereadsScrubbed((text: string) => {
		parses += 1;
		return { line: scrubSecrets(text, knownSecrets(env)).text };
	}, env);
	return { read, parses: () => parses };
}

describe("a scrubbed text read again", () => {
	it("reads as the value it was, while the credentials known stand", () => {
		const env = { KESTREL_TOKEN: fresh(), SKIFF_HOME: "/home/skiff" };
		const text = `sends ${env.KESTREL_TOKEN}`;
		const { read, parses } = counted(env);
		const weighed = read(text, read(text));

		env.SKIFF_HOME = "/home/tern";
		const again = read(text, weighed);

		expect(weighed).toEqual({ line: `sends ${KESTRELS}` });
		expect(again).toBe(weighed);
		expect(parses()).toBe(2);
	});

	it("is scrubbed again, where a credential was learnt since", () => {
		const token = fresh();
		const env: NodeJS.ProcessEnv = {};
		const text = `sends ${token}`;
		const { read } = counted(env);
		const weighed = read(text, read(text));

		env.KESTREL_TOKEN = token;
		const anew = read(text, weighed);

		expect(weighed).toEqual({ line: text });
		expect(anew).toEqual({ line: `sends ${KESTRELS}` });
		expect(read(text, anew)).toBe(anew);
	});

	it("is scrubbed again, where a credential changed or was dropped", () => {
		const token = fresh();
		const env: NodeJS.ProcessEnv = { KESTREL_TOKEN: token };
		const text = `sends ${token}`;
		const { read } = counted(env);
		const weighed = read(text, read(text));

		env.KESTREL_TOKEN = fresh();
		const changed = read(text, weighed);
		delete env.KESTREL_TOKEN;
		const dropped = read(text, changed);

		expect(weighed).toEqual({ line: `sends ${KESTRELS}` });
		expect(changed).toEqual({ line: text });
		expect(changed).not.toBe(weighed);
		expect(dropped).toEqual({ line: text });
		expect(dropped).not.toBe(changed);
	});
});
