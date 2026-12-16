/**
 * Sudo's road out of the agent fence (lib/internal/fence/fence-sudo.ts):
 * what reads as the image's word, which call is a lone sudo call, and a
 * fenced session's command run through stand-ins for bubblewrap, landrun
 * and sudo, so nothing here becomes root. The stand-in for bubblewrap
 * says it ran, so a command's output shows which side of the fence it ran on.
 */

import { spawnSync } from "node:child_process";
import {
	chmodSync,
	copyFileSync,
	mkdirSync,
	mkdtempSync,
	realpathSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { afterAll, beforeAll, describe, expect, it } from "vitest";
import { fenceRunText } from "../../../../lib/internal/fence/fence-run.ts";
import {
	loneSudo,
	SUDO_ALLOWED,
	SUDO_ALONE,
	type SudoRoad,
	sessionsSudo,
	sudoAllowed,
	sudoOutside,
} from "../../../../lib/internal/fence/fence-sudo.ts";
import {
	type Sandbox,
	wrapFor,
} from "../../../../lib/internal/sandbox/sandbox.ts";
// Imported only to be named, so `--changed` runs this file when it changes.
import "../../../support/landrun-stand-in.sh";

/** A stand-in for landrun, which keeps only the variables it is told to. */
const LANDRUN_STAND_IN = fileURLToPath(
	new URL("../../../support/landrun-stand-in.sh", import.meta.url),
);

/** What lstat says of a path: a regular file or not, and its owner. */
function found(file: boolean, uid: number) {
	return { isFile: () => file, uid };
}

describe("the image's word on sudo", () => {
	it("is a regular file root owns at /etc/pi-fence/sudo-allowed, and nothing else", () => {
		const asked: string[] = [];
		const stands = sudoAllowed((path) => {
			asked.push(path);
			return found(true, 0);
		});
		expect(stands, "root's own file wasn't taken").toBe(true);
		expect(asked, "another path was read").toEqual([SUDO_ALLOWED]);
		expect(SUDO_ALLOWED).toBe("/etc/pi-fence/sudo-allowed");
	});

	it("is no word where nothing stands, a link or a folder does, or another account owns it", () => {
		expect(
			sudoAllowed(() => undefined),
			"nothing there",
		).toBe(false);
		expect(
			sudoAllowed(() => found(false, 0)),
			"a link or a folder",
		).toBe(false);
		expect(
			sudoAllowed(() => found(true, 1001)),
			"the worker's own file",
		).toBe(false);
		expect(
			sudoAllowed(() => {
				throw new Error("EACCES");
			}),
			"a folder that can't be looked in",
		).toBe(false);
	});
});

describe("a lone sudo call", () => {
	it.each([
		["sudo", []],
		["sudo -n true", ["-n", "true"]],
		[
			"  sudo\tsystemctl restart thing.service \n",
			["systemctl", "restart", "thing.service"],
		],
		["sudo sh -c 'a | b && c > /etc/d'", ["sh", "-c", "a | b && c > /etc/d"]],
		[
			'sudo install -m 0644 "a file" /etc/x',
			["install", "-m", "0644", "a file", "/etc/x"],
		],
		["sudo FOO=bar env ''", ["FOO=bar", "env", ""]],
		["sudo echo it''s\"here\"", ["echo", "itshere"]],
	])("%s is one, of its words", (command, words) => {
		expect(loneSudo(command)).toEqual(words);
	});

	it.each([
		"sudo true; id",
		"sudo true && id",
		"sudo true || id",
		"sudo cat /etc/shadow | grep root",
		"sudo true & id",
		"sudo tee /etc/x < in",
		"sudo echo hi > /etc/x",
		"sudo tee /etc/x <<EOF\nhi\nEOF",
		"sudo true\nid",
		"sudo echo $HOME",
		"sudo echo $(id)",
		"sudo echo `id`",
		'sudo echo "$HOME"',
		'sudo echo "`id`"',
		'sudo echo "a\\"b"',
		"sudo echo a\\ b",
		"sudo ls ~/x",
		"sudo ls /etc/*.conf",
		"sudo ls /etc/?",
		"sudo ls {a,b}",
		"sudo true # then more",
		"sudo (id)",
		"sudo echo 'unclosed",
		'sudo echo "unclosed',
		"sudo echo !!",
	])("%s is none", (command) => {
		expect(loneSudo(command)).toBeUndefined();
	});

	it.each([
		"id",
		"sudoedit /etc/hosts",
		"sudo-rs true",
		"cd /tmp && sudo true",
		"FOO=1 sudo true",
		"'sudo' true",
		'su"do" true',
		"/run/wrappers/bin/sudo true",
		"",
	])("%s doesn't begin with sudo", (command) => {
		expect(loneSudo(command)).toBeUndefined();
	});
});

describe("how a command that begins with sudo runs", () => {
	const road = (allowed: boolean, program?: string): SudoRoad => ({
		allowed: () => allowed,
		program: () => program,
	});

	it("runs a lone call as the system's sudo, each word quoted again", () => {
		expect(
			sudoOutside(
				'sudo sh -c \'echo "a b" > /etc/x\' "it\'s"',
				road(true, "/sealed/sudo"),
			),
		).toEqual({
			text: "'/sealed/sudo' 'sh' '-c' 'echo \"a b\" > /etc/x' 'it'\\''s'",
		});
	});

	it("refuses a call that holds more, saying how to say it as one", () => {
		const out = sudoOutside("sudo true && id", road(true, "/sealed/sudo"));
		expect(out).toEqual({ refused: SUDO_ALONE });
		expect(SUDO_ALONE).toContain("sudo sh -c '...'");
	});

	it("changes nothing where the image doesn't allow it, the system has no sudo of root's alone, or there is no road", () => {
		expect(
			sudoOutside("sudo true", road(false, "/sealed/sudo")),
		).toBeUndefined();
		expect(
			sudoOutside("sudo true && id", road(false, "/sealed/sudo")),
		).toBeUndefined();
		expect(sudoOutside("sudo true", road(true))).toBeUndefined();
		expect(sudoOutside("sudo true && id", road(true))).toBeUndefined();
		expect(sudoOutside("sudo true", undefined)).toBeUndefined();
	});

	it("asks nothing of the machine for a command that doesn't begin with sudo", () => {
		const never: SudoRoad = {
			allowed: () => {
				throw new Error("the image's word was read");
			},
			program: () => {
				throw new Error("sudo was looked for");
			},
		};
		expect(sudoOutside("cd /tmp && sudo true", never)).toBeUndefined();
		expect(sudoOutside("echo sudo", never)).toBeUndefined();
	});
});

describe("a fenced session's command that begins with sudo, through stand-ins", () => {
	let folder: string;
	let home: string;
	let runtimeDir: string;
	let sudo: string;
	let fence: Extract<Sandbox, { kind: "fence" }>;

	/** The road on a machine whose image allows it or doesn't. */
	const road = (allowed: boolean): SudoRoad => ({
		allowed: () => allowed,
		program: () => sudo,
	});

	/** What a sudo call run inside the fence says first: the PATH's own ran there. */
	const FENCED = ["the fence was laid", "a planted sudo"];

	/** Runs `command` as a session holding `sandbox` would. */
	function run(command: string, sandbox: Sandbox) {
		const env = {
			PATH: `${folder}/planted:${process.env.PATH ?? ""}`,
			XDG_RUNTIME_DIR: runtimeDir,
			PI_SESSION_ID: "s-sudo",
		};
		const wrap = wrapFor(sandbox, { cwd: folder, env }, home);
		return spawnSync("bash", ["-c", wrap ? wrap(command) : command], {
			cwd: folder,
			env,
			encoding: "utf8",
			stdio: ["ignore", "pipe", "pipe"],
		});
	}

	beforeAll(() => {
		folder = realpathSync(mkdtempSync(join(tmpdir(), "fence-sudo-")));
		home = join(folder, "home");
		runtimeDir = join(folder, "run");
		mkdirSync(home);
		mkdirSync(runtimeDir);
		mkdirSync(join(folder, "planted"));
		mkdirSync(join(folder, "work"));
		// Says the fence was laid, then runs what follows the first `--`.
		const bwrap = join(folder, "bwrap");
		writeFileSync(
			bwrap,
			[
				"#!/usr/bin/env bash",
				'while [ "$1" != -- ]; do shift; done',
				"shift",
				"echo 'the fence was laid'",
				'exec "$@"',
			].join("\n"),
		);
		const landrun = join(folder, "landrun");
		copyFileSync(LANDRUN_STAND_IN, landrun);
		// Says which sudo ran, and each word it was given.
		const says = (which: string) =>
			[
				"#!/usr/bin/env bash",
				`echo "${which} sudo"`,
				'printf "word:%s\\n" "$@"',
			].join("\n");
		sudo = join(folder, "sudo");
		writeFileSync(sudo, says("the system's"));
		// One a fenced command could have laid on the session's PATH.
		const planted = join(folder, "planted/sudo");
		writeFileSync(planted, says("a planted"));
		for (const program of [bwrap, landrun, sudo, planted]) {
			chmodSync(program, 0o755);
		}
		fence = {
			kind: "fence",
			bwrap,
			landrun,
			// Whatever this machine lays or grants, none of it is read here.
			nixDoors: { ownSocket: () => false, rootsAlone: () => true },
			gcloudDoors: { kind: () => undefined, entries: () => [] },
			grants: () => ({ read: [], write: [] }),
		};
	});

	afterAll(() => rmSync(folder, { recursive: true, force: true }));

	it("runs a lone call outside the fence, as the system's sudo with its own words, where the image allows it", () => {
		const result = run(
			"sudo sh -c 'echo $HOME | cat'  \"two words\"",
			sessionsSudo(fence, road(true)),
		);
		expect(result.stdout.split("\n")).toEqual([
			"the system's sudo",
			"word:sh",
			"word:-c",
			"word:echo $HOME | cat",
			"word:two words",
			"",
		]);
		expect(result.status).toBe(0);
	});

	it("keeps its exit", () => {
		writeFileSync(join(folder, "fails"), "#!/usr/bin/env bash\nexit 7\n");
		chmodSync(join(folder, "fails"), 0o755);
		const failing: SudoRoad = {
			allowed: () => true,
			program: () => join(folder, "fails"),
		};
		expect(run("sudo false", sessionsSudo(fence, failing)).status).toBe(7);
	});

	it("runs it fenced, as it always did, where the image doesn't allow it", () => {
		const result = run("sudo -n true", sessionsSudo(fence, road(false)));
		expect(result.stdout.split("\n").slice(0, 2)).toEqual(FENCED);
		const chained = run(
			"sudo -n true && echo after",
			sessionsSudo(fence, road(false)),
		);
		expect(chained.stdout, "a chained call was refused").toContain("after");
	});

	it("refuses a call that holds more than sudo's own words, where the image allows it, and runs none of it", () => {
		const result = run(
			"sudo -n true && echo after",
			sessionsSudo(fence, road(true)),
		);
		expect(result.status).toBe(126);
		expect(result.stderr).toContain(SUDO_ALONE);
		expect(result.stdout, "some of it ran").toBe("");
	});

	it("keeps fenced a call where sudo comes later, whatever the image says", () => {
		const result = run("cd . && sudo -n true", sessionsSudo(fence, road(true)));
		expect(result.stdout.split("\n").slice(0, 2)).toEqual(FENCED);
	});

	it("keeps it fenced for a fence that isn't a session's own bash", () => {
		const result = run("sudo -n true", fence);
		expect(result.stdout.split("\n").slice(0, 2)).toEqual(FENCED);
	});

	it("gives a language server's fence and a strict session no road", () => {
		const served = { ...fence, served: true };
		expect(sessionsSudo(served, road(true))).toBe(served);
		const strict: Sandbox = { kind: "strict", landrun: fence.landrun };
		expect(sessionsSudo(strict, road(true))).toBe(strict);
		const none: Sandbox = { kind: "none" };
		expect(sessionsSudo(none, road(true))).toBe(none);
	});

	it("keeps it fenced for a language server's fence handed a road all the same", () => {
		const result = run("sudo -n true", {
			...fence,
			served: true,
			sudo: road(true),
		});
		expect(result.stdout.split("\n").slice(0, 2)).toEqual(FENCED);
	});

	it("never lets a strict session's sudo out, though the image allows it", () => {
		const strict: Sandbox = { kind: "strict", landrun: fence.landrun };
		const result = run("sudo -n true", sessionsSudo(strict, road(true)));
		expect(result.stdout).not.toContain("the system's sudo");
	});

	it("keeps a command fenced for a caller outside pi, which takes no road", () => {
		const text = fenceRunText(
			{
				kind: "fence",
				words: ["sudo", "-n", "true"],
				folder: join(folder, "work"),
			},
			{
				env: { XDG_RUNTIME_DIR: runtimeDir, PI_SESSION_ID: "s-sudo" },
				home,
				sandbox: fence,
			},
		);
		expect(text, "the run was refused").toHaveProperty("text");
		expect("text" in text && text.text).toContain(fence.bwrap);
	});
});
