/**
 * The keys a fenced command must never move are read from the home
 * folder's own config alone, and only where the file truly lies under
 * the home's settings, which the fence keeps read-only: a config
 * reached through a link out of them tells nothing, and says why.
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
import { deltaTokens } from "../../../../lib/internal/sandbox/delta-token.ts";
import { toldChangeHost } from "../../../../lib/internal/workplace/change-host.ts";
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
	// saying its host: a session's source, told nothing, asks mint for
	// the host this file names, whatever config home pi names.
	it("is what a session's token source asks mint by, whatever config home is named", () => {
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
		const tokens = deltaTokens(
			(_fresh, host) => {
				asked.push(host);
				return "no token";
			},
			() => 0,
			() => undefined,
		);
		tokens();
		expect(asked).toEqual([HOST, HOST]);
	});

	it("names nothing where no file is there, a link that leads nowhere among them", () => {
		expect(ownConfig(home)).toMatchObject({ ok: true });
		expect(toldChangeHost(home), "no file").toBeUndefined();
		mkdirSync(dirname(file), { recursive: true });
		symlinkSync(join(root, "gone.json"), file);
		expect(strayed(ownConfig(home)), "a link that leads nowhere").toBe(false);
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

	it("says why in fixed words that end on what mends it", () => {
		expect(STRAYED).toBe(
			"this machine's own package config is reached through a link out of the home folder's settings, where a fenced command could have written it (the file itself, laid under the home folder's .config, mends it)",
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
