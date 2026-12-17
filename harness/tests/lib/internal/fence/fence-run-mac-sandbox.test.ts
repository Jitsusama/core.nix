/**
 * pi-fence's run on a Mac (lib/internal/fence/fence-run.ts) run by
 * sandbox-exec itself, not read: what strict may and may not read in the
 * home, past the profile's model in fence-run-mac.test.ts, and what no
 * command may do in the folders a node serves its sockets in, past the
 * model in fence-run-mac-node-folders.test.ts. Skipped where no profile
 * can be laid.
 */

import { spawnSync } from "node:child_process";
import {
	existsSync,
	mkdirSync,
	mkdtempSync,
	readdirSync,
	realpathSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterAll, beforeAll, describe, expect, it } from "vitest";
import {
	type FenceRunAsk,
	fenceRunText,
} from "../../../../lib/internal/fence/fence-run.ts";
import { macSandbox } from "../../../../lib/internal/sandbox/mac-sandbox.ts";

/**
 * Whether this machine has sandbox-exec and can lay a profile, so one
 * can be run, not only read: inside a sandbox, as a fenced Mac
 * session's commands run, macOS lays no second one. A trial that
 * couldn't tell runs them, so a busy Mac fails loudly, not silently.
 */
const sandboxes =
	process.platform === "darwin" &&
	existsSync("/usr/bin/sandbox-exec") &&
	macSandbox() !== "inside";

describe.skipIf(!sandboxes)(
	"strict's reads in the home, under sandbox-exec",
	() => {
		let home: string;
		beforeAll(() => {
			home = realpathSync(mkdtempSync(join(tmpdir(), "fx-")));
			mkdirSync(join(home, "work"), { recursive: true });
			mkdirSync(join(home, "other"), { recursive: true });
			writeFileSync(join(home, "work", "mine"), "mine\n");
			writeFileSync(join(home, "other", "notes"), "theirs\n");
		});
		afterAll(() => rmSync(home, { recursive: true, force: true }));

		const running = (words: string[], kind: FenceRunAsk["kind"] = "strict") => {
			const made = fenceRunText(
				{ kind, folder: join(home, "work"), words },
				{ env: { PATH: "/usr/bin:/bin" }, home, platform: "darwin" },
			);
			if (!("text" in made)) throw new Error(JSON.stringify(made));
			return spawnSync("/bin/sh", ["-c", made.text], { encoding: "utf8" });
		};

		it("reads its folder, but no other file in the home, though it may stat one", () => {
			expect(running(["/bin/cat", join(home, "work", "mine")]).stdout).toBe(
				"mine\n",
			);
			const other = join(home, "other", "notes");
			const refused = running(["/bin/cat", other]);
			expect(refused.status).not.toBe(0);
			expect(refused.stderr).toContain("Operation not permitted");
			expect(running(["/usr/bin/stat", "-f", "%z", other]).stdout).toBe("7\n");
			// Nor copied in through a clone or a hard link.
			expect(
				running(["/bin/cp", "-c", other, join(home, "work", "c")]).status,
			).not.toBe(0);
			expect(
				running(["/bin/ln", other, join(home, "work", "h")]).status,
			).not.toBe(0);
		});

		it("keeps the shell's history from a fenced command, and writes /tmp when strict", () => {
			const history = join(home, ".zsh_history");
			writeFileSync(history, "export TOKEN=not-a-token\n");
			// The same fence reads a file it doesn't hide, so a refusal below
			// is the hide, not a fence that never started.
			expect(
				running(["/bin/cat", join(home, "work", "mine")], "fence").stdout,
				"the fence ran",
			).toBe("mine\n");
			const read = running(["/bin/cat", history], "fence");
			expect(read.status, "the history read refused").not.toBe(0);
			expect(read.stderr, "refused by the profile").toContain(
				"Operation not permitted",
			);
			expect(read.stdout, "the history unread").not.toContain("TOKEN");
			const made = join(realpathSync("/tmp"), `fx-${process.pid}`);
			try {
				expect(
					running(["/usr/bin/touch", made]).status,
					"strict writes /tmp",
				).toBe(0);
			} finally {
				rmSync(made, { force: true });
			}
		});
	},
);

/**
 * Binds the unix socket it is given, as a command serving in a node's
 * place would, and says why where it can't. From the socket's own
 * folder and by its name alone: a socket's path holds 104 bytes on a
 * Mac, and a session's temporary folder there runs past that, which
 * would refuse the bind whatever the fence said.
 */
const BIND =
	'const { basename, dirname } = require("node:path");' +
	"process.chdir(dirname(process.argv[1]));" +
	'require("node:net").createServer().listen(basename(process.argv[1]))' +
	'.on("listening", () => process.exit(0))' +
	'.on("error", (error) => { console.error(error.code); process.exit(1); });';

