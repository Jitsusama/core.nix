/**
 * The host's key as the launcher's command gives it: the command the
 * machine's config names is run as it is written, by no shell, and one
 * that ends badly without a word says its program and the setting that
 * names it, never its other words. Each case starts a program, so the
 * file runs alone (vitest.config.ts, PROCESS_TESTS), and the one case
 * of a host's start that needs a command to print is held here too.
 */
import { existsSync } from "node:fs";
import { mkdir, mkdtemp, rm, symlink, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
	gatewayKey,
	type ToldCommand,
} from "../../../host/service/gateway-key.ts";
import { reportToJournal } from "../../../host/service/run.ts";
import {
	commandToldLate,
	hostStart,
	keyFailedLate,
	keyGaveNone,
	keyRefusedLate,
	noneToldLate,
} from "../../../host/service/settings.ts";
import { whyNoTokenCommand } from "../../../lib/internal/workplace/token-command.ts";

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
			"~tern!",
		);
		// The first and last of the characters a key may hold are in it.
		expect(await key.current()).toBe("--cached|as=$HOME|~tern!");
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

	// What reports a failed request to the journal says it by the
	// request's failure, inside words of its own, as a parked warm's
	// does: the journal's writer cuts the launcher's line from it, in
	// each shape a failure says one.
	it("keeps a launcher's own line from the journal where a request's failure is reported there", async () => {
		const write = vi.spyOn(process.stderr, "write").mockReturnValue(true);
		const told: Array<[string, string]> = [];
		for (const then of ["process.exit(3);", 'console.log("Not in");']) {
			const key = await keyBy(`console.error("shoal says tern");\n${then}\n`);
			const failed = await failureOf(key);
			reportToJournal(new Error(`Parked warm of skiff failed: ${failed}`));
			told.push([failed, String(write.mock.calls.at(-1)?.[0])]);
		}
		write.mockRestore();
		for (const [failed, kept] of told) {
			expect(failed, "its request is told").toContain("shoal says tern");
			expect(kept, failed).not.toContain("shoal says");
			expect(kept, failed).toContain(
				": (a line of the launcher's own, which this journal never holds: run the command by hand, as the host's user, to see it)\n",
			);
		}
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
			`Gateway key could not be resolved: the launcher's command (${process.execPath}), which tokenCommand in the workplace section of this machine's package config names, ended 3 and said nothing of why; it is for the person to run by hand, as the host's user, to see why`,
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
			"names, ended 2 and its last line is kept from here, since it runs long, isn't plain or says the command's words back; it is for the person to run by hand, as the host's user, to see why",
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
			"names, ended 2 and its last line is kept from here, since it runs long, isn't plain or says the command's words back; it is for the person to run by hand, as the host's user, to see why",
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
			"names, was stopped after 3 seconds saying last: waiting on the daemon; it is for the person to run by hand, as the host's user, to see why",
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
			"names, printed more than a key, which is one word of at most 4096 plain ASCII characters and opens with no exclamation mark, and said nothing of why; it is for the person to run by hand, as the host's user, to see why",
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

	// A request still out on a key an earlier command printed is
	// refused after the config told a command that printed another.
	// The gateway never saw the key held, so the command kept since
	// stays, and nothing is said let go for it.
	it("keeps a command told late through a refusal of a key an earlier command printed", async () => {
		const program = join(dir, "print-key.mjs");
		await writeFile(program, 'console.log("the-key");\n');
		const wrong = join(dir, "print-other.mjs");
		await writeFile(wrong, 'console.log("not-the-key");\n');
		const tellings: ToldCommand[] = [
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
		const older = await key.current();
		expect(older).toBe("not-the-key");
		key.refused(older);
		expect(await key.current()).toBe("the-key");
		expect(letGo).toBe(1);

		key.refused(older);
		expect(
			letGo,
			"the key refused is not the one the kept command printed",
		).toBe(1);
		expect(await key.current()).toBe("the-key");
		expect(asked, "the config is not asked again").toBe(2);

		key.refused("the-key");
		expect(letGo, "a refusal of the key held lets its command go").toBe(2);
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
		let failed = 0;
		const key = gatewayKey({
			env: {},
			stampFile: join(dir, "expires_at"),
			toldNow: () => tellings[asked++] ?? { command: [join(dir, "osprey")] },
			refusedLate: () => letGo++,
			failedLate: () => failed++,
		});
		await writeFile(signedIn, "");
		expect(await key.current()).toBe("tern-key");
		await rm(signedIn);

		expect(
			await failureOf(key),
			"the kept command's failure is said",
		).toContain("printed more than a key");
		expect(asked, "that run asked the config for nothing").toBe(1);
		expect(failed, "the letting go is told, for the journal").toBe(1);
		expect(
			await key.current(),
			"the config is asked at the next resolve, the command let go",
		).toBe("the-key");
		expect(asked).toBe(2);
		expect(letGo, "no refusal is said where none came").toBe(0);
	});

	// What a missing program is told turns on whether the config is
	// read again: a kept command's is, from the failure that lets it
	// go, so its name mended there needs no restart. And a command
	// that keeps failing is told let go once, not at every request.
	it("says a kept command gone missing needs no restart, and tells its letting go once", async () => {
		const skiff = join(dir, "skiff");
		await symlink(process.execPath, skiff);
		const program = join(dir, "print-key.mjs");
		await writeFile(program, 'console.log("the-key");\n');
		let failed = 0;
		const key = gatewayKey({
			env: {},
			stampFile: join(dir, "expires_at"),
			toldNow: () => ({ command: [skiff, program] }),
			failedLate: () => failed++,
		});
		expect(await key.current()).toBe("the-key");
		await rm(skiff);

		const mend =
			"wasn't found by the host; mend the program's name there, which the host reads at its next request and needs no restart for, or mend the host's PATH and restart the host";
		expect(await failureOf(key), "as the kept command fails").toContain(mend);
		expect(failed).toBe(1);
		expect(await failureOf(key), "and as it fails asked anew").toContain(mend);
		expect(failed, "a command not kept is let go no second time").toBe(1);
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
			// Whatever the wait came to, the held command is let end, and
			// its end awaited: left out past a wait that gave up, it
			// would fail once the folder is gone, as a fault of its own.
			await writeFile(go, "");
			await again.catch(() => undefined);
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
		// A command said since a refusal ends what the refusal let go:
		// the one let go, named again after another, is said plainly.
		key.refused();
		// A failing command's own line reaches its request and never
		// the journal, though it names a word of the command or a key.
		const saying =
			'console.error("tern-key is spent, run print-key.mjs");\nprocess.exit(3);\n';
		const failing = join(dir, "print-none.mjs");
		await writeFile(failing, saying);
		await written([process.execPath, failing]);
		expect(await failureOf(key)).toContain("said: tern-key is spent, run");
		await failureOf(key);
		// That one was never kept, so its giving no key is said once,
		// and none told after it is said all the same: the journal
		// would end on a command no longer named.
		await written();
		await failureOf(key);
		await failureOf(key);
		await written([process.execPath, program]);
		expect(await key.current()).toBe("the-key");
		// A kept command that fails is said let go, and read back
		// unchanged is said so, by what let it go, and not failing twice.
		await writeFile(program, saying);
		expect(await failureOf(key)).toContain("said: tern-key is spent, run");
		await failureOf(key);
		await writeFile(program, 'console.log("the-key");\n');
		expect(await key.current()).toBe("the-key");
		// One let go where the config tells none by then is said once,
		// however many requests fail on it.
		await writeFile(program, saying);
		await failureOf(key);
		await written();
		await failureOf(key);
		await failureOf(key);
		await writeFile(program, 'console.log("the-key");\n');
		await written([process.execPath, program]);
		expect(await key.current()).toBe("the-key");
		// A refusal lets a command go as a failure does, and a config
		// that tries to name one and can't is said with why it can't.
		key.refused();
		await writeFile(
			path,
			JSON.stringify({
				version: 1,
				sections: { workplace: { tokenCommand: "skiff key" } },
			}),
		);
		await failureOf(key);
		// Why none is told changes with none told still: said too.
		await written();
		await failureOf(key);
		await failureOf(key);

		const late = commandToldLate(process.execPath, 1, path);
		const same = commandToldLate(process.execPath, 1, path, "refusal");
		const sameFailed = commandToldLate(process.execPath, 1, path, "failure");
		const refused = keyRefusedLate(path);
		const why = `Gateway key could not be resolved: the launcher's command (${process.execPath}), which tokenCommand in the workplace section of this machine's package config names, ended 3 and said a last line, which a request's failure carries where it may and this journal never does; it is for the person to run by hand, as the host's user, to see why`;
		const failed = keyFailedLate(path, why);
		const none = noneToldLate(path);
		const gaveNone = keyGaveNone(path, why, true);
		expect(gaveNone).toBe(
			`The launcher's command ${path} names gave no key at a request: ${why}. The host started told none, so it reads ${path} again at its next request, and a command named wrongly is mended there with no restart. This is said once for each command, until it prints a key.`,
		);
		const misshapen = noneToldLate(path, whyNoTokenCommand("shape"));
		expect(said.slice(2)).toEqual([
			late,
			refused,
			late,
			refused,
			same,
			refused,
			late,
			gaveNone,
			none,
			late,
			failed,
			sameFailed,
			failed,
			none,
			late,
			refused,
			misshapen,
			noneToldLate(path, undefined, true),
		]);
		expect(said.at(-1)).toContain(
			"told no launcher's command still, and why has changed: this machine's package config names no tokenCommand in its workplace section",
		);
		expect(misshapen).toContain(
			"told no launcher's command now: the workplace section of this machine's package config isn't in the shape read,",
		);
		expect(same).toContain(
			"and 1 word after it, word for word the command the refusal let go. The host started told none",
		);
		expect(sameFailed).toContain(
			"and 1 word after it, word for word the command its failure let go. The host started told none",
		);
		expect(failed).toBe(
			`The launcher's command ${path} names, which the host was told after it started and had kept, gave no key at a request: ${why}. The host lets that command go and reads ${path} again at its next request: a command named wrongly is mended there with no restart, and one named rightly is kept again once it prints a key.`,
		);
		expect(none).toBe(
			`The host is told no launcher's command now: this machine's package config names no tokenCommand in its workplace section (${path}). The command it was told after it started is run no more, so each request fails until tokenCommand there names the launcher's command that prints the key, as the list of its words; the host reads it at its next request and needs no restart.`,
		);
		expect(late).not.toContain("word for word");
		expect(refused).toBe(
			`A request's error named a 401, which the host reads as the gateway refusing the key the launcher's command ${path} names printed. The host started told none, so it lets that command go and reads ${path} again at its next request: a command named wrongly is mended there with no restart, and one named rightly is kept again once it prints a key. A request still out with an older key may say this once more, where a command was kept again before its own refusal comes.`,
		);
		expect(said.join("\n")).not.toMatch(/print-|tern-key/u);
		// Eleven commands are started, each a node of its own.
	}, 30_000);

	// A command the host hasn't kept fails at its requests alone, so
	// the first of a run of failures is told for the journal, and the
	// next only once the command has printed a key since.
	it("tells once that a command told as the host started gave no key, and again once it has printed one since", async () => {
		const program = join(dir, "print-key.mjs");
		await writeFile(program, "process.exit(3);\n");
		const told: [string, boolean][] = [];
		const key = gatewayKey({
			env: {},
			tokenCommand: [process.execPath, program],
			stampFile: join(dir, "expires_at"),
			gaveNone: (why, late) => told.push([why, late]),
		});

		const first = await failureOf(key);
		await failureOf(key);
		await writeFile(program, 'console.log("the-key");\n');
		expect(await key.current()).toBe("the-key");
		await writeFile(program, "process.exit(3);\n");
		const again = await failureOf(key);

		expect(first).toContain("ended 3 and said nothing of why");
		expect(told).toEqual([
			[first, false],
			[again, false],
		]);
		expect(keyGaveNone("the config", "why", false)).toBe(
			"The launcher's command the config names gave no key at a request: why. The host was told that command as it started, so it runs it again at each request, and a command named wrongly is mended there and by a restart of the host. This is said once for each command, until it prints a key.",
		);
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
			"names, printed no key and said nothing of why; it is for the person to run by hand, as the host's user, to see why",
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
		[
			"a delete, the character past the last a key holds",
			"skiff-tern\\u007f",
			"skiff-tern",
		],
		[
			"an exclamation mark first, as a command for a key has",
			"!skiff-tern",
			"skiff-tern",
		],
	])(
		"takes for no key what a command prints with %s, and hands on none of it",
		async (_what, printed, part) => {
			const key = await keyBy(`console.log("${printed}");\n`);
			const failed = await failureOf(key);
			expect(failed).not.toContain(part);
			expect(failed).toContain(
				"names, printed more than a key, which is one word of at most 4096 plain ASCII characters and opens with no exclamation mark, and said nothing of why; it is for the person to run by hand, as the host's user, to see why",
			);
		},
	);

	// A word longer than any key is one a gateway turns away as a
	// header too long, which is no refusal of a key: a command told
	// late that printed it would be kept, and nothing would let it go.
	it("takes a word of 4096 characters for a key, and one a character longer for none", async () => {
		const longest = await keyBy('console.log("x".repeat(4096));\n');
		expect(await longest.current()).toBe("x".repeat(4096));

		const longer = await keyBy('console.log("x".repeat(4097));\n');
		const failed = await failureOf(longer);
		expect(
			failed,
			"run by hand it looks a key, so its length is said",
		).toContain(
			"names, printed one word of 4097 characters, which is longer than a key, 4096 at most, and said nothing of why;",
		);
		expect(failed).not.toContain("xxxxxxxx");
	});

	// A launcher signed out often ends well, its words on both
	// streams: the line it said of itself alone would name no fault
	// of the print, which is the fault the host stopped on.
	it("says a command printed more than a key before the line it said of itself", async () => {
		const key = await keyBy(
			'console.error("sign in to skiff again");\nconsole.log("Not signed in");\n',
		);
		const failed = await failureOf(key);
		expect(failed).toContain(
			"names, printed more than a key, which is one word of at most 4096 plain ASCII characters and opens with no exclamation mark, saying last: sign in to skiff again; it is for the person to run by hand, as the host's user, to see why",
		);
		expect(failed).not.toContain("Not signed");
	});

	// The commonest shape of a launcher signed out: its words printed,
	// its cure on the other stream, and a bad end. The cure is the
	// line to carry, alone, as of any command that ends badly.
	it("says the command's own last line alone where it printed more than a key and ended badly", async () => {
		const key = await keyBy(
			'console.error("sign in to skiff again");\nconsole.log("Not signed in");\nprocess.exit(3);\n',
		);
		expect(await failureOf(key)).toBe(
			"Gateway key could not be resolved: the launcher's command said: sign in to skiff again",
		);
	});
});
