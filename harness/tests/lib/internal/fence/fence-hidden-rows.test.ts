/**
 * A machine's rows held against the disk each time they are read: a
 * row whose place is a link is refused, whatever the link leads to,
 * and so is one the disk spells otherwise than the row does. A link
 * laid on the way to the config while it was read is judged too. A
 * row whose place holds nothing is refused nothing and told by its
 * number, since a row naming the wrong place looks the same. The
 * rows' reading itself is fence-hidden.test.ts's.
 */

import fs from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import type { ConfigLoadResult } from "../../../../lib/internal/config/loader.ts";
import {
	type MachineAsk,
	machineHidden,
} from "../../../../lib/internal/fence/fence-hidden.ts";
import {
	foundSaid,
	rowsWithNothing,
} from "../../../../lib/internal/fence/fence-hidden-rows.ts";

// A Mac's volume opens a name in another case, or folded otherwise, as
// the folder it names, and its profile's rule is laid at the row's
// place with its links followed and its names as written, which the
// path a command opens then doesn't bear. No disk here does that, so
// both readings are handed in: the place as its volume spells it
// (`spelt`) and with its links followed, each name as written
// (`followed`).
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
			followed: (path) => path,
			...ask,
		});

	const KEPT = { home: ".local/state/kestrel/" };

	/**
	 * Hold `hidden` to a refusal of the link out at `linked` that carries
	 * no row: what was read past it may be a command's own writing, so it
	 * is neither hidden nor shown as read.
	 */
	const refusedPast = (hidden: ReturnType<typeof hiddenBy>, linked: string) => {
		expect(hidden).toEqual({
			refused: expect.stringContaining(
				`leads out of the home folder's .config, where the fence keeps nothing from a command (${linked})`,
			),
		});
	};

	// A command that turns a folder on the way to the config into a link
	// out, after the links were judged and before the file was read, had
	// its own file read through that link: the links are judged again
	// once it is read, and what was read is the command's, so the
	// refusal carries none of it.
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

		refusedPast(hidden, linked);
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

		refusedPast(hidden, linked);
	});

	/** A link out at pi's folder, with nothing standing where it leads by the second look. */
	const goneAgain = {
		pointsTo: (path: string) =>
			path === `${HOME}/.config/pi` ? "/srv/kestrel" : undefined,
		leads: (path: string) => path.replace(`${HOME}/.config/pi`, "/srv/kestrel"),
		stands: () => false,
	};

	// A file that was opened and isn't JSON was there to open: it said
	// a config stood past the link, as rows would have.
	it("refuse the link, not the file, where a config that isn't JSON was read past a link out and is gone again", () => {
		const hidden = hiddenBy([KEPT], {
			load: (): ConfigLoadResult => ({
				ok: false,
				path: PATH,
				how: "parse",
				error: "",
			}),
			links: goneAgain,
		});

		expect(hidden).toMatchObject({
			refused: expect.stringContaining(
				"leads out of the home folder's .config, where the fence keeps nothing from a command",
			),
		});
		expect(hidden, "nothing was read as rows").not.toHaveProperty("read");
	});

	// A file that couldn't be opened said nothing of a config: the
	// person is told of the file, not sent to take away a config that
	// may not be there.
	it("refuse the file, not the link, where nothing could be opened past a link out", () => {
		const hidden = hiddenBy([KEPT], {
			load: (): ConfigLoadResult => ({
				ok: false,
				path: PATH,
				how: "read",
				code: "ENOTDIR",
				error: "",
			}),
			links: goneAgain,
		});

		expect(hidden).toMatchObject({
			refused: expect.stringContaining("ENOTDIR"),
		});
		expect(
			(hidden as { refused: string }).refused,
			"the link's refusal was given for a file that couldn't be opened",
		).not.toContain("leads out of the home folder's .config");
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
			{ home: ".local/state/t\u00e9rn/" },
			"folder" as const,
			`${HOME}/.local/state/te\u0301rn`,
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

	/** The home, reached through a link to another volume. */
	const moved = (path: string) => path.replace(HOME, "/Volumes/tern/someone");
	/** The folder above the rows, a link to another volume. */
	const aside = (path: string) =>
		path.replace(`${HOME}/.local/state`, "/Volumes/tern/skiff");

	it.each([
		["a home reached through a link", moved],
		["a folder above it that is a link", aside],
	])("take a row the disk spells as the row does, past %s", (_what, led) => {
		const hidden = hiddenBy([KEPT], {
			kind: () => "folder",
			spelt: led,
			followed: led,
		});

		expect(hidden).toEqual({ places: [KEPT], from: PATH });
	});

	// The rule is laid past the link by the row's own spelling, so a
	// link on the way makes a row in another case no better.
	it.each([
		["a home reached through a link", moved],
		["a folder above it that is a link", aside],
	])("refuse a row the disk spells otherwise past %s", (_what, led) => {
		const row = { home: ".local/state/Kestrel/" };
		const hidden = hiddenBy([row], {
			kind: () => "folder",
			spelt: (path) => led(path).replace("Kestrel", "kestrel"),
			followed: led,
		});

		expect(hidden).toMatchObject({
			refused: expect.stringContaining(
				"row 1 of the places this machine hides of its own isn't spelt as the disk spells its place",
			),
			read: [row],
		});
	});

	// A link above the row that is named in another case than what it
	// leads to is followed by both readings, so the row is as the disk
	// spells it.
	it("take a row past a link whose own name differs from where it leads by case alone", () => {
		const row = { home: ".local/state/shoal/token" };
		const led = (path: string) => path.replace("/shoal/", "/Shoal/");
		const hidden = hiddenBy([row], {
			kind: () => "file",
			spelt: led,
			followed: led,
		});

		expect(hidden).toEqual({ places: [row], from: PATH });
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
		fs.mkdirSync(dirname(configOf(home)), { recursive: true });
		fs.writeFileSync(
			configOf(home),
			JSON.stringify({ sections: { workplace: { hidden: rows } } }),
		);
	};

	/** The refusal for row `row`, a link on the disk at `place`. */
	const linked = (row: number, place: string) =>
		`row ${row} of the places this machine hides of its own is a link on the disk (${configOf(home)}), which a command may have laid to lead elsewhere, so the fence would hide nothing sure there and nothing fenced runs. Take the link away (rm -- '${place}'), or where it is meant and leads within the home folder, name the place it leads to in the row instead; a place outside the home no row hides, so move what is kept there into the home or take the row out. No fenced session can mend that row: a session outside the fence does. Sessions outside the fence run as they did.`;

	const TOOL = { home: ".local/state/tideline/" };
	const TOKEN = { home: ".local/state/shoal/token" };

	beforeEach(() => {
		home = fs.mkdtempSync(join(tmpdir(), "fence-hidden-rows-"));
		fs.mkdirSync(join(home, ".local/state/shoal"), { recursive: true });
	});

	afterEach(() => {
		fs.rmSync(home, { recursive: true, force: true });
	});

	it.each([
		[
			"a folder row's, leading to a folder",
			TOOL,
			() => {
				fs.mkdirSync(join(home, "skiff"));
				return join(home, "skiff");
			},
		],
		["a folder row's, leading nowhere", TOOL, () => join(home, "skiff")],
		[
			"a folder row's, leading out of the home",
			TOOL,
			() => join(dirname(home), "osprey"),
		],
		[
			"a file row's, leading to a file",
			TOKEN,
			() => {
				fs.writeFileSync(join(home, "osprey"), "");
				return join(home, "osprey");
			},
		],
	])("refuse a link at %s", (_what, row, target) => {
		naming([{ home: ".local/state/kestrel/" }, row]);
		const place = join(home, row.home.replace(/\/$/, ""));
		fs.symlinkSync(target(), place);

		expect(machineHidden(home, { env: {} })).toEqual({
			refused: linked(2, place),
			read: [{ home: ".local/state/kestrel/" }, row],
		});
	});

	// The command is read by whoever is stopped and run as it stands,
	// so a place holding a space or a quote is one word to their shell.
	it("names the place of the wrong kind as one word to a shell, whatever it holds", () => {
		const nest = { home: ".local/state/skiff's nest/" };
		naming([nest]);
		fs.writeFileSync(join(home, ".local/state/skiff's nest"), "");

		expect(machineHidden(home, { env: {} })).toEqual({
			refused: `row 1 of the places this machine hides of its own names a file with a closing "/" (${configOf(home)}), so the fence would hide nothing there and nothing fenced runs. Mend the row's closing stroke, or where the row is as meant, take away the file at its place (rm -- '${home}/.local/state/skiff'\\''s nest'). No fenced session can mend that file: a session outside the fence does. Sessions outside the fence run as they did.`,
			read: [nest],
		});
	});

	it("take a row whose place lies past a folder that is a link", () => {
		fs.mkdirSync(join(home, "tern/tideline"), { recursive: true });
		fs.rmSync(join(home, ".local/state"), { recursive: true });
		fs.symlinkSync(join(home, "tern"), join(home, ".local/state"));
		naming([TOOL]);

		expect(machineHidden(home, { env: {} })).toEqual({
			places: [TOOL],
			from: configOf(home),
		});
	});
});

// A row whose place isn't there, or holds nothing, is laid as any
// other and nothing probes it, and a folder row's place is made before
// a fence, so a slip in a row's name stands as an empty folder and
// reads as whole. Its number is what tells the person who wrote it.
describe("a machine's rows whose places hold nothing", () => {
	let home: string;

	beforeEach(() => {
		home = fs.mkdtempSync(join(tmpdir(), "fence-rows-found-"));
		fs.mkdirSync(join(home, ".local/state/tideline/skiff"), {
			recursive: true,
		});
		fs.mkdirSync(join(home, ".local/state/kestrel"));
		fs.mkdirSync(join(home, ".local/state/shoal"));
		fs.writeFileSync(join(home, ".local/state/shoal/token"), "t");
	});

	afterEach(() => {
		fs.rmSync(home, { recursive: true, force: true });
	});

	it("are told by their numbers: a folder that holds nothing, one that isn't there and a file that isn't", () => {
		expect(
			rowsWithNothing(
				[
					{ home: ".local/state/tideline/" },
					{ home: ".local/state/kestrel/" },
					{ home: ".local/state/shoal/token" },
					{ home: ".local/state/osprey/" },
					{ home: ".local/state/shoal/login" },
				],
				home,
			),
		).toEqual([2, 4, 5]);
	});

	it("are none where each row's place holds something, and where no row is named", () => {
		expect({
			each: rowsWithNothing(
				[
					{ home: ".local/state/tideline/" },
					{ home: ".local/state/shoal/token" },
				],
				home,
			),
			unnamed: rowsWithNothing([], home),
		}).toEqual({ each: [], unnamed: [] });
	});

	it.each([
		["nothing of a machine that names no row", 0, [], ""],
		[
			"that each found its place, where each did",
			3,
			[],
			", each naming a place that holds something",
		],
		[
			"the one row whose place holds nothing, and what to check",
			3,
			[2],
			"; row 2 names a place that holds nothing yet, as a row naming the wrong place would: where it should hold something, check the row against a listing of the folder above it",
		],
		[
			"each row whose place holds nothing, and what to check",
			3,
			[1, 3],
			"; rows 1, 3 name places that hold nothing yet, as a row naming the wrong place would: where one should hold something, check its row against a listing of the folder above it",
		],
	])(
		"are said after the count of rows read: %s",
		(_what, rows, nothing, said) => {
			expect(foundSaid(rows, nothing)).toBe(said);
		},
	);
});
