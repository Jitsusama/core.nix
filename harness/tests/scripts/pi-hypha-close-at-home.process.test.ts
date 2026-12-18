/**
 * pi-hypha-close-at-home started for real, as the act that runs it
 * starts it: one word, the asker's address, one line fed, and no
 * environment but where the account's home and its hyphae are. It
 * closes the hypha for its asker and answers on stdout, and refuses
 * another cell on stderr with the code its judgement ends on. Where
 * no pi is to be found it says to name one, having loaded none before
 * it could bind it.
 */

import { spawn } from "node:child_process";
import { mkdirSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { scaffoldQuestReadme } from "../../lib/internal/quest/creation/scaffold.ts";
import { discoverQuests } from "../../lib/internal/quest/discovery/discovery.ts";
import { atomicWriteFile } from "../../lib/internal/quest/io.ts";
import { caseFolder } from "../extensions/quest-workflow/_helpers.ts";

const folder = caseFolder("pi-hypha-close-at-home-");

const SCRIPT = join(
	import.meta.dirname,
	"..",
	"..",
	"scripts",
	"pi-hypha-close-at-home.ts",
);
const QUEST = "QEST-20261218-AVB9W0";

/** Every module of the program compiled afresh, on a machine at work. */
const STARTS_WITHIN_MS = 60_000;

/** A hypha this machine keeps, which K3STRL asked for. */
function keeps(): void {
	const dir = join(folder.root, "quests", QUEST);
	mkdirSync(dir, { recursive: true });
	atomicWriteFile(
		join(dir, "README.md"),
		scaffoldQuestReadme({
			frontMatter: {
				id: QUEST,
				kind: "quest",
				parent: null,
				status: "active",
				priority: "driving",
				rank: 1,
				started: "2026-12-18",
				updated: "2026-12-18",
				aliases: [],
				sessions: [],
				_extra: { asker: "K3STRL" },
			},
			title: "A Throwaway of a Proof",
		}),
	);
}

/**
 * A module node loads first that finds no pi package for any import,
 * as the harness's own install finds none. An import of one made
 * before the program binds pi then ends it with node's own trace and
 * no line of the program's.
 */
const NO_PI = `data:text/javascript,${encodeURIComponent(
	[
		'import { registerHooks } from "node:module";',
		"registerHooks({ resolve(specifier, context, next) {",
		'\tif (!specifier.startsWith("@earendil-works/")) return next(specifier, context);',
		'\tthrow Object.assign(new Error("no pi"), { code: "ERR_MODULE_NOT_FOUND" });',
		"} });",
	].join("\n"),
)}`;

/**
 * What the program said and ended with, handed `address` and fed
 * `line`, with `first` as more words for node ahead of the program.
 */
function asked(address: string, line: string, first: readonly string[] = []) {
	return new Promise<{ code: number; stdout: string; stderr: string }>(
		(done, failed) => {
			const child = spawn(
				process.execPath,
				[
					"--disable-warning=MODULE_TYPELESS_PACKAGE_JSON",
					...first,
					SCRIPT,
					address,
				],
				{
					cwd: "/",
					env: {
						HOME: folder.root,
						PATH: process.env.PATH ?? "",
						PI_QUESTS_ROOT: join(folder.root, "quests"),
					},
				},
			);
			let stdout = "";
			let stderr = "";
			child.stdout.on("data", (piece) => {
				stdout += String(piece);
			});
			child.stderr.on("data", (piece) => {
				stderr += String(piece);
			});
			child.on("error", failed);
			child.on("close", (code) => done({ code: code ?? -1, stdout, stderr }));
			child.stdin.end(line);
		},
	);
}

const status = () =>
	discoverQuests(join(folder.root, "quests")).index.quests.get(QUEST)?.doc
		.frontMatter.status;

describe("pi-hypha-close-at-home, started as its act starts it", () => {
	it(
		"closes the hypha for its asker and answers one line of JSON",
		async () => {
			keeps();

			const ended = await asked(
				"K3STRL",
				`${JSON.stringify({ id: QUEST, act: "autolyse" })}\n`,
			);

			expect(ended.stderr).toBe("");
			expect(ended.code).toBe(0);
			expect(JSON.parse(ended.stdout)).toMatchObject({ did: "autolysed" });
			expect(ended.stdout).toMatch(/\}\n$/u);
			expect(status()).toBe("concluded");
		},
		STARTS_WITHIN_MS,
	);

	it(
		"refuses a cell that is not its asker on stderr, with the code of its judgement, and closes nothing",
		async () => {
			keeps();

			const ended = await asked(
				"SK1FF2",
				`${JSON.stringify({ id: QUEST, act: "autolyse" })}\n`,
			);

			expect(ended.code).toBe(5);
			expect(ended.stdout).toBe("");
			expect(ended.stderr).toMatch(
				/^pi-hypha-close-at-home: \S+'s record of QEST-20261218-AVB9W0 names K3STRL as its asker, not SK1FF2, /u,
			);
			expect(status()).toBe("active");
		},
		STARTS_WITHIN_MS,
	);

	it(
		"says to name the machine's pi where none is found, having loaded none before it binds one, and closes nothing",
		async () => {
			keeps();

			const ended = await asked(
				"K3STRL",
				`${JSON.stringify({ id: QUEST, act: "autolyse" })}\n`,
				["--import", NO_PI],
			);

			expect(ended.code).toBe(1);
			expect(ended.stdout).toBe("");
			expect(ended.stderr).toMatch(
				/^pi-hypha-close-at-home: \S+'s hypha-close found no pi to read its sessions' logs by: have its act's command name that machine's pi install in PI_PACKAGE_DIR\.\n$/u,
			);
			expect(status()).toBe("active");
		},
		STARTS_WITHIN_MS,
	);
});
