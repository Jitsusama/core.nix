/**
 * A machine's rows held against the disk each time they are read: a
 * row whose place is a link is refused, whatever the link leads to,
 * and so is one the disk spells otherwise than the row does. A link
 * laid on the way to the config while it was read is judged too. The
 * rows' reading itself is fence-hidden.test.ts's.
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
import type { ConfigLoadResult } from "../../../../lib/internal/config/loader.ts";
import {
	type MachineAsk,
	machineHidden,
} from "../../../../lib/internal/fence/fence-hidden.ts";

// A Mac's volume opens a name in another case, or folded otherwise, as
// the folder it names, and its profile's rule is laid by the row's
// spelling, which the path a command opens then doesn't bear. No disk
// here does that, so the disk's spelling is handed in.
describe("a machine's rows held against the disk's spelling", () => {
	const HOME = "/home/someone";
	const PATH = `${HOME}/.config/pi/agentic-harness.pi/config.json`;

	/** What the made-up machine hides, naming `rows`, on a disk told by `ask`. */
	const hiddenBy = (rows: readonly { home: string }[], ask: MachineAsk) =>
		machineHidden(HOME, {
			load: (): ConfigLoadResult => ({
				ok: true,
				path: PATH,
				config: { version: 1, sections: { workplace: { hidden: rows } } },
			}),
			links: {
				pointsTo: () => undefined,
				leads: (path) => path,
				stands: () => true,
			},
			env: {},
			...ask,
		});

	const KEPT = { home: ".local/state/kestrel/" };

	// A command that turns a folder on the way to the config into a link
	// out, after the links were judged and before the file was read, had
	// its own file read through that link: the links are judged again
	// once it is read, and what was read is carried as read, not as the
	// machine's rows.
	it("refuse a link out laid on the way to the config while it was read", () => {
		const linked = `${HOME}/.config/pi`;
		let read = false;
		const hidden = hiddenBy([KEPT], {
			load: (): ConfigLoadResult => {
				read = true;
				return {
					ok: true,
					path: PATH,
					config: { version: 1, sections: { workplace: { hidden: [KEPT] } } },
				};
			},
			kind: () => undefined,
			links: {
				pointsTo: (path) =>
					read && path === linked ? "/srv/kestrel" : undefined,
				leads: (path) => (read ? path.replace(linked, "/srv/kestrel") : path),
				stands: () => true,
			},
		});

		expect(hidden).toMatchObject({
			refused: expect.stringContaining(
				`leads out of the home folder's .config, where the fence keeps nothing from a command (${linked})`,
			),
			read: [KEPT],
		});
		expect(
			hidden,
			"what was read through the link hides nothing",
		).not.toHaveProperty("places");
	});

	// A command that makes a config where a link out leads after the
	// first look, and takes it away once it is read, is seen standing by
	// neither look: the read that found rows is what says one stood.
	it("refuse rows read past a link out though their config is gone again", () => {
		const linked = `${HOME}/.config/pi`;
		const hidden = hiddenBy([KEPT], {
			kind: () => undefined,
			links: {
				pointsTo: (path) => (path === linked ? "/srv/kestrel" : undefined),
				leads: (path) => path.replace(linked, "/srv/kestrel"),
				stands: () => false,
			},
		});

		expect(hidden).toMatchObject({
			refused: expect.stringContaining(
				`leads out of the home folder's .config, where the fence keeps nothing from a command (${linked})`,
			),
			read: [KEPT],
		});
		expect(
			hidden,
			"what was read through the link hides nothing",
		).not.toHaveProperty("places");
	});

	it.each([
		[
			"a folder in another case",
			{ home: ".local/state/Tideline/" },
			"folder" as const,
			`${HOME}/.local/state/tideline`,
		],
		[
			"a file under a folder in another case",
			{ home: ".local/state/shoal/token" },
			"file" as const,
			`${HOME}/.local/state/Shoal/token`,
		],
		[
			"a name folded otherwise",
			{ home: ".local/state/caf\u00e9/" },
			"folder" as const,
			`${HOME}/.local/state/cafe\u0301`,
		],
	])("refuse a row the disk spells otherwise: %s", (_what, row, kind, disk) => {
		const hidden = hiddenBy([KEPT, row], {
			kind: (path) => (path.endsWith("kestrel") ? "folder" : kind),
			spelt: (path) =>
				path === HOME || path.endsWith("kestrel") ? path : disk,
		});

		expect(hidden).toEqual({
			refused: `row 2 of the places this machine hides of its own isn't spelt as the disk spells its place (${PATH}), so the fence would hide nothing there and nothing fenced runs. Spell the row as a listing of the folder above its place does. No fenced session can mend that row: a session outside the fence does. Sessions outside the fence run as they did.`,
			read: [KEPT, row],
		});
	});

	it("take a row whose place the disk spells as the row does, past a home spelt through a link", () => {
		const hidden = hiddenBy([KEPT], {
			kind: () => "folder",
			spelt: (path) => path.replace(HOME, "/Volumes/tern/someone"),
		});

		expect(hidden).toEqual({ places: [KEPT], from: PATH });
	});

	it("take a row whose place lies past a link, which is another place and no other spelling", () => {
		const hidden = hiddenBy([KEPT], {
			kind: () => "folder",
			spelt: (path) => path.replace(".local/state", "skiff"),
		});

		expect(hidden).toEqual({ places: [KEPT], from: PATH });
	});

	it("ask the spelling of no row whose place isn't there", () => {
		const asked: string[] = [];

		hiddenBy([KEPT], {
			kind: () => undefined,
			spelt: (path) => {
				asked.push(path);
				return path;
			},
		});

		expect(asked).toEqual([]);
	});
});

