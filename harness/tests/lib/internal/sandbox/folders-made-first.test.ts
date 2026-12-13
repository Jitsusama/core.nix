import {
	lstatSync,
	mkdirSync,
	mkdtempSync,
	rmSync,
	statSync,
	symlinkSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { makeFoldersFirst } from "../../../../lib/internal/sandbox/sandbox.ts";

let scratch: string | null = null;

afterEach(() => {
	if (scratch) rmSync(scratch, { recursive: true, force: true });
	scratch = null;
});

function home(): string {
	scratch = mkdtempSync(join(tmpdir(), "folders-made-first-"));
	return scratch;
}

/** Where the scripts a machine runs by a road's name lie, in a home folder. */
const ROADS = ".local/state/rooms";

describe("the folders made before a fence is laid", () => {
	it("makes the road scripts' folder where the home's .local stands, so no command inside makes it", () => {
		const at = home();
		mkdirSync(join(at, ".local"));

		makeFoldersFirst(at);

		const made = statSync(join(at, ROADS), { throwIfNoEntry: false });
		expect(made?.isDirectory(), "a folder").toBe(true);
		expect((made?.mode ?? 0) & 0o777, "the person's alone").toBe(0o700);
	});

	// Made where no shell has run yet, a machine with no desktop among
	// them: an empty folder is the cost of a command inside making none.
	it("makes the desktop shell's state folder too, the person's alone", () => {
		const at = home();
		mkdirSync(join(at, ".local"));

		makeFoldersFirst(at);

		const made = statSync(join(at, ".local/state/quickshell"), {
			throwIfNoEntry: false,
		});
		expect(made?.isDirectory(), "a folder").toBe(true);
		expect((made?.mode ?? 0) & 0o777, "the person's alone").toBe(0o700);
	});

	// Made where no portal has run yet: a link a command laid at the
	// folder's name would be followed by every write the portal makes.
	it("makes the person's portal's state folder too, the person's alone", () => {
		const at = home();
		mkdirSync(join(at, ".local"));

		makeFoldersFirst(at);

		const made = statSync(join(at, ".local/state/portal"), {
			throwIfNoEntry: false,
		});
		expect(made?.isDirectory(), "a folder").toBe(true);
		expect((made?.mode ?? 0) & 0o777, "the person's alone").toBe(0o700);
	});

	// The portal makes these at his first line, outside every fence: a
	// command begun before that would read what he types from then on.
	it.each(["history", "searches"])(
		"makes the folder of the portal's %s too, so a fence begun before his first line empties it",
		(typed) => {
			const at = home();
			mkdirSync(join(at, ".local"));

			makeFoldersFirst(at);

			const made = statSync(join(at, ".local/state/portal", typed), {
				throwIfNoEntry: false,
			});
			expect(made?.isDirectory(), "a folder").toBe(true);
			expect((made?.mode ?? 0) & 0o777, "the person's alone").toBe(0o700);
		},
	);

	// The shell runs the compiled code it finds in its cache, so the
	// folder is there before a command inside could make it and fill it.
	it("makes the desktop shell's cache folder where the home's .cache stands, the person's alone", () => {
		const at = home();
		mkdirSync(join(at, ".cache"));

		makeFoldersFirst(at);

		const made = statSync(join(at, ".cache/quickshell"), {
			throwIfNoEntry: false,
		});
		expect(made?.isDirectory(), "a folder").toBe(true);
		expect((made?.mode ?? 0) & 0o777, "the person's alone").toBe(0o700);
		expect(
			statSync(join(at, ".local"), { throwIfNoEntry: false }),
			"a .local made beside it",
		).toBe(undefined);
	});

	it("leaves one a keeper laid as it stands", () => {
		const at = home();
		mkdirSync(join(at, ROADS), { recursive: true, mode: 0o755 });

		makeFoldersFirst(at);

		expect(statSync(join(at, ROADS)).mode & 0o777).toBe(0o755);
	});

	it("makes none in a home with no .local, where nothing could be laid", () => {
		const at = home();

		makeFoldersFirst(at);

		expect(statSync(join(at, ".local"), { throwIfNoEntry: false })).toBe(
			undefined,
		);
	});
});

// A machine's own folder row lies where a command may write, unless a
// read-only entry holds it: made first, the fence empties it, so no
// command lays a file or a link at its name before its program does.
describe("a machine's own folder rows, made before a fence is laid", () => {
	const TOOL = ".local/state/tideline/";

	it("makes one where the folder above it stands, the person's alone", () => {
		const at = home();
		mkdirSync(join(at, ".local/state"), { recursive: true });

		makeFoldersFirst(at, [TOOL]);

		const made = statSync(join(at, ".local/state/tideline"), {
			throwIfNoEntry: false,
		});
		expect(made?.isDirectory(), "a folder").toBe(true);
		expect((made?.mode ?? 0) & 0o777, "the person's alone").toBe(0o700);
	});

	it("makes none where the folder above it isn't there, nor that folder", () => {
		const at = home();
		mkdirSync(join(at, ".local/state"), { recursive: true });

		makeFoldersFirst(at, [".local/state/shoal/skiff/"]);

		expect(
			statSync(join(at, ".local/state/shoal"), { throwIfNoEntry: false }),
		).toBe(undefined);
	});

	it("makes no file row's place, nor a folder for it", () => {
		const at = home();
		mkdirSync(join(at, ".local/state"), { recursive: true });

		makeFoldersFirst(at, [".local/state/osprey"]);

		expect(
			statSync(join(at, ".local/state/osprey"), { throwIfNoEntry: false }),
		).toBe(undefined);
	});

	it.each([
		["a file", (place: string) => writeFileSync(place, "kept")],
		["a link", (place: string) => symlinkSync("/nowhere/kestrel", place)],
	])("leaves %s that stands at a row's place as it is", (_what, lay) => {
		const at = home();
		mkdirSync(join(at, ".local/state"), { recursive: true });
		const place = join(at, ".local/state/tideline");
		lay(place);

		makeFoldersFirst(at, [TOOL]);

		expect(
			lstatSync(place).isDirectory(),
			"what stood at the row's place was replaced by a folder",
		).toBe(false);
	});

	// Nothing inside writes there, so no command could lay anything at
	// the name, and an empty folder found there may mean something to
	// the program whose settings they are.
	it("makes none within a read-only entry of the home, where no command writes", () => {
		const at = home();
		mkdirSync(join(at, ".config/tern"), { recursive: true });

		makeFoldersFirst(at, [".config/tern/tideline/"]);

		expect(
			statSync(join(at, ".config/tern/tideline"), {
				throwIfNoEntry: false,
			}),
		).toBe(undefined);
	});
});
