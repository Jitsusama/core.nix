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
import {
	gatewayKey,
	type ToldCommand,
} from "../../../host/service/gateway-key.ts";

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

	// Said as the command's, so a line it prints doesn't stand as the
	// host's own words where a model reads the failure.
	it("says the command's own last line, as the command's, where it fails saying one", async () => {
		const key = await keyBy(
			'console.error("first");\nconsole.error("sign in to skiff again");\nprocess.exit(3);\n',
		);
		expect(await failureOf(key)).toBe(
			"Gateway key could not be resolved: the launcher's command said: sign in to skiff again",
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

	// A usage line says the command back from the word that names the
	// tool, by its own name: here the script node runs, as a launcher
	// run through another program says itself and never that program.
	// The fixed words keep it from a request's failure.
	it("keeps back a last line that says the command back from one of its words on", async () => {
		const key = await keyBy(
			'import { basename } from "node:path";\nconsole.error("usage: " + [basename(process.argv[1]), ...process.argv.slice(2)].join(" "));\nprocess.exit(2);\n',
			"--as=osprey@shoal",
		);
		const failed = await failureOf(key);
		expect(failed).not.toContain("osprey@shoal");
		expect(failed).toContain(
			"names, ended 2 and its last line is kept from here, since it runs long, isn't plain or says the command's words back; run it by hand as the host's user to see",
		);
	});

	// The command's last word alone is no usage line: a cure often
	// names it.
	it("carries a last line that holds the command's last word alone", async () => {
		const key = await keyBy(
			'console.error("sign in, then pass --cached");\nprocess.exit(3);\n',
			"--login",
			"--cached",
		);
		expect(await failureOf(key)).toBe(
			"Gateway key could not be resolved: the launcher's command said: sign in, then pass --cached",
		);
	});

	// A cure that names the command's words in another order, or with
	// its own between them, is no usage line: kept back, a command of
	// few words would lose the one line that mends it.
	it("carries a last line that holds every word of the command out of their row", async () => {
		const key = await keyBy(
			'import { basename } from "node:path";\nconsole.error("sign in: " + basename(process.argv[1]) + " --login, then " + process.argv[2]);\nprocess.exit(3);\n',
			"--cached",
		);
		expect(await failureOf(key)).toBe(
			"Gateway key could not be resolved: the launcher's command said: sign in: print-key.mjs --login, then --cached",
		);
	});

	// A line that moves the cursor, rings, turns the text's direction
	// or opens a line of its own would be written into a journal and a
	// model's turn as the command sent it.
	it.each([
		["an escape", "\\u001b[2J"],
		["a delete", "\\u007f"],
		["a control past the first set", "\\u0085"],
		["a turn of the text's direction", "\\u202e"],
		["a line separator", "\\u2028"],
		["a character of no script", "\\ue000"],
	])(
		"keeps back a last line that holds %s, which no plain line has",
		async (_what, character) => {
			const key = await keyBy(
				`console.error("sign in ${character}again");\nprocess.exit(3);\n`,
			);
			const failed = await failureOf(key);
			expect(failed).not.toContain("again");
			expect(failed).toContain("ended 3 and its last line is kept from here");
		},
	);

	it("carries a last line that holds a tab, read as a blank", async () => {
		const key = await keyBy(
			'console.error("skiff:\\tsign in again");\nprocess.exit(3);\n',
		);
		expect(await failureOf(key)).toBe(
			"Gateway key could not be resolved: the launcher's command said: skiff: sign in again",
		);
	});

	it("carries a last line that names only some of the command's words", async () => {
		const key = await keyBy(
			'console.error("sign in with skiff --login");\nprocess.exit(3);\n',
			"--login",
			"--cached",
		);
		expect(await failureOf(key)).toBe(
			"Gateway key could not be resolved: the launcher's command said: sign in with skiff --login",
		);
	});

	it("keeps back a last line that runs past two hundred characters", async () => {
		const key = await keyBy(
			'console.error("x".repeat(201));\nprocess.exit(3);\n',
		);
		const failed = await failureOf(key);
		expect(failed).not.toContain("x".repeat(40));
		expect(failed).toContain("ended 3 and its last line is kept from here");
	});

	it("carries a last line of two hundred characters whole", async () => {
		const key = await keyBy(
			'console.error("x".repeat(200));\nprocess.exit(3);\n',
		);
		expect(await failureOf(key)).toBe(
			`Gateway key could not be resolved: the launcher's command said: ${"x".repeat(200)}`,
		);
	});

	// A line said before the wait would otherwise stand for the whole
	// failure, and nothing would say the command ran out of time. The
	// limit is three seconds, not a fraction of one, since the node it
	// stops must have started and said its line first, on a machine
	// that may be busy; and the case is given fifteen, since the three
	// it always spends leave little of vitest's own five for the stop
	// to land in.
	it("says a command was stopped for running long, with the last line it had said", async () => {
		const key = await keyWithin(
			3000,
			'console.error("waiting on the daemon");\nsetInterval(() => {}, 1000);\n',
		);
		expect(await failureOf(key)).toContain(
			"names, was stopped after 3 seconds saying last: waiting on the daemon; run it by hand as the host's user to see",
		);
	}, 15_000);

	// Node stops a command that prints past what it reads, and doesn't
	// mark it killed as it does one that ran long: it says its own code.
	it("says a command stopped for printing too much ended so, never that it ran long", async () => {
		const key = await keyBy(
			'process.stdout.write("x".repeat(4 * 1024 * 1024));\nsetInterval(() => {}, 1000);\n',
		);
		const failed = await failureOf(key);
		expect(failed).not.toContain("was stopped after");
		expect(failed).toContain(
			"names, ended ERR_CHILD_PROCESS_STDIO_MAXBUFFER and said nothing of why",
		);
	});

	// A command told after the start is read again until it prints a
	// key, so one named wrongly is mended in the config alone. What it
	// prints is no key until the gateway takes it: one that printed
	// something else is kept only until the gateway refuses that, and
	// the config is asked again then.
	it("asks for a command told late at each resolve until one prints, keeps that one, and asks again once the gateway refuses what it printed", async () => {
		const program = join(dir, "print-key.mjs");
		await writeFile(program, 'console.log("the-key");\n');
		const wrong = join(dir, "print-usage.mjs");
		await writeFile(wrong, 'console.log("usage: skiff print-key");\n');
		const tellings: ToldCommand[] = [
			{},
			{ command: [join(dir, "never-there")] },
			{ command: [process.execPath, wrong] },
			{ command: [process.execPath, program] },
		];
		let asked = 0;
		const key = gatewayKey({
			env: {},
			stampFile: join(dir, "expires_at"),
			toldNow: () => tellings[asked++] ?? { command: [join(dir, "osprey")] },
		});

		expect(await failureOf(key)).toContain(
			"the host reads it at its next request",
		);
		expect(await failureOf(key)).toContain(
			"wasn't found by the host; mend the program's name there, which the host reads at its next request and needs no restart for, or mend the host's PATH and restart the host",
		);
		expect(await key.current()).toBe("usage: skiff print-key");
		expect(
			await key.current(),
			"the command that printed is kept while nothing refuses it",
		).toBe("usage: skiff print-key");
		expect(asked).toBe(3);
		key.refused();
		expect(
			await key.current(),
			"the config is asked again once the gateway refuses what was printed",
		).toBe("the-key");
		expect(await key.current(), "and the command it then tells is kept").toBe(
			"the-key",
		);
		expect(asked).toBe(4);
	});

	it("says a command told as the host started and not found waits for a restart", async () => {
		const key = gatewayKey({
			env: {},
			tokenCommand: [join(dir, "never-there")],
			stampFile: join(dir, "expires_at"),
			toldNow: () => {
				throw new Error("a host told a command as it starts asks for no other");
			},
		});

		expect(await failureOf(key)).toContain(
			"wasn't found by the host; mend the program's name there or the host's PATH, and restart the host",
		);
		key.refused();
		expect(
			await failureOf(key),
			"a refusal sends such a host to its config for no other",
		).toContain("and restart the host");
	});

	it("says the same of a command that ends well and prints no key", async () => {
		const key = await keyBy("");
		await expect(key.current()).rejects.toThrow(
			"names, printed no key and said nothing of why; run it by hand as the host's user to see",
		);
	});
});
