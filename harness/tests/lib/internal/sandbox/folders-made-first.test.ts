import fs, {
	chmodSync,
	mkdirSync,
	mkdtempSync,
	rmSync,
	statSync,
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

	// Made where no agents daemon has run yet: a link a command laid at
	// the folder's name would be followed by every write the daemon makes.
	it("makes the agents daemon's state folder too, the person's alone", () => {
		const at = home();
		mkdirSync(join(at, ".local"));

		makeFoldersFirst(at);

		const made = statSync(join(at, ".local/state/agents"), {
			throwIfNoEntry: false,
		});
		expect(made?.isDirectory(), "a folder").toBe(true);
		expect((made?.mode ?? 0) & 0o777, "the person's alone").toBe(0o700);
	});

	// Made where none of the five has run yet: a link a command laid
	// at the folder's name would be followed by every write its
	// program makes from outside the fence, and a clone laid whole
	// would be the one the watch's git, the to-do daemon's or the
	// quest backup's reads.
	it.each([
		["the pains' listener's state folder", ".local/state/pain-points"],
		["the folder of the readers' marks", ".local/state/sense-reader"],
		[
			"the folder of the clone the delivery watch keeps",
			".local/state/cadence/core.git",
		],
		["the folder of the to-do daemon's own clone", ".local/state/to-do"],
		[
			"the folder of the quest backup's repository",
			".local/share/quest-backup",
		],
	])("makes %s too, the person's alone", (_what, folder) => {
		const at = home();
		mkdirSync(join(at, ".local"));

		makeFoldersFirst(at);

		const made = statSync(join(at, folder), { throwIfNoEntry: false });
		expect(made?.isDirectory(), "a folder").toBe(true);
		expect((made?.mode ?? 0) & 0o777, "the person's alone").toBe(0o700);
	});

	// Made where no session has opened the store yet, and no stop was
	// ever made: a folder a command laid there, or a link at its name,
	// would hold the words pi says in every prompt after, or the
	// stops it holds every session by.
	it.each([
		[
			"the learned rules' folder",
			".local/share/pi/agentic-harness.pi/governance",
		],
		["the memory store's folder", ".local/state/agentic-harness"],
		["the folder of what is on top", ".local/state/mission/top"],
		["the folder of the safe word's stops", ".local/state/pineapple/stops"],
	])("makes %s too, the person's alone", (_what, folder) => {
		const at = home();
		mkdirSync(join(at, ".local"));

		makeFoldersFirst(at);

		const made = statSync(join(at, folder), { throwIfNoEntry: false });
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
		mkdirSync(join(at, ROADS), { recursive: true });
		// Set after it is made: a mode given as it is made is cut by the
		// mask the run was started under, which need not leave 0755.
		chmodSync(join(at, ROADS), 0o755);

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
describe("the folder rows a command could write at, made before a fence is laid", () => {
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

	// A command may write the folder above, so it can lay a link there
	// before the row's own folder is: made through it, the folder would
	// land wherever the command aimed it, by the harness's hand.
	it.each([
		["the folder above it", ".local/state/shoal"],
		["a folder further above it", ".local/state"],
	])("makes none through a link at %s", (_what, linked) => {
		const at = home();
		const aimed = join(at, "aimed");
		mkdirSync(join(aimed, "shoal"), { recursive: true });
		mkdirSync(join(at, ".local"), { recursive: true });
		if (linked === ".local/state") {
			fs.symlinkSync(aimed, join(at, linked));
		} else {
			mkdirSync(join(at, ".local/state"));
			fs.symlinkSync(join(aimed, "shoal"), join(at, linked));
		}

		makeFoldersFirst(at, [".local/state/shoal/skiff/"]);

		expect(
			statSync(join(aimed, "shoal/skiff"), { throwIfNoEntry: false }),
			"a folder was made where the link leads",
		).toBe(undefined);
	});

	// The home is read-only to a command, and an entry the person
	// browses to every session but the one working in it, so nothing
	// inside could lay anything at either name.
	it.each([
		["at the home's top", ".tideline/", ".tideline"],
		["in an entry the person browses", "osprey/shoal/", "osprey/shoal"],
	])("makes none %s, where no command writes", (_where, row, place) => {
		const at = home();
		mkdirSync(join(at, "osprey"));

		makeFoldersFirst(at, [row]);

		expect(statSync(join(at, place), { throwIfNoEntry: false })).toBe(
			undefined,
		);
	});

	// Nothing was read of what each of those programs takes an empty
	// folder found there to mean, so the package's own are left, but
	// the one whose program's owner said it: the sites' server's, which
	// a command could otherwise make, or lay a link at, before it.
	it("makes none of the package's own hidden folders but the one the sites' server keeps its word in", () => {
		const at = home();
		mkdirSync(join(at, ".local/share"), { recursive: true });
		mkdirSync(join(at, ".local/state"), { recursive: true });
		// Each folder above a row standing, so only the choosing leaves it.
		mkdirSync(join(at, ".config"));
		mkdirSync(join(at, ".mozilla"));

		makeFoldersFirst(at);

		for (const left of [
			".zsh_sessions",
			".local/share/keyrings",
			".local/state/zsh",
			".config/google-chrome",
			".mozilla/firefox",
		]) {
			expect(
				statSync(join(at, left), { throwIfNoEntry: false }),
				`${left} was made`,
			).toBe(undefined);
		}
		const word = fs.lstatSync(join(at, ".local/state/local-sites-word"));
		expect(word.isDirectory(), "the word's folder, made").toBe(true);
		expect(word.mode & 0o777, "the person's alone").toBe(0o700);
	});

	it("makes the word's folder through no link above it", () => {
		const at = home();
		const aimed = join(at, "aimed");
		mkdirSync(aimed);
		mkdirSync(join(at, ".local"));
		fs.symlinkSync(aimed, join(at, ".local/state"));

		makeFoldersFirst(at);

		expect(
			statSync(join(aimed, "local-sites-word"), { throwIfNoEntry: false }),
			"a folder was made where the link leads",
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
		["a file", (place: string) => fs.writeFileSync(place, "kept")],
		["a link", (place: string) => fs.symlinkSync("/nowhere/kestrel", place)],
	])("leaves %s that stands at a row's place as it is", (_what, lay) => {
		const at = home();
		mkdirSync(join(at, ".local/state"), { recursive: true });
		const place = join(at, ".local/state/tideline");
		lay(place);

		makeFoldersFirst(at, [TOOL]);

		expect(
			fs.lstatSync(place).isDirectory(),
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
