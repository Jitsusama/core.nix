/**
 * The keys a fenced command must never move are read from the home
 * folder's own config alone, and only where no link on the way to it
 * strays from the home's settings, which the fence keeps read-only: a
 * config reached through a link out of them, back into them by a
 * second link or nowhere tells nothing, and says why.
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
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { loadPackageConfigSync } from "../../../../lib/internal/config/loader.ts";
import { hostTokens } from "../../../../lib/internal/sandbox/host-token.ts";
import { toldChangeHost } from "../../../../lib/internal/workplace/change-host.ts";
import { LINKS_ON_DISK } from "../../../../lib/internal/workplace/config-links.ts";
import {
	ownConfig,
	ownConfigPath,
	STRAYED,
	strayed,
} from "../../../../lib/internal/workplace/own-config.ts";

const HOST = "changes.tideline.example";
const NAMING = JSON.stringify({
	sections: { workplace: { changeHost: HOST } },
});

describe("the home folder's own config", () => {
	let root: string;
	let home: string;
	let file: string;
	beforeEach(() => {
		root = mkdtempSync(join(tmpdir(), "own-config-"));
		home = join(root, "home");
		file = join(home, ".config", "pi", "agentic-harness.pi", "config.json");
		mkdirSync(home);
	});
	afterEach(() => {
		vi.unstubAllEnvs();
		rmSync(root, { recursive: true, force: true });
	});

	/** Lay `text` as the file at `path`, its folders made. */
	const laid = (path: string, text: string = NAMING) => {
		mkdirSync(dirname(path), { recursive: true });
		writeFileSync(path, text);
	};

	it("lies under the home's settings, whatever config home the process names", () => {
		expect(ownConfigPath(home)).toBe(file);
	});

	it("is read where the file itself lies under the home's settings", () => {
		laid(file);
		expect(
			strayed(ownConfig(home)),
			"a config laid under the settings must read as the home's own",
		).toBe(false);
		expect(toldChangeHost(home)).toBe(HOST);
	});

	// The join every other case of the token source steps round by
	// saying its host: a session's source, told nothing, asks for a
	// token for the host this file names, whatever config home pi names.
	it("is what a session's token source asks by, whatever config home is named", () => {
		laid(file);
		laid(
			join(root, "elsewhere", "pi", "agentic-harness.pi", "config.json"),
			JSON.stringify({
				sections: { workplace: { changeHost: "changes.shoal.example" } },
			}),
		);
		vi.stubEnv("HOME", home);
		vi.stubEnv("XDG_CONFIG_HOME", join(root, "elsewhere"));
		const asked: string[] = [];
		const tokens = hostTokens(
			(_told, _fresh, host) => {
				asked.push(host);
				return "no token";
			},
			() => 0,
			() => undefined,
		);
		tokens();
		expect(asked).toEqual([HOST, HOST]);
	});

	// And the same join for how the token is asked: the program run as
	// the person is the one this file tells, never one a config home
	// the process names tells.
	it("is what a session's token source takes its program and names from, whatever config home is named", () => {
		const how = (program: string, prefix: string) => ({
			command: [program, "token"],
			variables: { token: `${prefix}_TOKEN`, host: `${prefix}_HOST` },
		});
		const telling = (host: string, program: string, prefix: string) =>
			JSON.stringify({
				sections: {
					workplace: {
						changeHost: host,
						changeHostToken: how(program, prefix),
					},
				},
			});
		laid(file, telling(HOST, "skiff", "TIDE"));
		laid(
			join(root, "elsewhere", "pi", "agentic-harness.pi", "config.json"),
			telling("changes.shoal.example", "planted", "EBB"),
		);
		vi.stubEnv("HOME", home);
		vi.stubEnv("XDG_CONFIG_HOME", join(root, "elsewhere"));
		const programs: string[] = [];
		const tokens = hostTokens(
			(told, _fresh, _host) => {
				programs.push(`${told.command[0]} ${told.variables.token}`);
				return "no token";
			},
			() => 0,
			() => undefined,
		);
		tokens();
		// Once, since this machine names no word for a fresh one.
		expect(programs).toEqual(["skiff TIDE_TOKEN"]);
	});

	it("names nothing where no file is there", () => {
		expect(ownConfig(home)).toMatchObject({ ok: true });
		expect(toldChangeHost(home), "no file").toBeUndefined();
	});

	// A link left where the config goes was meant, and a command may lay
	// a config where it points: it is no machine that names nothing.
	it("tells nothing through a link that leads nowhere, and says why", () => {
		mkdirSync(dirname(file), { recursive: true });
		symlinkSync(join(root, "gone.json"), file);
		expect(
			strayed(ownConfig(home)),
			"a link that leads nowhere must leave the config strayed",
		).toBe(true);
		expect(toldChangeHost(home), "a link that leads nowhere").toBeUndefined();
	});

	it("names none where the config names none, one out of shape, or isn't JSON", () => {
		laid(file, JSON.stringify({ sections: { workplace: {} } }));
		expect(toldChangeHost(home), "none named").toBeUndefined();
		laid(
			file,
			JSON.stringify({
				sections: { workplace: { changeHost: `https://${HOST}` } },
			}),
		);
		expect(toldChangeHost(home), "a host with its scheme").toBeUndefined();
		laid(file, "{");
		expect(toldChangeHost(home), "a config that isn't JSON").toBeUndefined();
		expect(strayed(ownConfig(home)), "a config that isn't JSON").toBe(false);
	});

	it("is read through a link that stays under the home's settings", () => {
		const kept = join(home, ".config", "kept", "config.json");
		laid(kept);
		mkdirSync(dirname(file), { recursive: true });
		symlinkSync(kept, file);
		expect(toldChangeHost(home)).toBe(HOST);
	});

	// The fence keeps the settings entry, not where a link in it leads,
	// so a config reached out of it is one a fenced command may have
	// written: it names no host a token is asked for.
	it("tells nothing through a link out of the home's settings, the file's or a folder's on the way, and says why", () => {
		const outside = join(root, "writable");
		laid(join(outside, "config.json"));
		mkdirSync(dirname(file), { recursive: true });
		symlinkSync(join(outside, "config.json"), file);
		expect(strayed(ownConfig(home)), "the file a link").toBe(true);
		expect(toldChangeHost(home), "the file a link").toBeUndefined();

		rmSync(join(home, ".config", "pi"), { recursive: true });
		mkdirSync(join(home, ".config", "pi"));
		symlinkSync(outside, dirname(file));
		const loaded = ownConfig(home);
		expect(loaded, "a folder on the way a link").toEqual({
			ok: false,
			path: file,
			how: "read",
			error: STRAYED,
		});
		expect(toldChangeHost(home), "a folder on the way a link").toBeUndefined();
	});

	// The second link lies where a command writes, so the command says
	// which file under the settings is read: the fence's reader of this
	// file refuses the same.
	it("tells nothing where a link leaves the settings and a second link comes back", () => {
		const kept = join(home, ".config", "kept", "config.json");
		laid(kept);
		const outside = join(root, "writable");
		mkdirSync(outside);
		symlinkSync(kept, join(outside, "back.json"));
		mkdirSync(dirname(file), { recursive: true });
		symlinkSync(join(outside, "back.json"), file);
		expect(
			strayed(ownConfig(home)),
			"a config reached back through a second link must be strayed",
		).toBe(true);
		expect(toldChangeHost(home)).toBeUndefined();
	});

	it("tells nothing through a link to a folder whose name only opens as the settings' does", () => {
		laid(join(home, ".config-beside", "config.json"));
		mkdirSync(dirname(file), { recursive: true });
		symlinkSync(join(home, ".config-beside", "config.json"), file);
		expect(
			strayed(ownConfig(home)),
			"a folder beside the settings is not the settings",
		).toBe(true);
	});

	it("is read through a link under the settings where the home is named by a link", () => {
		const kept = join(home, ".config", "kept", "config.json");
		laid(kept);
		mkdirSync(dirname(file), { recursive: true });
		symlinkSync(kept, file);
		const named = join(root, "named");
		symlinkSync(home, named);
		expect(
			strayed(ownConfig(named)),
			"a home reached by a link is judged by where it leads",
		).toBe(false);
		expect(toldChangeHost(named)).toBe(HOST);
	});

	// A config read past a link a command laid, and taken away again
	// before the look after the read: by the disk alone no config then
	// stands past the link, and such a link is let by. The config said
	// a section, so it counts as standing though it is gone.
	it("tells nothing where a config was read past a link out and is gone again by the second look", () => {
		const outside = join(root, "writable");
		const there = join(outside, "config.json");
		mkdirSync(dirname(file), { recursive: true });
		const swapped = (path: string) => {
			rmSync(dirname(file), { recursive: true });
			laid(there);
			symlinkSync(outside, dirname(file));
			const loaded = loadPackageConfigSync(path);
			rmSync(there);
			return loaded;
		};

		const own = ownConfig(home, LINKS_ON_DISK, swapped);

		expect(
			strayed(own),
			"a config that said a section stands for the second look, gone or not",
		).toBe(true);
	});

	// What a command lays while the file is read is judged by the look
	// after the read: the plain file is read, and its folder is a link
	// out, a config standing past it, by the time the read is done.
	it("tells nothing where a folder on the way became a link out while the file was read", () => {
		laid(file);
		const outside = join(root, "writable");
		laid(join(outside, "config.json"));
		const swapped = (path: string) => {
			const loaded = loadPackageConfigSync(path);
			rmSync(dirname(file), { recursive: true });
			symlinkSync(outside, dirname(file));
			return loaded;
		};

		expect(
			strayed(ownConfig(home, LINKS_ON_DISK, swapped)),
			"a link laid after the first look must leave the config strayed",
		).toBe(true);
	});

	// A link out with no config past it is a machine that names
	// nothing, as a home whose settings folder is a checkout's link is:
	// nothing was read, so nothing a command wrote was trusted.
	it("names nothing, and is no stray, where a folder on the way is a link out to a folder holding no config", () => {
		const outside = join(root, "writable");
		mkdirSync(outside);
		mkdirSync(dirname(dirname(file)), { recursive: true });
		symlinkSync(outside, dirname(file));

		const own = ownConfig(home);

		expect(strayed(own), "a link past which no config stands").toBe(false);
		expect(own).toMatchObject({ ok: true });
		expect(toldChangeHost(home)).toBeUndefined();
	});

	it("says why in fixed words that end on what mends it", () => {
		expect(STRAYED).toBe(
			"this machine's own package config is reached through a link that leads out of the home folder's settings, back into them by a second link, up out of a folder it names or nowhere, or that can't be followed, where a fenced command could have written it (the file itself, laid plain in plain folders under the home folder's .config, mends it)",
		);
	});

	it("tells nothing where the settings entry is itself a link out of the home", () => {
		const outside = join(root, "skiff");
		laid(join(outside, "pi", "agentic-harness.pi", "config.json"));
		symlinkSync(outside, join(home, ".config"));
		expect(
			strayed(ownConfig(home)),
			"a settings entry that is a link out must leave the config strayed",
		).toBe(true);
	});
});
