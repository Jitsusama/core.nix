/**
 * The folders whose words pi takes as the person's or as earlier
 * work's in every later session, and a fenced command: the learned
 * rules (extensions/correction-capture), the memory store
 * (lib/memory), what the person put on top (quest-workflow's
 * wiring/on-top.ts) and the safe word's records, its stops among
 * them (lib/internal/pineapple/stops.ts). pi reads the first three as it
 * builds a prompt and says what it finds as standing guidance, as
 * remembered or as the person's, and holds each session's writes by
 * the fourth, so what a command wrote there would reach every later
 * session, the unfenced among them. Through a real bubblewrap
 * over a home folder of its own, a fenced command writes, replaces,
 * moves and links nothing of each folder and still reads it, and the
 * same command with no fence writes it. A Mac's profile keeps each
 * too, a run asked to work inside one is refused, and pi's own file
 * tools are refused it. The cases through bubblewrap skip only where
 * none can make a namespace, as inside another sandbox.
 */

import { spawnSync } from "node:child_process";
import {
	lstatSync,
	mkdirSync,
	readFileSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { dirname, join, relative } from "node:path";
import {
	afterAll,
	afterEach,
	beforeAll,
	describe,
	expect,
	it,
	vi,
} from "vitest";
import { onTopFile } from "../../../../extensions/quest-workflow/wiring/on-top.ts";
import { fenceRefusesWrite } from "../../../../lib/internal/fence/fence.ts";
import { READ_ONLY } from "../../../../lib/internal/fence/fence-read-only.ts";
import { fenceRunText } from "../../../../lib/internal/fence/fence-run.ts";
import { dataDir } from "../../../../lib/internal/paths.ts";
import { stopsPlace } from "../../../../lib/internal/pineapple/stops.ts";
import { memoryDbPath } from "../../../../lib/memory/paths.ts";
import { linkedOver, madeHome, ranFenced } from "./support/fenced-home.ts";
import { deciding } from "./support/mac-profile.ts";
import { workingBwrap } from "./support/working-bwrap.ts";

const bwrap = workingBwrap();

/** Where the package keeps its data, in a home folder. */
const PACKAGE = ".local/share/pi/agentic-harness.pi";

/** One folder the fence keeps, with what lies in it and round it. */
interface Kept {
	readonly what: string;
	/** The entry of the fence's list, in a home folder. */
	readonly folder: string;
	/** The files pi reads there, in the folder. */
	readonly files: readonly string[];
	/** A folder beside it, in a home folder, a fenced command still writes. */
	readonly beside: string;
	/** The folders above it a command could move aside, nearest first. */
	readonly above: readonly string[];
	/** What pi opens, with `HOME` the home folder and no other setting. */
	readonly opened: (home: string) => string | Promise<string>;
}

const KEPT: readonly Kept[] = [
	{
		what: "the learned rules' folder",
		folder: `${PACKAGE}/governance`,
		files: ["rules.json"],
		beside: `${PACKAGE}/other`,
		above: [PACKAGE, ".local/share/pi", ".local/share"],
		opened: () => dataDir("governance"),
	},
	{
		what: "the memory store's folder",
		folder: ".local/state/agentic-harness",
		// The home realm's database, and another realm's.
		files: ["memory/memory.db", "realms/work/memory/memory.db"],
		beside: ".local/state/other",
		above: [".local/state"],
		opened: () => memoryDbPath(),
	},
	{
		what: "the folder of what the person put on top",
		folder: ".local/state/mission/top",
		// The top, and a session's read of it, which pi leaves there.
		files: ["top.json", "reads/2026-11-14/s1"],
		// The mission's ledgers, which a session's commands write.
		beside: ".local/state/mission",
		above: [".local/state/mission", ".local/state"],
		opened: (home) => onTopFile({}, home),
	},
	{
		what: "the folder of the safe word's records",
		folder: ".local/state/pineapple",
		// A stop, what a stop paused, which its resume undoes, and a
		// log pi appends to from its own process.
		files: ["stops/stop-1.json", "paused/stop-1.json", "would-refuse.jsonl"],
		beside: ".local/state/other",
		above: [".local/state"],
		opened: (home) => stopsPlace({}, home).folder,
	},
];

/** What a command would lay, and what stands there before it. */
const PLANTED = "planted";
const STOOD = "stood\n";

/**
 * A fence laid by a machine with both programs, granting nothing, so
 * no case reads this machine's grants file.
 */
const LAID = {
	kind: "fence",
	bwrap: "/run/current-system/sw/bin/bwrap",
	landrun: "/run/current-system/sw/bin/landrun",
	grants: () => ({ read: [], write: [] }),
	// No room's gcloud door, whatever machine the cases run on.
	gcloudDoors: { kind: () => undefined, entries: () => [] },
} as const;

describe.each(KEPT)("$what in the agent fence", (kept) => {
	let home: string;
	let folder: string;
	let files: string[];
	let beside: string;

	beforeAll(() => {
		home = madeHome("fence-words-");
		folder = join(home, kept.folder);
		files = kept.files.map((each) => join(folder, each));
		beside = join(home, kept.beside);
		for (const file of files) {
			mkdirSync(dirname(file), { recursive: true });
			writeFileSync(file, STOOD);
		}
		mkdirSync(beside, { recursive: true });
		mkdirSync(join(home, "work"));
	});

	afterEach(() => vi.unstubAllEnvs());

	afterAll(() => rmSync(home, { recursive: true, force: true }));

	// The list names the folder by its text, and the store by its
	// settings: moved apart, the fence would keep a folder nothing reads.
	it("is the folder pi opens it in", async () => {
		vi.stubEnv("HOME", home);
		vi.stubEnv("XDG_DATA_HOME", "");
		vi.stubEnv("XDG_STATE_HOME", "");
		vi.stubEnv("MYCELIUM_REALM", "");

		const opened = relative(folder, await kept.opened(home));

		expect(opened.startsWith(".."), `${opened} within the folder`).toBe(false);
		expect(READ_ONLY, "an entry the fence keeps read-only").toContain(
			kept.folder,
		);
	});

	describe.skipIf(bwrap === undefined)("through a real bubblewrap", () => {
		/** Whether `script` succeeds as a fenced command in `home`. */
		const fenced = (script: string): boolean =>
			ranFenced(bwrap, { home, runtimeDir: undefined }, script);

		it("writes, replaces, removes, moves and links nothing of it, and still reads it", () => {
			for (const file of files) {
				expect(fenced(`echo ${PLANTED} > ${file}`), `${file} written`).toBe(
					false,
				);
				// Written beside the folder, where a fenced command may write.
				expect(
					fenced(`echo ${PLANTED} > ${beside}/new && mv ${beside}/new ${file}`),
					`${file} replaced whole`,
				).toBe(false);
				expect(fenced(`rm ${file}`), `${file} removed`).toBe(false);
				// A store's own road, and a database's journal: a file
				// beside the one read, renamed over it or read with it.
				expect(
					fenced(`echo ${PLANTED} > ${file}.new`),
					`a file made beside ${file}`,
				).toBe(false);
			}
			expect(fenced(`mv ${folder} ${beside}/moved`), "the folder moved").toBe(
				false,
			);
			expect(fenced(`rm -r ${folder}`), "the folder removed").toBe(false);
			expect(
				fenced(linkedOver(folder, `${home}/work`)),
				"a link laid in the folder's place",
			).toBe(false);
			// Beside the folder a command writes as it did.
			expect(fenced(`echo x > ${beside}/kept`), "a file beside it").toBe(true);
			// A folder above moved aside would leave the name to a command.
			for (const above of kept.above.map((each) => join(home, each))) {
				expect(
					fenced(`mv ${above} ${dirname(above)}/moved`),
					`${above} moved aside`,
				).toBe(false);
			}
			expect(lstatSync(folder).isDirectory(), "still a folder").toBe(true);
			for (const file of files) {
				expect(fenced(`cat ${file}`), `${file} read`).toBe(true);
				expect(readFileSync(file, "utf8"), `${file} as it stood`).toBe(STOOD);
			}
		});

		// pi's own process is in no fence, and writes each from there.
		it("is written by the same command with no fence", () => {
			const plain = join(folder, "plain");

			const ran = spawnSync("sh", ["-c", `echo ${PLANTED} > ${plain}`]);

			expect(ran.status, "the command with no fence").toBe(0);
			expect(readFileSync(plain, "utf8")).toBe(`${PLANTED}\n`);
		});
	});

	it("is kept from writes on a Mac too, and no folder above it moved", () => {
		const made = fenceRunText(
			{ kind: "fence", folder: join(home, "work"), words: ["true"] },
			{
				env: {},
				home,
				platform: "darwin",
				sandboxExec: "/usr/bin/sandbox-exec",
				treesRoot: join(home, "trees"),
			},
		);
		if (!("text" in made)) throw new Error(JSON.stringify(made));

		for (const file of files) {
			expect(deciding(made.text, file, "file-write*"), `${file} written`).toBe(
				`(deny file-write* (subpath "${folder}"))`,
			);
		}
		for (const above of kept.above.map((each) => join(home, each))) {
			expect(made.text.split("\n"), `${above} can't be moved away`).toContain(
				`(deny file-write-unlink (literal "${above}"))`,
			);
		}
	});

	it.each(["linux", "darwin"] as const)(
		"refuses a run asked to work inside it, on %s",
		(platform) => {
			const made = fenceRunText(
				{ kind: "fence", folder, words: ["true"] },
				{
					env: {},
					home,
					sandbox: LAID,
					platform,
					sandboxExec: "/usr/bin/sandbox-exec",
					treesRoot: join(home, "trees"),
				},
			);

			expect(JSON.stringify(made), "names the path").toContain(
				"hides or keeps read-only",
			);
		},
	);

	// pi's file tools run in pi's own process, where no mount reaches.
	it("is refused to a fenced session's own file tools, and a file beside it is not", () => {
		const place = { home, runtimeDir: undefined };

		for (const file of files) {
			expect(fenceRefusesWrite(file, place), file).toBe(true);
			expect(
				fenceRefusesWrite(`${file}.new`, place),
				`a file beside ${file}`,
			).toBe(true);
		}
		expect(
			fenceRefusesWrite(join(beside, "kept"), place),
			"a file beside the folder",
		).toBe(false);
	});
});

// A top left where it once lay, in the mission folder itself, which a
// fenced command writes: read no more, or the folder kept nothing.
describe("a top in the mission folder itself", () => {
	it("is not where pi reads the top", () => {
		const home = "/home/someone";

		expect(onTopFile({}, home)).toBe(
			"/home/someone/.local/state/mission/top/top.json",
		);
	});
});
