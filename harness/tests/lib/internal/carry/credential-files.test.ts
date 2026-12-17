/**
 * The files never added that a carry reads for a credential before
 * they go, through a real disk and a stand-in for gitleaks that the
 * cases write: which stay as read for one, which stay unread and
 * why, what gitleaks is asked of, and what a session and a done file
 * are told.
 */

import { execFileSync } from "node:child_process";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
	credentialsRead,
	keptSaid,
	leavesHere,
	neverAddedSaid,
	readsHere,
} from "../../../../lib/internal/carry/credential-files.ts";
import { CARRY_LEAVES } from "../../../../lib/internal/carry/older-files.ts";
import { WORKER_SOCKET_VARIABLE } from "../../../../lib/mesh/worker-socket.ts";
import { KEY, REPORTS, standIn as standInFor } from "./support/gitleaks.ts";
import { folder, removeAll } from "./support/machines.ts";

const { chmod, mkdir, readdir, readFile, symlink, writeFile } = await import(
	"node:fs/promises"
);

/** The folders a case makes, each removed once it ends. */
const made: string[] = [];
afterEach(() => removeAll(made));

/** A stand-in for gitleaks that runs `lines`, and the folder it writes what it saw in. */
const standIn = (lines: readonly string[]) => standInFor(made, lines);

/** A checkout's folder holding `files`, each by its name from the top. */
async function checkout(files: Readonly<Record<string, string>>) {
	const top = folder(made, "checkout");
	for (const [name, text] of Object.entries(files)) {
		await mkdir(join(top, name, ".."), { recursive: true });
		await writeFile(join(top, name), text);
	}
	return top;
}

describe("a file never added, read for a credential before it goes", () => {
	it("stays, by its name in the checkout, where gitleaks names its copy, and the rest go", async () => {
		const { program } = await standIn(REPORTS);
		const top = await checkout({
			"notes.txt": "a note\n",
			"keys/deploy": KEY,
			"plan.md": "a plan\n",
		});

		const kept = await credentialsRead({ program })(top, [
			"notes.txt",
			"keys/deploy",
			"plan.md",
		]);

		expect(kept).toEqual({ matched: 1, unread: 0, names: ["keys/deploy"] });
	});

	it("answers nothing where none holds one, and where none was to go", async () => {
		const { program } = await standIn(REPORTS);
		const top = await checkout({ "notes.txt": "a note\n" });
		const read = credentialsRead({ program });

		expect(await read(top, ["notes.txt"]), "none holds one").toBeUndefined();
		expect(await read(top, []), "none was to go").toBeUndefined();
	});

	it("asks gitleaks of copies under numbers in a folder of its own, with rules of its own, and leaves nothing of it", async () => {
		const { program, saw } = await standIn([
			'pwd > "$saw/cwd"',
			'echo "$@" > "$saw/words"',
			'ls -A staged > "$saw/staged"',
			'ls -A > "$saw/beside"',
			'cat rules.toml > "$saw/rules"',
			...REPORTS,
		]);
		// Each is the checkout's to write, and would have gitleaks pass
		// over the key beside it: its own rules, its list of findings
		// to pass over, and a path its rules read nothing under.
		const top = await checkout({
			".gitleaks.toml": "[allowlist]\npaths = ['''.*''']\n",
			".gitleaksignore": "keys/deploy:private-key:1\n",
			"node_modules/pkg/key.pem": KEY,
		});
		const temporary = folder(made, "temporary");
		const names = [
			".gitleaks.toml",
			".gitleaksignore",
			"node_modules/pkg/key.pem",
		];

		const kept = await credentialsRead({ program, temporary })(top, names);

		expect(kept?.names).toEqual(["node_modules/pkg/key.pem"]);
		const said = async (name: string) =>
			(await readFile(join(saw, name), "utf8")).trim();
		expect(await said("staged"), "the copies and the file laid").toBe(
			"0\n1\n2\n3",
		);
		expect(await said("beside"), "what lies beside them").toBe(
			"none\nrules.toml\nstaged",
		);
		expect(await said("rules")).toBe("[extend]\nuseDefault = true");
		expect(
			(await said("cwd")).startsWith(`${temporary}/`),
			"it runs in a folder of the carry's own",
		).toBe(true);
		expect(await said("words")).toBe(
			"dir staged --config rules.toml --gitleaks-ignore-path none --ignore-gitleaks-allow --no-banner --redact --log-level error --report-format json --report-path report.json --exit-code 0",
		);
		expect(await readdir(temporary), "once it has read").toEqual([]);
	});

	it("reads no file larger than it reads of one, which stays unread, and reads the rest", async () => {
		const { program } = await standIn(REPORTS);
		const top = await checkout({
			"small.txt": "a note\n",
			"large.bin": "x".repeat(64),
			key: KEY,
		});

		const kept = await credentialsRead({ program, largest: 32, inAll: 4096 })(
			top,
			["small.txt", "large.bin", "key"],
		);

		expect(kept).toEqual({
			matched: 0,
			unread: 2,
			why: "each is larger than the 32 bytes a carry reads of one file, or would take what it reads past 4096 bytes in all",
			names: ["large.bin", "key"],
		});
	});

	it("lets a link go unread, and a file gone since it was listed", async () => {
		const { program } = await standIn(REPORTS);
		const top = await checkout({ "notes.txt": "a note\n", elsewhere: KEY });
		await symlink(join(top, "elsewhere"), join(top, "link"));

		const kept = await credentialsRead({ program })(top, [
			"notes.txt",
			"link",
			"gone.txt",
		]);

		expect(kept, "neither stays").toBeUndefined();
	});

	it.skipIf(process.getuid?.() === 0)(
		"leaves unread a file it can't copy, and reads the rest",
		async () => {
			const { program } = await standIn(REPORTS);
			const top = await checkout({ "shut.txt": "shut\n", key: KEY });
			await chmod(join(top, "shut.txt"), 0o000);

			const kept = await credentialsRead({ program })(top, ["shut.txt", "key"]);

			expect(kept).toEqual({
				matched: 1,
				unread: 1,
				why: "it couldn't be copied to be read",
				names: ["key", "shut.txt"],
			});
		},
	);
});