// The fault of 16 December, a bind beside a node's socket, and the
// ways round a rule on a folder's name, each tried under the fence.
describe.skipIf(!sandboxes)(
	"a node's socket folders, under sandbox-exec",
	() => {
		let home: string;
		let account: string;
		let cached: string;
		let temporary: string;
		beforeAll(() => {
			home = realpathSync(mkdtempSync(join(tmpdir(), "fx-")));
			mkdirSync(join(home, "work"), { recursive: true });
			account = realpathSync(mkdtempSync(join(tmpdir(), "fa-")));
			cached = join(account, "C", "mycelium");
			temporary = join(account, "T", "mycelium");
			mkdirSync(cached, { recursive: true });
			mkdirSync(temporary, { recursive: true });
			// Stands where a node's socket would: a name already there.
			writeFileSync(join(cached, "home.sock"), "");
		});
		afterAll(() => {
			rmSync(home, { recursive: true, force: true });
			rmSync(account, { recursive: true, force: true });
		});

		const running = (
			words: string[],
			kind: FenceRunAsk["kind"] = "fence",
			folder = join(home, "work"),
		) => {
			const made = fenceRunText(
				{ kind, folder, words },
				{
					env: { PATH: "/usr/bin:/bin" },
					home,
					platform: "darwin",
					nodeFolders: () => [cached, temporary],
				},
			);
			if (!("text" in made)) throw new Error(JSON.stringify(made));
			return spawnSync("/bin/sh", ["-c", made.text], { encoding: "utf8" });
		};

		it("binds no socket beside a node's, though it binds one in its own folder", () => {
			const bind = (socket: string) =>
				running([process.execPath, "-e", BIND, socket]);

			const own = bind(join(home, "work", "own.sock"));
			expect(own.stderr, "the fence ran").toBe("");
			expect(own.status, "the fence ran").toBe(0);
			const tried: [string, string][] = [
				["a new name", join(cached, "another.sock")],
				[
					"a new name, the folder in another case",
					join(account, "C", "MYCELIUM", "another.sock"),
				],
				["a new name in the other folder", join(temporary, "another.sock")],
			];
			for (const [what, socket] of tried) {
				const refused = bind(socket);
				expect(refused.status, what).toBe(1);
				// Refused by the profile, not for a path too long or a name taken.
				expect(refused.stderr.trim(), what).toBe("EPERM");
			}
			expect(readdirSync(cached), "the folder holds what it held").toEqual([
				"home.sock",
			]);
		});

		it("writes, removes, renames and links nothing there, nor moves a folder above", () => {
			const own = join(home, "work", "made");
			expect(running(["/usr/bin/touch", own]).status, "the fence ran").toBe(0);
			const socket = join(cached, "home.sock");
			const tried: [string, string[]][] = [
				["a new file", ["/usr/bin/touch", join(cached, "new")]],
				["the socket's removal", ["/bin/rm", "-f", socket]],
				["the socket's rename", ["/bin/mv", socket, join(cached, "aside")]],
				["a rename in from outside", ["/bin/mv", own, join(cached, "in.sock")]],
				["a hard link in", ["/bin/ln", own, join(cached, "hard.sock")]],
				["a link made there", ["/bin/ln", "-s", home, join(cached, "link")]],
				["the folder's rename", ["/bin/mv", cached, `${cached}-aside`]],
				[
					"the rename of the folder above",
					["/bin/mv", join(account, "C"), join(account, "C-aside")],
				],
				[
					"the rename of the account's",
					["/bin/mv", account, `${account}-aside`],
				],
			];

			for (const [what, words] of tried) {
				const refused = running(words);
				expect(refused.status, what).not.toBe(0);
				expect(refused.stderr, what).toContain("Operation not permitted");
			}
			expect(readdirSync(cached), "the folder holds what it held").toEqual([
				"home.sock",
			]);
			expect(existsSync(own), "what was to be moved in stays").toBe(true);
		});

		// A strict run may be given the account's temporary folder to write.
		it("writes nothing there when strict and given the folder above to write", () => {
			const inside = join(account, "T");
			expect(
				running(["/usr/bin/touch", join(inside, "its-own")], "strict", inside)
					.status,
				"strict writes its folder",
			).toBe(0);
			const refused = running(
				["/usr/bin/touch", join(temporary, "new")],
				"strict",
				inside,
			);
			expect(refused.status).not.toBe(0);
			expect(refused.stderr).toContain("Operation not permitted");
			expect(readdirSync(temporary)).toEqual([]);
		});
	},
);
