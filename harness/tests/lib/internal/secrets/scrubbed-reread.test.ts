/**
 * What a reader keeps of a text its parse scrubbed: the value it read
 * as, only while the credentials known are those it was scrubbed by.
 * A value kept from before a credential was learnt still shows it.
 * Each credential is made as its case runs, so the repository holds
 * none.
 */
import { randomBytes } from "node:crypto";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	rereadsScrubbed,
	scrubbedFiles,
} from "../../../../lib/internal/secrets/scrubbed-reread.ts";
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

describe("a folder's files whose parse scrubs", () => {
	let dir: string;
	const scrubbedBy = (env: NodeJS.ProcessEnv) =>
		scrubbedFiles(
			(text: string) => ({ line: scrubSecrets(text, knownSecrets(env)).text }),
			env,
		);

	beforeEach(() => {
		dir = mkdtempSync(join(tmpdir(), "scrubbed-files-"));
	});

	afterEach(() => {
		rmSync(dir, { recursive: true, force: true });
	});

	it("reads one scrubbed, on the thread and off it, as the value it was", async () => {
		const env = { KESTREL_TOKEN: fresh() };
		const path = join(dir, "one.txt");
		writeFileSync(path, `sends ${env.KESTREL_TOKEN}`);
		const files = scrubbedBy(env);

		const weighed = files.read(path, files.read(path));
		const off = await files.readOff(path, weighed);

		expect(weighed).toEqual({ line: `sends ${KESTRELS}` });
		expect(off).toBe(weighed);
	});

	it("reads a file gone as nothing", async () => {
		const files = scrubbedBy({});

		expect(files.read(join(dir, "gone.txt"))).toBeUndefined();
		expect(await files.readOff(join(dir, "gone.txt"))).toBeUndefined();
	});

	it("says what its parses go by: other once a credential is learnt, changed or dropped", () => {
		const env: NodeJS.ProcessEnv = { SKIFF_HOME: "/home/skiff" };
		const files = scrubbedBy(env);
		const said = [files.by()];

		env.SKIFF_HOME = "/home/tern";
		said.push(files.by());
		env.KESTREL_TOKEN = fresh();
		said.push(files.by());
		env.KESTREL_TOKEN = fresh();
		said.push(files.by());
		delete env.KESTREL_TOKEN;
		said.push(files.by());

		expect(said[1], "no credential moved").toBe(said[0]);
		expect(new Set(said.slice(1, 4)).size, "each credential its own").toBe(3);
		expect(said[4], "as before one was learnt").toBe(said[0]);
	});
});

describe("the files one ask of a folder reads", () => {
	let dir: string;
	/** An environment of `vars` that counts each listing of its names. */
	const counting = (vars: NodeJS.ProcessEnv) => {
		let listings = 0;
		const env = new Proxy(vars, {
			ownKeys(target) {
				listings += 1;
				return Reflect.ownKeys(target);
			},
		});
		return { env, listings: () => listings };
	};
	/** Files whose parse scrubs by whatever listing its work shares. */
	const sharing = (env: NodeJS.ProcessEnv) =>
		scrubbedFiles((text: string) => ({ line: scrubSecrets(text).text }), env);
	const laid = (name: string, words: string) => {
		const path = join(dir, name);
		writeFileSync(path, words);
		return path;
	};

	beforeEach(() => {
		dir = mkdtempSync(join(tmpdir(), "scrubbed-ask-"));
	});

	afterEach(() => {
		rmSync(dir, { recursive: true, force: true });
	});

	it("go by the one listing the ask took, handed what it said", async () => {
		const token = fresh();
		const { env, listings } = counting({ KESTREL_TOKEN: token });
		const files = sharing(env);
		const paths = ["a.txt", "b.txt", "c.txt"].map((name) =>
			laid(name, `${name} sends ${token}`),
		);

		const by = files.by();
		const first = files.read(paths[0] ?? "", undefined, by);
		const read = [
			files.read(paths[0] ?? "", first, by),
			await files.readOff(paths[1] ?? "", undefined, by),
			files.read(paths[2] ?? "", undefined, by),
		];

		expect(read).toEqual([
			first,
			{ line: `b.txt sends ${KESTRELS}` },
			{ line: `c.txt sends ${KESTRELS}` },
		]);
		expect(listings(), "listings of the environment's names").toBe(1);
	});

	it("list for themselves where no ask's word is handed, so a credential learnt since is hidden", () => {
		const token = fresh();
		const { env, listings } = counting({});
		const files = sharing(env);
		const path = laid("a.txt", `sends ${token}`);
		files.by();

		env.KESTREL_TOKEN = token;

		expect(files.read(path)).toEqual({ line: `sends ${KESTRELS}` });
		expect(listings(), "the ask's, and the read's own").toBe(2);
	});

	it("list for themselves where the word handed is an ask's before the last", async () => {
		const token = fresh();
		const { env } = counting({});
		const files = sharing(env);
		const path = laid("a.txt", `sends ${token}`);
		const before = files.by();
		// Read off the thread for the first ask, and landing after the next.
		const landing = files.readOff(path, undefined, before);

		env.OSPREY_TOKEN = fresh();
		files.by();
		// Learnt after the last ask listed: only a read's own listing holds it.
		env.KESTREL_TOKEN = token;

		expect(files.read(path, undefined, before)).toEqual({
			line: `sends ${KESTRELS}`,
		});
		expect(await landing).toEqual({ line: `sends ${KESTRELS}` });
	});

	it("show a credential learnt while their ask is under way, which the next ask's word tells", () => {
		const token = fresh();
		const { env } = counting({});
		const files = sharing(env);
		const path = laid("a.txt", `sends ${token}`);
		const by = files.by();

		env.KESTREL_TOKEN = token;
		const under = files.read(path, undefined, by);
		const next = files.by();

		expect(under, "read by the listing its ask took").toEqual({
			line: `sends ${token}`,
		});
		expect(next, "so a folder lets go what it kept").not.toBe(by);
		expect(files.read(path, under, next)).toEqual({
			line: `sends ${KESTRELS}`,
		});
	});
});
