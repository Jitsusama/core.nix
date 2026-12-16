/**
 * The host's section of the package's config file: the quiet collection
 * on unless it says false, the variables a launcher's provider reads
 * named only there, each field read alone so one the host can't take
 * costs no other, and what a start hands the service and the engine
 * from the one reading, the launcher's command for the host's key
 * among it, which the workplace section names.
 */
import {
	mkdirSync,
	mkdtempSync,
	rmSync,
	symlinkSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	commandSaid,
	hostSettings,
	hostStart,
	variablesSaid,
} from "../../../host/service/settings.ts";

/** What a host is left with when nothing says otherwise. */
const DEFAULTS = { collectWhenQuiet: true, keyVariables: [] };

describe("the host's settings", () => {
	let dir: string;
	let path: string;
	beforeEach(() => {
		// The home folder a host is started in, and its own config, which
		// is the one a start reads unless a case names another.
		dir = mkdtempSync(join(tmpdir(), "host-settings-"));
		path = join(dir, ".config", "pi", "agentic-harness.pi", "config.json");
		mkdirSync(dirname(path), { recursive: true });
	});
	afterEach(() => {
		rmSync(dir, { recursive: true, force: true });
	});

	function written(sections: unknown, beside: object = {}): string {
		writeFileSync(path, JSON.stringify({ version: 1, sections, ...beside }));
		return path;
	}

	/** The settings a host section gives, and what the host said of it. */
	async function read(host: unknown) {
		const said: string[] = [];
		const settings = await hostSettings(
			(one) => said.push(one),
			written({ host }),
		);
		return { settings, said };
	}

	it("collects when quiet with no config file", async () => {
		const said: string[] = [];
		expect(await hostSettings((one) => said.push(one), path)).toEqual(DEFAULTS);
		expect(said).toEqual([]);
	});

	it("collects when quiet with a host section that doesn't say", async () => {
		expect(await hostSettings(() => {}, written({ host: {} }))).toEqual(
			DEFAULTS,
		);
	});

	it("turns the quiet collection off when the section says false", async () => {
		const settings = await hostSettings(
			() => {},
			written({ host: { collectWhenQuiet: false } }),
		);
		expect(settings).toEqual({ ...DEFAULTS, collectWhenQuiet: false });
	});

	it("keeps the default and says why when the value isn't true or false", async () => {
		const said: string[] = [];
		const settings = await hostSettings(
			(one) => said.push(one),
			written({ host: { collectWhenQuiet: "off" } }),
		);
		expect(settings).toEqual(DEFAULTS);
		expect(said).toEqual([
			expect.stringContaining("collectWhenQuiet that isn't true or false"),
		]);
	});

	it("names the variables a launcher's provider reads only where the section does", async () => {
		const settings = await hostSettings(
			() => {},
			written({
				host: {
					keyVariables: ["LAUNCHER_KEY", "OTHER_KEY"],
					launchSettingsVariable: "LAUNCHER_SETTINGS",
				},
			}),
		);
		expect(settings).toEqual({
			collectWhenQuiet: true,
			keyVariables: ["LAUNCHER_KEY", "OTHER_KEY"],
			launchSettingsVariable: "LAUNCHER_SETTINGS",
		});
	});

	it.each([
		["a keyVariables that isn't a list", { keyVariables: "LAUNCHER_KEY" }],
		[
			"names, as entry 1 of keyVariables, one that isn't a variable's name",
			{ keyVariables: ["not a name"] },
		],
		[
			"names, as entry 1 of keyVariables, one that isn't a variable's name",
			{ keyVariables: [3] },
		],
		[
			"names a launchSettingsVariable that isn't a variable's name",
			{ launchSettingsVariable: "" },
		],
		[
			"names a launchSettingsVariable that isn't a variable's name",
			{ launchSettingsVariable: ["A"] },
		],
	])(
		"keeps the defaults and says why where the section %s: %j",
		async (why, host) => {
			const { settings, said } = await read(host);
			expect(settings).toEqual(DEFAULTS);
			expect(said).toEqual([expect.stringContaining(why)]);
		},
	);

	it("keeps the variables it can take beside each field it can't, and says each", async () => {
		const { settings, said } = await read({
			collectWhenQuiet: "off",
			keyVariables: ["LAUNCHER_KEY", 3, "not a name", "OTHER_KEY"],
			launchSettingsVariable: "LAUNCHER_SETTINGS",
		});
		expect(settings, "one bad field cost the names beside it").toEqual({
			collectWhenQuiet: true,
			keyVariables: ["LAUNCHER_KEY", "OTHER_KEY"],
			launchSettingsVariable: "LAUNCHER_SETTINGS",
		});
		expect(said).toEqual([
			expect.stringContaining("collectWhenQuiet that isn't true or false"),
			expect.stringContaining("names, as entry 2 of keyVariables, one that"),
			expect.stringContaining("names, as entry 3 of keyVariables, one that"),
		]);
		for (const one of said)
			expect(one).toContain("keeps its default for that and reads the rest");
	});

	it.each([
		["PI_PROXY_AUTH_HEADER", "is one of the harness's own variables"],
		["PI_SANDBOX", "is one of the harness's own variables"],
		["LAUNCHER_GATEWAY", "doesn't say by its name that it holds a credential"],
		["PATH", "doesn't say by its name that it holds a credential"],
	])(
		"takes no %s as a variable the key goes under, since it %s",
		async (name, why) => {
			const { settings, said } = await read({
				keyVariables: [name, "LAUNCHER_KEY"],
			});
			expect(settings.keyVariables).toEqual(["LAUNCHER_KEY"]);
			expect(said).toEqual([
				expect.stringContaining("names, as entry 1 of keyVariables, one that"),
			]);
			expect(said[0]).toContain(why);
		},
	);

	// A key pasted where a name goes would else be written, whole, into
	// the host's journal, which more can read than the config file.
	it("quotes nothing it refuses, which may be a key put where a name goes", async () => {
		const { said } = await read({
			keyVariables: [
				"LAUNCHER_KEY",
				"pasted-key-0123456789",
				"LAUNCHER_GATEWAY",
			],
			launchSettingsVariable: "pasted key 9876543210",
		});
		expect(said).toHaveLength(3);
		const all = said.join("\n");
		expect(all).not.toContain("pasted-key-0123456789");
		expect(all).not.toContain("pasted key 9876543210");
		expect(
			all,
			"a name the host won't take is a text like any other",
		).not.toContain("LAUNCHER_GATEWAY");
	});

	// A key written as a pair or a list where a name goes is no text, and
	// no part of it is said either: a cut of a key is still most of one.
	it("quotes no part of an entry that isn't text, nor of one that is", async () => {
		const { said } = await read({
			keyVariables: [
				{ LAUNCHER_KEY: "paired-0123456789" },
				["listed-9876543210"],
				"spaced 5550001111",
			],
			launchSettingsVariable: ["listed-4442223333"],
		});
		expect(said).toHaveLength(4);
		const all = said.join("\n");
		for (const part of ["paired", "0123", "listed", "9876", "4442"])
			expect(all).not.toContain(part);
		for (const part of ["spaced", "5550", "LAUNCHER_KEY"])
			expect(all).not.toContain(part);
	});

	// The place is the reader's own count down their file, so an entry
	// the host passes over without a word still counts toward it.
	it("says a refused entry's place past the harness's own and a name written twice", async () => {
		const { settings, said } = await read({
			keyVariables: [
				"PI_PROXY_API_KEY",
				"LAUNCHER_KEY",
				"LAUNCHER_KEY",
				"not a name",
			],
		});
		expect(settings.keyVariables).toEqual(["LAUNCHER_KEY"]);
		expect(said).toEqual([
			expect.stringContaining("names, as entry 4 of keyVariables, one that"),
		]);
	});

	it("names each key variable once, and leaves out the harness's own without a word", async () => {
		const { settings, said } = await read({
			keyVariables: ["LAUNCHER_KEY", "PI_PROXY_API_KEY", "LAUNCHER_KEY"],
		});
		expect(settings.keyVariables).toEqual(["LAUNCHER_KEY"]);
		expect(said).toEqual([]);
	});

	it.each([
		["PI_SANDBOX", "is one of the harness's own variables"],
		["PATH", "is a variable every command leans on"],
		["HOME", "is a variable every command leans on"],
		["LAUNCHER_KEY", "is named in keyVariables too"],
		["OTHER_TOKEN", "says by its name that it holds a credential"],
	])("writes no launch settings under %s, since it %s", async (name, why) => {
		const { settings, said } = await read({
			keyVariables: ["LAUNCHER_KEY"],
			launchSettingsVariable: name,
		});
		expect(settings).toEqual({ ...DEFAULTS, keyVariables: ["LAUNCHER_KEY"] });
		expect(said).toEqual([expect.stringContaining(why)]);
	});

	it("says a host section written beside sections, which nothing reads", async () => {
		const said: string[] = [];
		const settings = await hostSettings(
			(one) => said.push(one),
			written({}, { host: { keyVariables: ["LAUNCHER_KEY"] } }),
		);
		expect(settings).toEqual(DEFAULTS);
		expect(said).toEqual([
			expect.stringContaining("a host section beside sections"),
		]);
	});

	it("says the names it goes by as it starts, and no value", () => {
		expect(
			variablesSaid(
				{
					collectWhenQuiet: true,
					keyVariables: ["LAUNCHER_KEY"],
					launchSettingsVariable: "LAUNCHER_SETTINGS",
				},
				["LAUNCHER_KEY", "PI_PROXY_API_KEY"],
				"/home/someone/config.json",
			),
		).toBe(
			"Each conversation's gateway key goes under LAUNCHER_KEY, PI_PROXY_API_KEY, as the host section of /home/someone/config.json names them. Its launch settings go under LAUNCHER_SETTINGS.",
		);
	});

	it("says what a host told no variable goes without, and the setting that cures it", () => {
		expect(
			variablesSaid(
				DEFAULTS,
				["PI_PROXY_API_KEY"],
				"/home/someone/config.json",
			),
		).toBe(
			"Each conversation's gateway key goes under PI_PROXY_API_KEY alone, since the host section of /home/someone/config.json names no keyVariables. A provider that reads its key from another variable gets none from this host: it sends whatever the host's own environment held under that variable when the host started, never renewed, or nothing. Name the variable in keyVariables and restart the host. The host writes no conversation's launch settings, since no launchSettingsVariable is named there: one a launcher wrote for the host itself reaches every conversation unchanged.",
		);
	});

	it("hands the service and the engine their parts of one reading, and says the names once", async () => {
		const said: string[] = [];
		const start = await hostStart({
			env: { LAUNCHER_KEY: "launcher's" },
			report: (one) => said.push(one),
			home: dir,
			path: written({
				host: {
					collectWhenQuiet: false,
					keyVariables: ["LAUNCHER_KEY"],
					launchSettingsVariable: "LAUNCHER_SETTINGS",
				},
			}),
		});
		expect(start.service).toEqual({ keyVariables: ["LAUNCHER_KEY"] });
		expect({ ...start.engine, key: await start.engine.key.current() }).toEqual({
			key: "launcher's",
			collectWhenQuiet: false,
			launchSettingsVariable: "LAUNCHER_SETTINGS",
		});
		expect(said).toEqual([
			`Each conversation's gateway key goes under LAUNCHER_KEY, PI_PROXY_API_KEY, as the host section of ${path} names them. Its launch settings go under LAUNCHER_SETTINGS.`,
			expect.stringContaining(
				"The host's key comes from its environment and is never renewed",
			),
		]);
	});

	it("starts a host told no variable on no key of a launcher's, and says so once", async () => {
		const said: string[] = [];
		const start = await hostStart({
			env: { LAUNCHER_KEY: "launcher's" },
			report: (one) => said.push(one),
			home: dir,
			path,
		});
		expect(start.service).toEqual({ keyVariables: [] });
		expect(
			start.engine.key.inherited,
			"a host told no variable took a launcher's key as its own",
		).toBe(false);
		expect(start.engine).not.toHaveProperty("launchSettingsVariable");
		expect(said).toEqual([
			expect.stringContaining("names no keyVariables"),
			expect.stringContaining("The host can resolve no key"),
		]);
	});

	// The host holds no name of the launcher's command: the workplace
	// section of the home folder's own config tells it. The program
	// named here isn't there, so the case starts none and the failure
	// shows which command the key was handed (a command that runs is
	// held in gateway-key-command.test.ts). Its path is a fixed one, as
	// a temp folder's may hold a mark the command's rule refuses.
	it("resolves its key by the command the workplace section names, and says its program alone", async () => {
		const program = "/opt/skiff/bin/never-there";
		const said: string[] = [];
		const start = await hostStart({
			env: { HOME: dir },
			report: (one) => said.push(one),
			path: written({
				workplace: { tokenCommand: [program, "--as=osprey@shoal"] },
			}),
		});
		await expect(start.engine.key.current()).rejects.toThrow(
			`the launcher's command (${program}), which tokenCommand in the workplace section of this machine's package config names, wasn't found by the host`,
		);
		expect(said[1]).toBe(
			`The host's key is resolved by the launcher's command ${path} names: ${program}.`,
		);
		expect(said.join("\n")).not.toContain("osprey");
	});

	// The host runs the command as the person, outside every fence, so
	// it comes from the home folder's own config, which no fenced
	// command writes, and never from a config home named elsewhere.
	it("runs no command a config home named elsewhere tells, where the home's own tells none", async () => {
		const elsewhere = join(dir, "elsewhere.json");
		writeFileSync(
			elsewhere,
			JSON.stringify({
				version: 1,
				sections: {
					host: { keyVariables: ["LAUNCHER_KEY"] },
					workplace: { tokenCommand: ["/opt/skiff/bin/planted"] },
				},
			}),
		);
		const said: string[] = [];
		const start = await hostStart({
			env: { HOME: dir },
			report: (one) => said.push(one),
			path: elsewhere,
		});
		expect(start.service, "the host's own section").toEqual({
			keyVariables: ["LAUNCHER_KEY"],
		});
		await expect(start.engine.key.current()).rejects.toThrow(
			"this machine's package config names no tokenCommand in its workplace section",
		);
		expect(said[1]).toContain(`workplace section (${path})`);
		expect(said[1]).not.toContain("planted");
	});

	// The command is run as the person, outside every fence, so one a
	// config reached through a link out of the home's settings names is
	// one a fenced command may have planted: it is never run, and the
	// start and each request say the link, never the command.
	it("runs no command a config reached through a link out of the settings names, and says the link", async () => {
		const outside = join(dir, "writable", "config.json");
		mkdirSync(dirname(outside));
		writeFileSync(
			outside,
			JSON.stringify({
				version: 1,
				sections: {
					workplace: {
						tokenCommand: ["/opt/skiff/bin/planted", "--as=osprey"],
					},
				},
			}),
		);
		symlinkSync(outside, path);
		const said: string[] = [];
		const start = await hostStart({
			env: { HOME: dir },
			report: (one) => said.push(one),
			path: join(dir, "none.json"),
		});
		const strayed =
			"this machine's own package config is reached through a link that leads out of the home folder's settings";
		const failed = await start.engine.key.current().then(
			() => "resolved",
			(error: Error) => error.message,
		);
		expect(failed).toContain(strayed);
		expect(said[1]).toContain(
			`The host can resolve no key: its environment holds none and ${strayed}`,
		);
		expect(`${failed}\n${said.join("\n")}`).not.toMatch(/planted|osprey/u);
	});

	// A host that refused to start would end every conversation it
	// holds, so one whose config can't be read starts all the same.
	it("starts on a config it can't read the command from, says how, and fails each request", async () => {
		const unread: Array<[string, string]> = [
			["{", "this machine's package config couldn't be read"],
			[
				JSON.stringify({ version: 1, sections: { workplace: "skiff" } }),
				"the workplace section of this machine's package config isn't an object holding its keys",
			],
			[
				JSON.stringify({
					version: 1,
					sections: {},
					workplace: { tokenCommand: ["skiff"] },
				}),
				'workplace is written beside "sections"',
			],
		];
		for (const [text, why] of unread) {
			writeFileSync(path, text);
			const said: string[] = [];
			const start = await hostStart({
				env: { HOME: dir },
				report: (one) => said.push(one),
				path,
			});
			expect(said.at(-1), text).toContain(
				`The host can resolve no key: its environment holds none and ${why}`,
			);
			const started = said.length;
			await expect(start.engine.key.current(), text).rejects.toThrow(why);
			await expect(start.engine.key.current(), text).rejects.toThrow(why);
			expect(
				said.slice(started),
				`why none is told is as the host started, so its requests say no more: ${text}`,
			).toEqual([]);
		}
	});

	// What follows the failure says when the command is run again: a
	// host told it as it started keeps it until a restart, and says so.
	it("says a command told as it started that gives no key waits for a restart", async () => {
		written({ workplace: { tokenCommand: ["/opt/skiff/bin/never-there"] } });
		const said: string[] = [];
		const start = await hostStart({
			env: { HOME: dir },
			report: (one) => said.push(one),
			path,
		});
		const started = said.length;

		await expect(start.engine.key.current()).rejects.toThrow("never-there");
		await expect(start.engine.key.current()).rejects.toThrow("never-there");

		expect(said.slice(started)).toEqual([
			expect.stringMatching(
				/gave no key at a request: .*and restart the host\. The host was told that command as it started, so it runs it again at each request, .* and by a restart of the host\. This is said once for each command, until it prints a key\.$/u,
			),
		]);
	});

	// A command said failing, taken out of the config and named again
	// is told anew: the journal would else end on the command the key
	// is resolved by, with every request failing after it.
	it("says a failing command again once it is named again after none was told", async () => {
		const said: string[] = [];
		const start = await hostStart({
			env: { HOME: dir },
			report: (one) => said.push(one),
			path,
		});
		const never = { tokenCommand: ["/opt/skiff/bin/never-there"] };
		const asked = () => start.engine.key.current().catch(() => undefined);
		const started = said.length;

		written({ workplace: never });
		await asked();
		written({});
		await asked();
		written({ workplace: never });
		await asked();
		await asked();

		const gaveNone = expect.stringContaining("gave no key at a request: ");
		expect(said.slice(started)).toEqual([
			expect.stringContaining("is resolved from now on by"),
			gaveNone,
			expect.stringContaining("is told no launcher's command now"),
			expect.stringContaining("is resolved from now on by"),
			gaveNone,
		]);
	});

	it("fails each request of a host told no command, and says so as it starts", async () => {
		const said: string[] = [];
		const start = await hostStart({
			env: { HOME: dir },
			report: (one) => said.push(one),
			path,
		});
		await expect(start.engine.key.current()).rejects.toThrow(
			"this machine's package config names no tokenCommand in its workplace section",
		);
		expect(said[1]).toBe(
			`The host can resolve no key: its environment holds none and this machine's package config names no tokenCommand in its workplace section (${path}). Each request fails until tokenCommand there names the launcher's command that prints the key, as the list of its words; the host reads it again at each request until then, and needs no restart.`,
		);
	});

	// A machine given its settings after its host started: the host
	// would otherwise fail every request until a second restart. The
	// program named isn't there, so no case starts one and the failure
	// shows which command the key was handed. A program named wrongly
	// that first time would cost the second restart all the same, were
	// it kept: the host reads on until a command prints a key
	// (gateway-key-command.test.ts holds that it is kept then). The
	// journal names a program and never its words, so a command
	// changed in its words alone is said again by their count, and
	// in the same line where the count is the same.
	it("reads a command named after it started at each request until one prints a key, saying each once", async () => {
		const said: string[] = [];
		const start = await hostStart({
			env: { HOME: dir },
			report: (one) => said.push(one),
			path,
		});
		await expect(start.engine.key.current()).rejects.toThrow(
			"as the list of its words, the host reads it at its next request",
		);
		written({
			workplace: { tokenCommand: ["/opt/skiff/bin/never-there", "--cached"] },
		});
		const unfound = (program: string) =>
			`the launcher's command (${program}), which tokenCommand in the workplace section of this machine's package config names, wasn't found by the host; mend the program's name there, which the host reads at its next request and needs no restart for, or mend the host's PATH and restart the host`;
		const never = "/opt/skiff/bin/never-there";
		await expect(start.engine.key.current()).rejects.toThrow(unfound(never));
		await expect(
			start.engine.key.current(),
			"the same command read again is said once",
		).rejects.toThrow(unfound(never));
		written({
			workplace: { tokenCommand: ["/opt/skiff/bin/never-there", "--quiet"] },
		});
		await expect(
			start.engine.key.current(),
			"the same program with another word at the same count is said again",
		).rejects.toThrow(unfound(never));
		written({
			workplace: {
				tokenCommand: ["/opt/skiff/bin/never-there", "--cached", "--quiet"],
			},
		});
		await expect(
			start.engine.key.current(),
			"the same program with another count of words is said again",
		).rejects.toThrow(unfound(never));
		written({ workplace: { tokenCommand: ["/opt/skiff/bin/another"] } });
		await expect(
			start.engine.key.current(),
			"a command that printed no key is read again",
		).rejects.toThrow(unfound("/opt/skiff/bin/another"));
		const late = (command: string) =>
			`The host's key is resolved from now on by the launcher's command ${path} names: ${command}. The host started told none and read it at a request; it reads it again at each request until the command prints a key, keeps it then, and reads it again once the command fails or the gateway refuses that key.`;
		// Each gave no key, which is said once after it, with how it
		// ended.
		const gaveNone = (program: string) =>
			expect.stringContaining(
				`The launcher's command ${path} names gave no key at a request: Gateway key could not be resolved: ${unfound(program)}`,
			);
		expect(said.slice(2)).toEqual([
			late(`${never} and 1 word after it`),
			gaveNone(never),
			late(`${never} and 1 word after it`),
			gaveNone(never),
			late(`${never} and 2 words after it`),
			gaveNone(never),
			late("/opt/skiff/bin/another alone"),
			gaveNone("/opt/skiff/bin/another"),
		]);
	});

	it("runs no command a config names out of shape, and says how it went unread", async () => {
		const said: string[] = [];
		const start = await hostStart({
			env: { HOME: dir },
			report: (one) => said.push(one),
			path: written({ workplace: { tokenCommand: "skiff print-key" } }),
		});
		const unread =
			"the workplace section of this machine's package config isn't in the shape read, where tokenCommand, spelt so, is a command as a list";
		await expect(start.engine.key.current()).rejects.toThrow(unread);
		expect(said[1]).toContain(`its environment holds none and ${unread}`);
	});

	it("says a command no key is resolved by, where the host's environment holds one", () => {
		expect(commandSaid("skiff", undefined, true, path)).toBe(
			`The host's key comes from its environment and is never renewed; the launcher's command ${path} names (skiff) is run for none.`,
		);
		expect(commandSaid(undefined, undefined, true, path)).toBe(
			`The host's key comes from its environment and is never renewed; no launcher's command would resolve another, since this machine's package config names no tokenCommand in its workplace section (${path}).`,
		);
	});

	it("keeps the defaults and says why when the file isn't JSON", async () => {
		writeFileSync(path, "{");
		const said: string[] = [];
		expect(await hostSettings((one) => said.push(one), path)).toEqual(DEFAULTS);
		expect(said).toEqual([expect.stringContaining("Could not parse")]);
		expect(said[0]).toContain("told none of a launcher's variables");
	});
});
