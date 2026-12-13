/**
 * The host's section of the package's config file: the quiet collection
 * on unless it says false, the variables a launcher's provider reads
 * named only there, each field read alone so one the host can't take
 * costs no other, and what a start hands the service and the engine
 * from the one reading, the launcher's command for the host's key
 * among it, which the workplace section names.
 */
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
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
		dir = mkdtempSync(join(tmpdir(), "host-settings-"));
		path = join(dir, "config.json");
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
		['names "not a name" in keyVariables', { keyVariables: ["not a name"] }],
		["names 3 in keyVariables", { keyVariables: [3] }],
		['names "" as its launchSettingsVariable', { launchSettingsVariable: "" }],
		[
			'names ["A"] as its launchSettingsVariable',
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
			expect.stringContaining("names 3 in keyVariables"),
			expect.stringContaining('names "not a name" in keyVariables'),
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
			expect(said).toEqual([expect.stringContaining(`"${name}"`)]);
			expect(said[0]).toContain(why);
		},
	);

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
	// section tells it, read with the host's own in the one reading.
	it("resolves its key by the command the workplace section names, and says its program alone", async () => {
		const program = join(dir, "print-key.mjs");
		writeFileSync(program, 'console.log("from-the-command");\n');
		const said: string[] = [];
		const start = await hostStart({
			env: { HOME: dir },
			report: (one) => said.push(one),
			path: written({
				workplace: { tokenCommand: [process.execPath, program, "--cached"] },
			}),
		});
		expect(await start.engine.key.current()).toBe("from-the-command");
		expect(said[1]).toBe(
			`The host's key is resolved by the launcher's command ${path} names: ${process.execPath}.`,
		);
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
			`The host can resolve no key: its environment holds none and this machine's package config names no tokenCommand in its workplace section (${path}). Each request fails until tokenCommand there names the launcher's command that prints the key, as the list of its words, and the host restarts.`,
		);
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
		expect(commandSaid({ value: ["skiff", "print-key"] }, true, path)).toBe(
			`The host's key comes from its environment and is never renewed; the launcher's command ${path} names (skiff) is run for none.`,
		);
		expect(commandSaid({}, true, path)).toBe(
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
