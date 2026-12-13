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
		const program = join(dir, "print-key.mjs");
		await writeFile(program, script);
		return gatewayKey({
			env: {},
			tokenCommand: [process.execPath, program, ...words],
			stampFile: join(dir, "expires_at"),
		});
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

	it("says the same of a command that ends well and prints no key", async () => {
		const key = await keyBy("");
		await expect(key.current()).rejects.toThrow(
			"names, printed no key and said nothing of why; run it by hand as the host's user to see",
		);
	});
});
