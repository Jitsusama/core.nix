/**
 * The host's key as the launcher's command gives it: the command the
 * machine's config names is run as it is written, by no shell, and one
 * that ends badly without a word says its program and the setting that
 * names it, never its other words. Each case starts a program, so the
 * file runs alone (vitest.config.ts, PROCESS_TESTS), and the one case
 * of a host's start that needs a command to print is held here too.
 */
import { existsSync } from "node:fs";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
	gatewayKey,
	type ToldCommand,
} from "../../../host/service/gateway-key.ts";
import {
	commandToldLate,
	hostStart,
	keyRefusedLate,
} from "../../../host/service/settings.ts";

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

	// A command of its program and one word says itself back only
	// whole, from the program's own name on.
	it("keeps back a last line that says a command of two words back whole", async () => {
		const key = await keyBy(
			'import { basename } from "node:path";\nconsole.error("usage: " + basename(process.execPath) + " " + process.argv[1]);\nprocess.exit(2);\n',
		);
		const failed = await failureOf(key);
		expect(failed).not.toContain("print-key.mjs");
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
	// one word of something else is kept only until the gateway
	// refuses that, and the config is asked again then. One that
	// printed its usage is never kept: no gateway would be asked.
	it("asks for a command told late at each resolve until one prints, keeps that one, and asks again once the gateway refuses what it printed", async () => {
		const program = join(dir, "print-key.mjs");
		await writeFile(program, 'console.log("the-key");\n');
		const usage = join(dir, "print-usage.mjs");
		await writeFile(usage, 'console.log("usage: skiff print-key");\n');
		const wrong = join(dir, "print-other.mjs");
		await writeFile(wrong, 'console.log("not-the-key");\n');
		const tellings: ToldCommand[] = [
			{},
			{ command: [join(dir, "never-there")] },
			{ command: [process.execPath, usage] },
			{ command: [process.execPath, wrong] },
			{ command: [process.execPath, program] },
		];
		let asked = 0;
		let letGo = 0;
		const key = gatewayKey({
			env: {},
			stampFile: join(dir, "expires_at"),
			toldNow: () => tellings[asked++] ?? { command: [join(dir, "osprey")] },
			refusedLate: () => letGo++,
		});

		expect(await failureOf(key)).toContain(
			"the host reads it at its next request",
		);
		expect(await failureOf(key)).toContain(
			"wasn't found by the host; mend the program's name there, which the host reads at its next request and needs no restart for, or mend the host's PATH and restart the host",
		);
		expect(
			await failureOf(key),
			"a command that printed its usage is told so and not kept",
		).toContain(
			"names, printed more than a key, which is one word of plain ASCII characters, and said nothing of why; run it by hand as the host's user to see",
		);
		expect(await key.current()).toBe("not-the-key");
		expect(
			await key.current(),
			"the command that printed is kept while nothing refuses it",
		).toBe("not-the-key");
		expect(asked).toBe(4);
		expect(letGo, "nothing is let go while nothing refuses").toBe(0);
		key.refused();
		key.refused();
		expect(letGo, "a command is let go once, however many refuse").toBe(1);
		expect(
			await key.current(),
			"the config is asked again once the gateway refuses what was printed",
		).toBe("the-key");
		expect(await key.current(), "and the command it then tells is kept").toBe(
			"the-key",
		);
		expect(asked).toBe(5);
	});

	// A kept command that fails brings no key the gateway could
	// refuse, so nothing else would send the host to its config: one
	// that printed a key once and prints its sign-in words since would
	// be the host's until it restarts.
	it("lets a command told late go once it fails, and asks the config at the next resolve", async () => {
		const signedIn = join(dir, "signed-in");
		const flaky = join(dir, "print-if-signed-in.mjs");
		await writeFile(
			flaky,
			'import { existsSync } from "node:fs";\nconsole.log(existsSync(process.argv[2]) ? "tern-key" : "Not signed in");\n',
		);
		const program = join(dir, "print-key.mjs");
		await writeFile(program, 'console.log("the-key");\n');
		const tellings: ToldCommand[] = [
			{ command: [process.execPath, flaky, signedIn] },
			{ command: [process.execPath, program] },
		];
		let asked = 0;
		let letGo = 0;
		const key = gatewayKey({
			env: {},
			stampFile: join(dir, "expires_at"),
			toldNow: () => tellings[asked++] ?? { command: [join(dir, "osprey")] },
			refusedLate: () => letGo++,
		});
		await writeFile(signedIn, "");
		expect(await key.current()).toBe("tern-key");
		await rm(signedIn);

		expect(
			await failureOf(key),
			"the kept command's failure is said",
		).toContain("printed more than a key");
		expect(asked, "that run asked the config for nothing").toBe(1);
		expect(
			await key.current(),
			"the config is asked at the next resolve, the command let go",
		).toBe("the-key");
		expect(asked).toBe(2);
		expect(letGo, "no refusal is said where none came").toBe(0);
	});

	/**
	 * A refusal that comes while a kept command runs again, and what
	 * the next resolve does: `stamped` has a stamp date the key, which
	 * is what would hold the key that run brings.
	 */
	async function refusedWhileItRuns(stamped: boolean) {
		const stamps = stamped
			? (["2099-01-01T00:00:00Z", "2099-01-02T00:00:00Z"] as const)
			: undefined;
		const stampFile = join(dir, "expires_at");
		if (stamps) await writeFile(stampFile, `${stamps[0]}\n`);
		const started = join(dir, "started");
		const go = join(dir, "go");
		const held = join(dir, "print-when-told.mjs");
		await writeFile(
			held,
			'import { existsSync, writeFileSync } from "node:fs";\nconst [started, go] = process.argv.slice(2);\nwriteFileSync(started, "");\nconst wait = setInterval(() => {\n\tif (!existsSync(go)) return;\n\tclearInterval(wait);\n\tconsole.log("held-key");\n}, 20);\n',
		);
		const program = join(dir, "print-key.mjs");
		await writeFile(program, 'console.log("the-key");\n');
		const tellings: ToldCommand[] = [
			{ command: [process.execPath, held, started, go] },
			{ command: [process.execPath, program] },
		];
		let asked = 0;
		const key = gatewayKey({
			env: {},
			stampFile,
			toldNow: () => tellings[asked++] ?? { command: [join(dir, "osprey")] },
		});
		await writeFile(go, "");
		expect(await key.current()).toBe("held-key");
		await rm(go);
		await rm(started);
		// A stamp written anew is what sends a host that holds a key
		// dated by one to its command again.
		if (stamps) await writeFile(stampFile, `${stamps[1]}\n`);

		const again = key.current();
		try {
			// A node started cold on a busy machine takes more than
			// the second a wait is given unasked.
			await vi.waitFor(
				() => {
					expect(existsSync(started), "the kept command runs again").toBe(true);
				},
				{ timeout: 10_000 },
			);
			key.refused();
		} finally {
			// Whatever the wait came to, the held command is let end.
			await writeFile(go, "");
		}

		expect(await again, "the run under way ends as it would").toBe("held-key");
		expect(asked, "that run asked the config for nothing").toBe(1);
		expect(
			await key.current(),
			"the config is asked at the next resolve, the refusal not lost",
		).toBe("the-key");
		expect(asked).toBe(2);
	}

	// The key a refusal names was the kept command's, whichever run of
	// it is under way: that run ending must not keep the command on,
	// nor the key it brings, which a stamp would otherwise hold.
	it(
		"lets a command told late go where the gateway refuses its key while it runs again",
		() => refusedWhileItRuns(false),
		20_000,
	);

	it(
		"lets it go so where a stamp dates its key, and holds the key that run brings no longer",
		() => refusedWhileItRuns(true),
		20_000,
	);

	// A refusal may be the gateway's of a key grown old, the command
	// right all along. The config asked then may tell none, as one
	// being rewritten does: that request fails, saying the config is
	// read at the next, and the next resolves.
	it("fails one request where the config tells no command after a refusal, and reads it again at the next", async () => {
		const program = join(dir, "print-key.mjs");
		await writeFile(program, 'console.log("the-key");\n');
		const tellings: ToldCommand[] = [
			{ command: [process.execPath, program] },
			{},
			{ command: [process.execPath, program] },
		];
		let asked = 0;
		const key = gatewayKey({
			env: {},
			stampFile: join(dir, "expires_at"),
			toldNow: () => tellings[asked++] ?? { command: [join(dir, "osprey")] },
		});
		expect(await key.current()).toBe("the-key");
		key.refused();

		expect(await failureOf(key)).toContain(
			"as the list of its words, the host reads it at its next request",
		);
		expect(await key.current()).toBe("the-key");
		expect(asked).toBe(3);
	});

	// The journal is the one record of which command a key comes from.
	// It says each refusal that lets a command go and the command read
	// after it; a command changed in one word is the same line, since
	// the journal holds no word of it, and one read back unchanged is
	// said so, which tells whoever mended it whether the mend was read.
	it("says in the host's journal each refusal of a late-told command's key, and the command read after it", async () => {
		const path = join(
			dir,
			".config",
			"pi",
			"agentic-harness.pi",
			"config.json",
		);
		await mkdir(dirname(path), { recursive: true });
		const written = (tokenCommand?: readonly string[]) =>
			writeFile(
				path,
				JSON.stringify({
					version: 1,
					sections: tokenCommand ? { workplace: { tokenCommand } } : {},
				}),
			);
		const program = join(dir, "print-key.mjs");
		await writeFile(program, 'console.log("the-key");\n');
		const wrong = join(dir, "print-other.mjs");
		await writeFile(wrong, 'console.log("not-the-key");\n');
		await written();
		const said: string[] = [];
		const start = await hostStart({
			env: { HOME: dir },
			report: (one) => said.push(one),
			path,
		});
		const key = start.engine.key;

		await written([process.execPath, wrong]);
		expect(await key.current()).toBe("not-the-key");
		key.refused();
		await written([process.execPath, program]);
		expect(await key.current()).toBe("the-key");
		key.refused();
		expect(await key.current()).toBe("the-key");

		const late = commandToldLate(process.execPath, 1, path);
		const same = commandToldLate(process.execPath, 1, path, true);
		const refused = keyRefusedLate(path);
		expect(said.slice(2)).toEqual([late, refused, late, refused, same]);
		expect(same).toContain(
			"and 1 word after it, word for word the command the refusal let go. The host started told none",
		);
		expect(late).not.toContain("word for word");
		expect(refused).toBe(
			`A request's error named a 401, which the host reads as the gateway refusing the key the launcher's command ${path} names printed. The host started told none, so it lets that command go and reads ${path} again at its next request: a command named wrongly is mended there with no restart, and one named rightly is kept again once it prints a key. A request still out with an older key says this once more as its own refusal comes.`,
		);
		expect(said.join("\n")).not.toContain("print-");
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
		).toContain(
			"wasn't found by the host; mend the program's name there or the host's PATH, and restart the host",
		);
	});

	it("says the same of a command that ends well and prints no key", async () => {
		const key = await keyBy("");
		await expect(key.current()).rejects.toThrow(
			"names, printed no key and said nothing of why; run it by hand as the host's user to see",
		);
	});

	// A request would carry such a print in a header its sender
	// refuses before the gateway is asked: no refusal would come, and
	// a command told late that printed it would be kept.
	it.each([
		["a blank inside", "usage: skiff print-key", "skiff"],
		["a second line", "skiff\\n  print-key", "skiff"],
		["an escape", "sk\\u001b[2Jiff-osprey", "iff-osprey"],
		["a line separator", "sk\\u2028iff-osprey", "iff-osprey"],
		["a letter past ASCII", "sk\\u00e9ff-tern", "ff-tern"],
		["a letter no header carries", "skiff-tern\\u0142", "skiff-tern"],
	])(
		"takes for no key what a command prints with %s, and hands on none of it",
		async (_what, printed, part) => {
			const key = await keyBy(`console.log("${printed}");\n`);
			const failed = await failureOf(key);
			expect(failed).not.toContain(part);
			expect(failed).toContain(
				"names, printed more than a key, which is one word of plain ASCII characters, and said nothing of why; run it by hand as the host's user to see",
			);
		},
	);

	// A launcher signed out often ends well, its words on both
	// streams: the line it said of itself alone would name no fault
	// of the print, which is the fault the host stopped on.
	it("says a command printed more than a key before the line it said of itself", async () => {
		const key = await keyBy(
			'console.error("sign in to skiff again");\nconsole.log("Not signed in");\n',
		);
		const failed = await failureOf(key);
		expect(failed).toContain(
			"names, printed more than a key, which is one word of plain ASCII characters, saying last: sign in to skiff again; run it by hand as the host's user to see",
		);
		expect(failed).not.toContain("Not signed");
	});
});