describe("a machine's rows held against the disk", () => {
	let home: string;

	/** The home's own config. */
	const configOf = (at: string) =>
		join(at, ".config/pi/agentic-harness.pi/config.json");

	/** Lay the home's config naming `rows`. */
	const naming = (rows: readonly { home: string }[]) => {
		mkdirSync(dirname(configOf(home)), { recursive: true });
		writeFileSync(
			configOf(home),
			JSON.stringify({ sections: { workplace: { hidden: rows } } }),
		);
	};

	/** The refusal for row `row`, a link on the disk. */
	const linked = (row: number) =>
		`row ${row} of the places this machine hides of its own is a link on the disk (${configOf(home)}), which a command may have laid to lead elsewhere, so the fence would hide nothing sure there and nothing fenced runs. Take the link away, or where it is meant, name the place it leads to in the row instead. No fenced session can mend that row: a session outside the fence does. Sessions outside the fence run as they did.`;

	const TOOL = { home: ".local/state/tideline/" };
	const TOKEN = { home: ".local/state/shoal/token" };

	beforeEach(() => {
		home = mkdtempSync(join(tmpdir(), "fence-hidden-rows-"));
		mkdirSync(join(home, ".local/state/shoal"), { recursive: true });
	});

	afterEach(() => {
		rmSync(home, { recursive: true, force: true });
	});

	it.each([
		[
			"a folder row's, leading to a folder",
			TOOL,
			() => {
				mkdirSync(join(home, "skiff"));
				return join(home, "skiff");
			},
		],
		["a folder row's, leading nowhere", TOOL, () => join(home, "skiff")],
		[
			"a file row's, leading to a file",
			TOKEN,
			() => {
				writeFileSync(join(home, "osprey"), "");
				return join(home, "osprey");
			},
		],
	])("refuse a link at %s", (_what, row, target) => {
		naming([{ home: ".local/state/kestrel/" }, row]);
		const place = join(home, row.home.replace(/\/$/, ""));
		symlinkSync(target(), place);

		expect(machineHidden(home, { env: {} })).toEqual({
			refused: linked(2),
			read: [{ home: ".local/state/kestrel/" }, row],
		});
	});

	it("take a row whose place lies past a folder that is a link", () => {
		mkdirSync(join(home, "tern/tideline"), { recursive: true });
		rmSync(join(home, ".local/state"), { recursive: true });
		symlinkSync(join(home, "tern"), join(home, ".local/state"));
		naming([TOOL]);

		expect(machineHidden(home, { env: {} })).toEqual({
			places: [TOOL],
			from: configOf(home),
		});
	});
});
