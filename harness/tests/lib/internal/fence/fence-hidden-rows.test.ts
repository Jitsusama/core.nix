/**
 * A machine's rows held against the disk each time they are read: a
 * row whose place is a link is refused, whatever the link leads to.
 * The rows' reading itself is fence-hidden.test.ts's.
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
import { machineHidden } from "../../../../lib/internal/fence/fence-hidden.ts";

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