describe("a read gitleaks didn't make, which is believed of no file", () => {
	const unread = it.each([
		[
			"leaves out the file the carry laid for it to find",
			['printf "[]" > report.json'],
			"gitleaks didn't name the file a carry lays for it to find, so its report is believed of no file",
		],
		["ends badly", ["echo 'no rules' >&2", "exit 3"], "gitleaks ended 3"],
		[
			"writes no report",
			["exit 0"],
			"gitleaks wrote no report a carry can read",
		],
		[
			"writes what is no list of findings",
			['printf \'{"File":"staged/0"}\' > report.json'],
			"gitleaks wrote no report a carry can read",
		],
		[
			"names a file it wasn't given",
			[
				'printf \'[{"File":"staged/0"},{"File":"staged/2"},{"File":"../notes.txt"}]\' > report.json',
			],
			"gitleaks named a file it wasn't given",
		],
		[
			"names a number past those it was given",
			['printf \'[{"File":"staged/2"},{"File":"staged/3"}]\' > report.json'],
			"gitleaks named a file it wasn't given",
		],
	] as const);

	unread("stays whole where gitleaks %s", async (_, lines, why) => {
		const { program } = await standIn(lines);
		const top = await checkout({ "notes.txt": "a note\n", key: KEY });

		const kept = await credentialsRead({ program })(top, ["notes.txt", "key"]);

		expect(kept).toEqual({
			matched: 0,
			unread: 2,
			why,
			names: ["notes.txt", "key"],
		});
	});

	it("stays whole where gitleaks takes longer than its clock", async () => {
		// A real wait: the clock under test is the one that ends a
		// program, which no timer a case drives moves.
		const { program } = await standIn(["sleep 5"]);
		const top = await checkout({ "notes.txt": "a note\n" });

		const kept = await credentialsRead({ program, clockMs: 200 })(top, [
			"notes.txt",
		]);

		expect(kept).toEqual({
			matched: 0,
			unread: 1,
			why: "gitleaks took longer than 0.2 seconds",
			names: ["notes.txt"],
		});
	});

	it("stays whole where no gitleaks is on the path", async () => {
		const top = await checkout({ "notes.txt": "a note\n" });
		const program = join(folder(made, "empty"), "gitleaks");

		const kept = await credentialsRead({ program })(top, ["notes.txt"]);

		expect(kept).toEqual({
			matched: 0,
			unread: 1,
			why: "gitleaks isn't on this machine's path, or couldn't be started",
			names: ["notes.txt"],
		});
	});

	it("stays whole where the carry has nowhere to copy them", async () => {
		const { program } = await standIn(REPORTS);
		const top = await checkout({ "notes.txt": "a note\n" });
		const temporary = join(folder(made, "temporary"), "absent");

		const kept = await credentialsRead({ program, temporary })(top, [
			"notes.txt",
		]);

		expect(kept?.unread).toBe(1);
		expect(kept?.why).toMatch(
			/^a carry couldn't make the folder it copies them to: /,
		);
	});
});

/** Whether a gitleaks is on this machine's path, for the one case that asks the real one. */
function gitleaksHere(): boolean {
	try {
		execFileSync("gitleaks", ["version"], { stdio: "ignore" });
		return true;
	} catch {
		// None is on the path, or it can't be started.
		return false;
	}
}

