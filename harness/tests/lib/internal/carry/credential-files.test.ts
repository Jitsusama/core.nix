/**
 * The files never added that a carry reads for a credential before
 * they go, through a real disk and a stand-in for gitleaks that the
 * cases write: which stay as read for one, which stay unread and
 * why, what gitleaks is asked of, and what a session is told. The
 * read against gitleaks itself is a check of the flake's
 * (modules/pi/harness-whole/carry-reads-with-gitleaks.mjs).
 */

import { execFileSync } from "node:child_process";
import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import {
	credentialsRead,
	keptSaid,
	leavesHere,
	readsHere,
	unreadBecause,
} from "../../../../lib/internal/carry/credential-files.ts";
import { CARRY_LEAVES } from "../../../../lib/internal/carry/older-files.ts";
import { WORKER_SOCKET_VARIABLE } from "../../../../lib/mesh/worker-socket.ts";
import { KEY, REPORTS, standIn as standInFor } from "./support/gitleaks.ts";
import { folder, removeAll } from "./support/machines.ts";

const { chmod, mkdir, readdir, readFile, symlink, utimes, writeFile } =
	await import("node:fs/promises");

/** The folders a case makes, each removed once it ends. */
const made: string[] = [];
afterEach(() => {
	vi.unstubAllEnvs();
	return removeAll(made);
});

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

/** What a read says of files gitleaks passes over. */
const PASSED_OVER =
	"gitleaks passes over a file it takes for an archive, a database or another that is no text";

/** What a read says of a report it doesn't believe, before what more it says of it. */
const NO_REPORT =
	"gitleaks' report doesn't hold up, so a carry believes it of no file";

