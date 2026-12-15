/**
 * The host's key as the launcher's command gives it: the command the
 * machine's config names is run as it is written, by no shell, and one
 * that ends badly without a word says its program and the setting that
 * names it, never its other words. Each case starts a program, so the
 * file runs alone (vitest.config.ts, PROCESS_TESTS).
 */
import { mkdtemp, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { gatewayKey } from "../../../host/service/gateway-key.ts";

describe("the host's key, resolved by the launcher's command", () => {
	let dir: string;
	beforeEach(async () => {
		dir = await mkdtemp(join(tmpdir(), "gateway-key-command-"));
	});
	afterEach(async () => {
		await rm(dir, { recursive: true, force: true });
	});

	/** A key resolved by node running `script` with `words` after it. */
	async function keyBy(script: string, ...words: string[]) {
		return keyWithin(undefined, script, ...words);
	}

	/** The same, the command given `withinMs` to end where one is told. */
	async function keyWithin(
		withinMs: number | undefined,
		script: string,
		...words: string[]
	) {
		const program = join(dir, "print-key.mjs");
		await writeFile(program, script);
		return gatewayKey({
			env: {},
			tokenCommand: [process.execPath, program, ...words],
			stampFile: join(dir, "expires_at"),
			...(withinMs === undefined ? {} : { resolveWithinMs: withinMs }),
		});
	}

	/** What a failed resolve of `key` says. */
	function failureOf(key: { current(): Promise<string> }): Promise<string> {
		return key.current().then(
			() => "resolved",
			(error: Error) => error.message,
		);
	}

	it("runs the command it is told as it is written, by no shell", async () => {
		const key = await keyBy(
			'console.log(process.argv.slice(2).join("|"));\n',
			"--cached",
			"as=$HOME",
		);
		expect(await key.current()).toBe("--cached|as=$HOME");
	});

	it("says the command's own last line where it fails saying one", async () => {
		const key = await keyBy(
			'console.error("first");\nconsole.error("sign in to skiff again");\nprocess.exit(3);\n',
		);
		await expect(key.current()).rejects.toThrow(
			"Gateway key could not be resolved: sign in to skiff again",
		);
	});

	// Node's own words for a failed command hold every word of it, which
	// a request's failure would carry to where a model reads them.
	it("says its program and the setting, never its words, where it ends badly without a word", async () => {
		const key = await keyBy("process.exit(3);\n", "--as=osprey@shoal");
		const failed = await key.current().then(
			() => "resolved",
			(error: Error) => error.message,
		);
		expect(failed).toBe(
			`Gateway key could not be resolved: the launcher's command (${process.execPath}), which tokenCommand in the workplace section of this machine's package config names, ended 3 and said nothing of why; run it by hand as the host's user to see`,
		);
	});

	// A usage line says the command back whole, which the fixed words
	// keep from a request's failure.
	it("keeps back a last line that names the command by every word of it", async () => {
		const key = await keyBy(
			'console.error("usage: " + process.argv.slice(1).join(" "));\nprocess.exit(2);\n',
			"--as=osprey@shoal",
		);
		const failed = await failureOf(key);
		expect(failed).not.toContain("osprey@shoal");
		expect(failed).toContain(
			"names, ended 2 and its last line is kept from here, since it runs long, isn't plain or names the command whole; run it by hand as the host's user to see",
		);
	});

	// A line that moves the cursor or rings would be written into a
	// journal and a model's turn as the command sent it.
	it("keeps back a last line that holds a character no plain line has", async () => {
		const key = await keyBy(
			'console.error("sign in \\u001b[2Jagain");\nprocess.exit(3);\n',
		);
		const failed = await failureOf(key);
		expect(failed).not.toContain("again");
		expect(failed).toContain("ended 3 and its last line is kept from here");
	});

	it("carries a last line that names only some of the command's words", async () => {
		const key = await keyBy(
			'console.error("sign in with skiff --login");\nprocess.exit(3);\n',
			"--login",
			"--cached",
		);
		await expect(key.current()).rejects.toThrow(
			"Gateway key could not be resolved: sign in with skiff --login",
		);
	});

	it("keeps back a last line that runs past two hundred characters", async () => {
		const key = await keyBy(
			'console.error("x".repeat(201));\nprocess.exit(3);\n',
		);
		const failed = await failureOf(key);
		expect(failed).not.toContain("xxx");
		expect(failed).toContain("ended 3 and its last line is kept from here");
	});

	it("carries a last line of two hundred characters whole", async () => {
		const key = await keyBy(
			'console.error("x".repeat(200));\nprocess.exit(3);\n',
		);
		expect(await failureOf(key)).toBe(
			`Gateway key could not be resolved: ${"x".repeat(200)}`,
		);
	});

	// A line said before the wait would otherwise stand for the whole
	// failure, and nothing would say the command ran out of time.
	it("says a command was stopped for running long, with the last line it had said", async () => {
		const key = await keyWithin(
			200,
			'console.error("waiting on the daemon");\nsetInterval(() => {}, 1000);\n',
		);
		expect(await failureOf(key)).toContain(
			"names, was stopped after 0.2 seconds saying last: waiting on the daemon; run it by hand as the host's user to see",
		);
	});

	it("says the same of a command that ends well and prints no key", async () => {
		const key = await keyBy("");
		await expect(key.current()).rejects.toThrow(
			"names, printed no key and said nothing of why; run it by hand as the host's user to see",
		);
	});
});