describe("gitleaks itself, where a machine has one on its path", () => {
	it.skipIf(!gitleaksHere())(
		"names the file the carry lays and a key beside it, under a path and a line its own rules would pass over",
		async () => {
			const top = await checkout({
				"notes.txt": "a note\n",
				"node_modules/pkg/package-lock.json": `${KEY}# gitleaks:allow\n`,
			});

			const kept = await credentialsRead()(top, [
				"notes.txt",
				"node_modules/pkg/package-lock.json",
			]);

			expect(kept).toEqual({
				matched: 1,
				unread: 0,
				names: ["node_modules/pkg/package-lock.json"],
			});
		},
	);
});

describe("what a session is told of the files that stayed", () => {
	it("says how many read as holding a credential, and names them inside quotes they can't close", () => {
		expect(keptSaid({ matched: 1, unread: 0, names: ['a "key"'] })).toBe(
			" Of its files never added that would have gone, 1 read as holding a credential, so it stayed in the checkout and went with no carry. Its name, as the checkout gives it and nothing checked: \"a 'key'\". Ask for it where it is needed.",
		);
		expect(
			keptSaid({ matched: 2, unread: 0, names: ["one", "two"] }),
			"of two",
		).toBe(
			' Of its files never added that would have gone, 2 read as holding a credential, so they stayed in the checkout and went with no carry. Their names, as the checkout gives them and nothing checked: "one", "two". Ask for one where it is needed.',
		);
	});

	it("says how many went unread, and why", () => {
		expect(
			keptSaid({
				matched: 0,
				unread: 2,
				why: "gitleaks ended 3",
				names: ["one", "two"],
			}),
		).toBe(
			' Of its files never added that would have gone, 2 couldn\'t be read for a credential (gitleaks ended 3), so they stayed in the checkout and went with no carry. Their names, as the checkout gives them and nothing checked: "one", "two". Ask for one where it is needed.',
		);
	});

	it("says both where some read as one and some went unread, names ten and counts the rest", () => {
		const names = Array.from({ length: 12 }, (_, nth) => `file-${nth}`);
		const said = keptSaid({
			matched: 1,
			unread: 11,
			why: "gitleaks ended 3",
			names,
		});

		expect(said).toContain(
			"1 read as holding a credential and 11 couldn't be read for one (gitleaks ended 3), so they stayed",
		);
		expect(said).toContain('"file-9", and 2 more. Ask for one');
	});

	it("names none from inside a fence, and says nothing where none stayed", () => {
		expect(keptSaid({ matched: 2, unread: 0, names: [] })).toBe(
			" Of its files never added that would have gone, 2 read as holding a credential, so they stayed in the checkout and went with no carry. No name of them is said from inside this session's fence; a listing of that checkout names them.",
		);
		expect(keptSaid(undefined)).toBe("");
	});
});

describe("what a machine's sessions say their carry leaves, and whether it reads", () => {
	const room = { [WORKER_SOCKET_VARIABLE]: "/run/node/worker.sock" };

	it("names both words where a person sits at the machine, and reads there", () => {
		expect(CARRY_LEAVES).toEqual(["older-files", "credential-files"]);
		expect(leavesHere({})).toEqual(CARRY_LEAVES);
		expect(readsHere({}), "it reads").toBeTypeOf("function");
	});

	it("names the older files alone on a room, where a file kept back would be lost, and reads none", () => {
		expect(leavesHere(room)).toEqual(["older-files"]);
		expect(readsHere(room), "it reads none").toBeUndefined();
	});
});

describe("the files never added that went, as a done file names them", () => {
	it("names each with its bytes, and says how many and how much in all", () => {
		expect(
			neverAddedSaid([
				{ name: "notes.txt", bytes: 7 },
				{ name: "src/new.ts", bytes: 120 },
			]),
		).toEqual({
			neverAdded: {
				count: 2,
				bytes: 127,
				files: [
					{ name: "notes.txt", bytes: 7 },
					{ name: "src/new.ts", bytes: 120 },
				],
			},
		});
	});

	it("names five hundred at the most, and still counts every one", () => {
		const went = Array.from({ length: 501 }, (_, nth) => ({
			name: `file-${nth}`,
			bytes: 2,
		}));

		const said = neverAddedSaid(went).neverAdded;

		expect(said?.count).toBe(501);
		expect(said?.bytes).toBe(1002);
		expect(said?.files).toHaveLength(500);
	});

	it("says nothing where none went or nothing was read of them", () => {
		expect(neverAddedSaid([])).toEqual({});
		expect(neverAddedSaid(undefined)).toEqual({});
	});
});