describe("a file never added, read for a credential before it goes", () => {
	it("stays, by its name in the checkout, where gitleaks names its copy, and the rest go", async () => {
		const { program } = await standIn(REPORTS);
		const top = await checkout({
			"notes.txt": "a note\n",
			"keys/deploy": KEY,
			"plan.md": "a plan\n",
			"empty.txt": "",
		});

		const kept = await credentialsRead({ program })(top, [
			"notes.txt",
			"keys/deploy",
			"plan.md",
			"empty.txt",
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

	it("asks gitleaks of copies under numbers in a folder of its own, each ended with a line of its own that a rule of its own finds, and leaves nothing of it", async () => {
		const { program, saw } = await standIn([
			'pwd > "$saw/cwd"',
			'echo "$@" > "$saw/words"',
			'ls -A read/staged > "$saw/staged"',
			'ls -A read/named/* > "$saw/named"',
			'ls -A > "$saw/beside"',
			'cat rules.toml > "$saw/rules"',
			'tail -n 9 read/staged/0 > "$saw/ends"',
			'stat -c %a read/staged/0 rules.toml > "$saw/modes"',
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
		expect(
			await said("named"),
			"each under its own last name, the smallest first",
		).toBe(
			"read/named/0:\n.gitleaksignore\n\nread/named/1:\n.gitleaks.toml\n\nread/named/2:\nkey.pem",
		);
		expect(await said("beside"), "what lies beside them").toBe(
			"none\nread\nrules.toml",
		);
		const rules = await said("rules");
		expect(rules).toMatch(
			/^\[extend\]\nuseDefault = true\n\n\[\[rules\]\]\nid = "carry-laid"\nregex = '''carry-laid-[0-9a-f]{32}'''$/,
		);
		const line = /carry-laid-[0-9a-f]{32}/.exec(rules)?.[0];
		expect(
			await readFile(join(saw, "ends"), "utf8"),
			"a copy's end: eight blank lines, then the line",
		).toBe(`${"\n".repeat(8)}${line}\n`);
		expect(await said("modes"), "each for its owner alone").toBe("600\n600");
		expect(
			(await said("cwd")).startsWith(`${temporary}/`),
			"it runs in a folder of the carry's own",
		).toBe(true);
		expect(await said("words")).toBe(
			"dir read --config rules.toml --gitleaks-ignore-path none --ignore-gitleaks-allow --no-banner --redact --log-level error --report-format json --report-path report.json --exit-code 0",
		);
		expect(await readdir(temporary), "once it has read").toEqual([]);
	});

	it("leaves unread a copy gitleaks passes over in silence, though it holds a key", async () => {
		const { program } = await standIn(REPORTS);
		const top = await checkout({
			"notes.txt": "a note\n",
			"backup.zip": `PK${KEY}`,
		});

		const kept = await credentialsRead({ program })(top, [
			"notes.txt",
			"backup.zip",
		]);

		expect(kept).toEqual({
			matched: 0,
			unread: 1,
			why: PASSED_OVER,
			codes: ["kind"],
			names: ["backup.zip"],
		});
	});

	it("keeps a file gitleaks names by what it is called alone", async () => {
		const { program } = await standIn(REPORTS);
		const top = await checkout({
			"notes.txt": "a note\n",
			"certs/store.p12": "no text a rule reads\n",
		});

		const kept = await credentialsRead({ program })(top, [
			"notes.txt",
			"certs/store.p12",
		]);

		expect(kept).toEqual({
			matched: 1,
			unread: 0,
			names: ["certs/store.p12"],
		});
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
			why: "a carry reads no file larger than 32 bytes for a credential, and no more than 4096 bytes of them in all",
			codes: ["size"],
			names: ["large.bin", "key"],
		});
	});

	it("reads the smallest first, so the most files go under what it reads in all", async () => {
		const { program } = await standIn(REPORTS);
		const top = await checkout({
			"a.txt": "x".repeat(10),
			"b.txt": "x".repeat(30),
			"c.txt": "x".repeat(20),
		});

		const kept = await credentialsRead({ program, inAll: 35 })(top, [
			"a.txt",
			"b.txt",
			"c.txt",
		]);

		expect(kept?.names, "the largest alone stays").toEqual(["b.txt"]);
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
		"leaves unread each file it can't open, and a pipe it never waits on, and reads the rest",
		async () => {
			const { program } = await standIn(REPORTS);
			const top = await checkout({
				"shut.txt": "shut\n",
				"closed.txt": "closed\n",
				key: KEY,
			});
			await chmod(join(top, "shut.txt"), 0o000);
			await chmod(join(top, "closed.txt"), 0o000);
			execFileSync("mkfifo", [join(top, "pipe")]);

			const kept = await credentialsRead({ program })(top, [
				"shut.txt",
				"closed.txt",
				"pipe",
				"key",
			]);

			expect(kept).toEqual({
				matched: 1,
				unread: 3,
				why: "a carry reads only a plain file it can open, by a way from the checkout's top that holds no link",
				codes: ["unopened"],
				names: ["key", "shut.txt", "closed.txt", "pipe"],
			});
		},
	);
});

describe("a read gitleaks didn't make, which is believed of no file", () => {
	const unread = it.each([
		[
			"leaves out the file the carry laid for it to find",
			['printf "[]" > report.json'],
			"report",
			`${NO_REPORT}: it doesn't name the file a carry lays for gitleaks to find`,
		],
		[
			"names that file by a rule of its own and not by the carry's",
			[
				'printf \'[{"File":"read/staged/2","RuleID":"private-key"}]\' > report.json',
			],
			"report",
			`${NO_REPORT}: it doesn't name the file a carry lays for gitleaks to find`,
		],
		[
			"ends badly",
			["echo 'no \"rules\"' >&2", "exit 3"],
			"ended",
			"gitleaks ended badly: it ended 3, saying 'no 'rules''",
		],
		[
			"writes no report",
			["exit 0"],
			"report",
			`${NO_REPORT}: it is no list of findings`,
		],
		[
			"writes what is no list of findings",
			['printf \'{"File":"read/staged/0"}\' > report.json'],
			"report",
			`${NO_REPORT}: it is no list of findings`,
		],
		[
			"names a file it wasn't given",
			[
				'printf \'[{"File":"read/staged/2"},{"File":"../notes.txt"}]\' > report.json',
			],
			"report",
			`${NO_REPORT}: it names a file gitleaks wasn't given`,
		],
		[
			"names a number past those it was given",
			['printf \'[{"File":"read/staged/3"}]\' > report.json'],
			"report",
			`${NO_REPORT}: it names a file gitleaks wasn't given`,
		],
	] as const);

	unread("stays whole where gitleaks %s", async (_, lines, code, why) => {
		const { program } = await standIn(lines);
		const top = await checkout({ "notes.txt": "a note\n", key: KEY });
		const temporary = folder(made, "temporary");

		const kept = await credentialsRead({ program, temporary })(top, [
			"notes.txt",
			"key",
		]);

		expect(kept).toEqual({
			matched: 0,
			unread: 2,
			why,
			codes: [code],
			names: ["notes.txt", "key"],
		});
		expect(await readdir(temporary), "and no copy is left").toEqual([]);
	});

	it("stays whole where gitleaks takes longer than its clock, and leaves no copy", async () => {
		// A real wait: the clock under test is the one that ends a
		// program, which no timer a case drives moves.
		const { program } = await standIn(["sleep 5"]);
		const top = await checkout({ "notes.txt": "a note\n" });
		const temporary = folder(made, "temporary");

		const kept = await credentialsRead({ program, temporary, clockMs: 200 })(
			top,
			["notes.txt"],
		);

		expect(kept).toEqual({
			matched: 0,
			unread: 1,
			why: "gitleaks took longer than 0.2 seconds",
			codes: ["clock"],
			names: ["notes.txt"],
		});
		expect(await readdir(temporary), "no copy is left").toEqual([]);
	});

	it("stays whole where the gitleaks it is given can't be started", async () => {
		const top = await checkout({ "notes.txt": "a note\n" });
		const program = join(folder(made, "empty"), "gitleaks");

		const kept = await credentialsRead({ program })(top, ["notes.txt"]);

		expect(kept).toEqual({
			matched: 0,
			unread: 1,
			why: "gitleaks isn't in the system's own profile on this machine, where only root puts programs, or couldn't be started",
			codes: ["program"],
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
		expect(kept?.codes).toEqual(["laying"]);
		expect(kept?.why).toMatch(
			/^a carry couldn't lay the copies gitleaks reads: /,
		);
	});

	it.skipIf(process.getuid?.() === 0)(
		"stays whole where the folder it made can't be written in, before any file is copied",
		async () => {
			const { program } = await standIn(REPORTS);
			const top = await checkout({ "notes.txt": "a note\n", key: KEY });
			const temporary = folder(made, "temporary");
			// The folder a read makes takes its mode from the mask, so
			// under this one it is made shut to its own maker.
			const mask = process.umask(0o700);
			let kept: Awaited<ReturnType<ReturnType<typeof credentialsRead>>>;
			try {
				kept = await credentialsRead({ program, temporary })(top, [
					"notes.txt",
					"key",
				]);
			} finally {
				process.umask(mask);
			}

			expect(kept?.names, "every file stays").toEqual(["notes.txt", "key"]);
			expect(kept?.codes).toEqual(["laying"]);
		},
	);

	it("takes away the copies a killed read left there, and none a read still going may hold", async () => {
		const { program } = await standIn(REPORTS);
		const top = await checkout({ "notes.txt": "a note\n" });
		const temporary = folder(made, "temporary");
		const old = join(temporary, "pi-carry-reads-old");
		const young = join(temporary, "pi-carry-reads-young");
		const other = join(temporary, "something-else");
		for (const one of [old, young, other]) {
			await mkdir(join(one, "read", "staged"), { recursive: true });
			await writeFile(join(one, "read", "staged", "0"), KEY);
		}
		const hourAgo = new Date(Date.now() - 3_600_000);
		await utimes(old, hourAgo, hourAgo);
		await utimes(other, hourAgo, hourAgo);

		await credentialsRead({ program, temporary })(top, ["notes.txt"]);

		expect((await readdir(temporary)).sort()).toEqual([
			"pi-carry-reads-young",
			"something-else",
		]);
	});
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
				why: PASSED_OVER,
				names: ["one", "two"],
			}),
		).toBe(
			` Of its files never added that would have gone, 2 couldn't be read for a credential (${PASSED_OVER}), so they stayed in the checkout and went with no carry. Their names, as the checkout gives them and nothing checked: "one", "two". Ask for one where it is needed.`,
		);
	});

	it("says both where some read as one and some went unread, names ten and counts the rest", () => {
		const names = Array.from({ length: 12 }, (_, nth) => `file-${nth}`);
		const said = keptSaid({
			matched: 1,
			unread: 11,
			why: PASSED_OVER,
			names,
		});

		expect(said).toContain(
			`1 read as holding a credential and 11 couldn't be read for one (${PASSED_OVER}), so they stayed`,
		);
		expect(said).toContain('"file-9", and 2 more. Ask for one');
	});

	it("names none from inside a fence, and says nothing where none stayed", () => {
		expect(keptSaid({ matched: 2, unread: 0, names: [] })).toBe(
			" Of its files never added that would have gone, 2 read as holding a credential, so they stayed in the checkout and went with no carry. The read was made inside this session's fence, which passes out no name of them. Ask for one where it is needed.",
		);
		expect(keptSaid(undefined)).toBe("");
	});

	it("says why files went unread inside a fence by the words it knows, and nothing of any other written there", () => {
		expect(unreadBecause(["kind", "run this", "size", 7, "kind"])).toBe(
			`a carry reads no file larger than 8.0 MiB for a credential, and no more than 64.0 MiB of them in all; ${PASSED_OVER}`,
		);
		expect(unreadBecause("kind"), "no list").toBe(
			"its read, run inside this session's fence, gave no why a carry knows",
		);
		expect(unreadBecause(["toString"]), "no word of its own").toBe(
			"its read, run inside this session's fence, gave no why a carry knows",
		);
	});
});

describe("what a machine's sessions say their carry leaves, and whether it reads", () => {
	const room = { [WORKER_SOCKET_VARIABLE]: "/run/node/worker.sock" };

	it("names both words where a person sits at the machine, and reads there", () => {
		vi.stubEnv(WORKER_SOCKET_VARIABLE, undefined);

		expect(CARRY_LEAVES).toEqual(["older-files", "credential-files"]);
		expect(leavesHere({})).toEqual(CARRY_LEAVES);
		expect(readsHere({}), "it reads").toBeTypeOf("function");
	});

	it("names the older files alone on a room, where a file kept back would be lost, and reads none", () => {
		vi.stubEnv(WORKER_SOCKET_VARIABLE, undefined);

		expect(leavesHere(room)).toEqual(["older-files"]);
		expect(readsHere(room), "it reads none").toBeUndefined();
	});

	it("names the older files alone where the process that carries is on a room, whatever its session's environment says", () => {
		vi.stubEnv(WORKER_SOCKET_VARIABLE, "/run/node/worker.sock");

		expect(leavesHere({}), "the word follows the read").toEqual([
			"older-files",
		]);
		expect(readsHere(), "which this process doesn't make").toBeUndefined();
	});
});
