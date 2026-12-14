/**
 * A machine's own rows read past a link on the way to its config, on a
 * disk: a link that leads out of the home folder's settings is refused,
 * since the fence keeps nothing from a command there, and one that
 * stays within them is read through. A link that leads nowhere is
 * fence-hidden.test.ts's, with the rows' reading itself.
 */

import fs from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { machineHidden } from "../../../../lib/internal/fence/fence-hidden.ts";
import {
	CLIMBS_BACK,
	configOf,
	LEADS_OUT,
	naming,
	SECOND_LINK,
	STRAYED_UNTOLD,
	TOOL,
} from "./support/hidden-words.ts";

describe("a machine's own rows past a link on the way to its config", () => {
	let home = "";

	/** The refusal for the link at `linked`, which does `what`. */
	const refusal = (what: string, linked: string) => ({
		refused: `a link on the way to this machine's package config ${what} (${linked}), ${STRAYED_UNTOLD}`,
	});

	/** What the home's own config names, read through. */
	const read = (at: string = home) => ({
		places: [TOOL],
		from: configOf(at),
	});

	beforeEach(() => {
		home = fs.mkdtempSync(join(tmpdir(), "machine-hidden-links-"));
		fs.mkdirSync(dirname(configOf(home)), { recursive: true });
	});

	afterEach(() => {
		fs.rmSync(home, { recursive: true, force: true });
	});

	// The fence keeps the home's `.config` and not where a link in it
	// leads, so rows read through a link out of it are rows a fenced
	// command may have rewritten, with nothing to say they were.
	it.each([
		["the config itself", (at: string) => configOf(at)],
		["a folder above it", (at: string) => dirname(configOf(at))],
		["the home's settings folder", (at: string) => join(at, ".config")],
	])(
		"refuse where %s is a link out of the home's settings, though it names rows",
		(_what, linked) => {
			const kept = join(home, "osprey");
			naming(join(home, ".config"), [TOOL]);
			fs.renameSync(linked(home), kept);
			fs.symlinkSync(kept, linked(home));

			expect(machineHidden(home, { env: {} })).toEqual(
				refusal(LEADS_OUT, linked(home)),
			);
		},
	);

	// The line the fence keeps is the settings folder itself: a
	// folder beside it whose name opens the same way is outside it.
	it("refuse a link to a folder beside the settings whose name opens as theirs does", () => {
		const beside = join(home, ".config-osprey");
		naming(join(home, ".config"), [TOOL]);
		const linked = dirname(configOf(home));
		fs.renameSync(linked, beside);
		fs.symlinkSync(beside, linked);

		expect(machineHidden(home, { env: {} })).toEqual(
			refusal(LEADS_OUT, linked),
		);
	});

	// What stands at the config can't be told where a folder above it
	// can't be searched: it is judged as standing, so a link out is
	// refused rather than let by as leading to no config. An account
	// that searches every folder finds the config and refuses too, so
	// run as that account the case would prove nothing.
	it.skipIf(process.getuid?.() === 0)(
		"refuse a link out of the settings where the config can't be told to stand",
		() => {
			const kept = join(home, "osprey");
			naming(join(home, ".config"), [TOOL]);
			fs.renameSync(join(home, ".config"), kept);
			fs.symlinkSync(kept, join(home, ".config"));
			fs.chmodSync(join(kept, "pi"), 0o000);
			try {
				expect(machineHidden(home, { env: {} })).toEqual(
					refusal(LEADS_OUT, join(home, ".config")),
				);
			} finally {
				fs.chmodSync(join(kept, "pi"), 0o700);
			}
		},
	);

	// A target that names a folder and climbs back out of it reads as
	// pointing straight into the settings, but leads wherever that
	// folder does: a link there, which a command may move, would take
	// the config with it.
	it("refuse a link whose target climbs back out of a folder it names", () => {
		const kept = join(home, ".config", "osprey");
		naming(join(home, ".config"), [TOOL]);
		fs.renameSync(configOf(home), kept);
		fs.mkdirSync(join(home, "tern"));
		fs.symlinkSync(join(home, "tern"), join(home, "skiff"));
		fs.symlinkSync(`${join(home, "skiff")}/../.config/osprey`, configOf(home));

		expect(machineHidden(home, { env: {} })).toEqual(
			refusal(CLIMBS_BACK, configOf(home)),
		);
	});

	// A target written from where the link lies is followed from the
	// folder that holds the link, and a climb that leads it names no
	// folder to climb out of.
	it.each([
		["beside it", "osprey"],
		["up from its folder within the settings", "../../osprey"],
	])(
		"read through a link whose target is written from where it lies, %s",
		(_where, to) => {
			naming(join(home, ".config"), [TOOL]);
			fs.renameSync(configOf(home), join(dirname(configOf(home)), to));
			fs.symlinkSync(to, configOf(home));

			expect(machineHidden(home, { env: {} })).toEqual(read());
		},
	);

	// The folder that holds such a link may itself be a link, and the
	// target is followed from where that folder leads, as the disk
	// follows it, not from where the folder is spelt.
	it("read through a link written from where it lies, in a folder that is a link", () => {
		const settings = join(home, ".config");
		naming(settings, [TOOL]);
		fs.renameSync(configOf(home), join(settings, "tern.json"));
		fs.rmSync(dirname(configOf(home)), { recursive: true });
		fs.mkdirSync(join(settings, "osprey"));
		fs.symlinkSync(join(settings, "osprey"), dirname(configOf(home)));
		fs.symlinkSync("../tern.json", join(settings, "osprey", "config.json"));

		expect(machineHidden(home, { env: {} })).toEqual(read());
	});

	it("refuse a link whose target, written from where it lies, climbs out of the settings", () => {
		naming(join(home, ".config"), [TOOL]);
		fs.renameSync(configOf(home), join(home, "osprey"));
		fs.symlinkSync("../../../osprey", configOf(home));

		expect(machineHidden(home, { env: {} })).toEqual(
			refusal(LEADS_OUT, configOf(home)),
		);
	});

	// A link at pi's folder that points at the settings folder
	// itself leads to what the fence keeps, at its very edge.
	it("read through a link that points at the settings folder itself", () => {
		const settings = join(home, ".config");
		fs.rmSync(join(settings, "pi"), { recursive: true, force: true });
		fs.symlinkSync(settings, join(settings, "pi"));
		naming(settings, [TOOL]);

		expect(machineHidden(home, { env: {} })).toEqual(read());
	});

	// A link that comes back into the settings by way of a second
	// link rests on that one, which lies where a command may write
	// and could be led to any file in the settings that names no row.
	it("refuse a link that reaches the settings again through a second link", () => {
		const kept = join(home, ".config", "osprey");
		const between = join(home, "skiff");
		naming(join(home, ".config"), [TOOL]);
		fs.renameSync(configOf(home), kept);
		fs.symlinkSync(kept, between);
		fs.symlinkSync(between, configOf(home));

		expect(machineHidden(home, { env: {} })).toEqual(
			refusal(SECOND_LINK, configOf(home)),
		);
	});

	// A home spelt through a link above it is the same home: a link
	// written from the spelling and one written from where it leads
	// point at the one place.
	it("read through a link within the settings of a home spelt through a link", () => {
		const spelt = `${home}-spelt`;
		fs.symlinkSync(home, spelt);
		try {
			const kept = join(spelt, ".config", "osprey");
			naming(join(home, ".config"), [TOOL]);
			fs.renameSync(configOf(home), join(home, ".config", "osprey"));
			fs.symlinkSync(kept, configOf(home));

			expect(machineHidden(spelt, { env: {} })).toEqual(read(spelt));
		} finally {
			fs.rmSync(spelt, { force: true });
		}
	});

	// A config that names none may be one a command took the rows
	// out of, so what it says isn't asked.
	it("refuse a config reached through a link out of the home's settings, though it names no rows", () => {
		const kept = join(home, "osprey");
		fs.writeFileSync(configOf(home), "{}");
		fs.renameSync(join(home, ".config"), kept);
		fs.symlinkSync(kept, join(home, ".config"));

		expect(machineHidden(home, { env: {} })).toEqual(
			refusal(LEADS_OUT, join(home, ".config")),
		);
	});

	// A home whose settings are a link, as a Mac's may be, with no
	// config where it leads: there are no rows to take away, so it
	// names none as any home with no config does.
	it("are none where the home's settings are a link out and no config lies where it leads", () => {
		const kept = join(home, "osprey");
		fs.rmSync(configOf(home), { force: true });
		fs.renameSync(join(home, ".config"), kept);
		fs.symlinkSync(kept, join(home, ".config"));

		expect(machineHidden(home, { env: {} })).toEqual({
			places: [],
			from: configOf(home),
		});
	});

	// A link that stays within the settings leads to what the fence
	// keeps, so its rows are the machine's as any are.
	it.each([
		["the config itself", (at: string) => configOf(at)],
		["a folder above it", (at: string) => dirname(configOf(at))],
	])(
		"read through where %s is a link that stays within the home's settings",
		(_what, linked) => {
			const kept = join(home, ".config", "osprey");
			naming(join(home, ".config"), [TOOL]);
			fs.renameSync(linked(home), kept);
			fs.symlinkSync(kept, linked(home));

			expect(machineHidden(home, { env: {} })).toEqual(read());
		},
	);
});
