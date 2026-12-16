/**
 * Sudo's road out of the agent fence (lib/internal/fence/fence-sudo.ts):
 * what reads as the image's word, where the machine's road looks for its
 * programs, which call is a lone sudo call, and a fenced session's
 * command run through stand-ins for bubblewrap, landrun and sudo, so
 * nothing here becomes root. The stand-in for bubblewrap says it ran, so
 * a command's output shows which side of the fence it ran on.
 */

import { spawn, spawnSync } from "node:child_process";
import {
	accessSync,
	chmodSync,
	constants,
	copyFileSync,
	existsSync,
	lstatSync,
	mkdirSync,
	mkdtempSync,
	readFileSync,
	realpathSync,
	rmSync,
	statSync,
	writeFileSync,
} from "node:fs";
import { tmpdir, userInfo } from "node:os";
import { delimiter, join } from "node:path";
import { fileURLToPath } from "node:url";
import { afterAll, beforeAll, describe, expect, it } from "vitest";
import { fenceRunText } from "../../../../lib/internal/fence/fence-run.ts";
import {
	type Lstat,
	loneSudo,
	machinesSudo,
	SUDO_ALLOWED,
	SUDO_ALONE,
	SUDO_RELAY_MARK,
	type SudoPrograms,
	type SudoRoad,
	sessionsSudo,
	sudoAllowed,
	sudoOutside,
	sudoRelay,
	sudoStands,
} from "../../../../lib/internal/fence/fence-sudo.ts";
import {
	type Sandbox,
	wrapFor,
} from "../../../../lib/internal/sandbox/sandbox.ts";
import type { Look } from "../../../../lib/internal/sandbox/system-program.ts";
import { until } from "../../../support/until.ts";
// Imported only to be named, so `--changed` runs this file when it changes.
import "../../../support/landrun-stand-in.sh";

/** A stand-in for landrun, which keeps only the variables it is told to. */
const LANDRUN_STAND_IN = fileURLToPath(
	new URL("../../../support/landrun-stand-in.sh", import.meta.url),
);

/** The first `program` on this process's `PATH`, if it holds one. */
function onPath(program: string): string | undefined {
	for (const folder of (process.env.PATH ?? "").split(delimiter)) {
		const at = join(folder, program);
		try {
			accessSync(at, constants.X_OK);
			return at;
		} catch {
			// Not in this folder.
		}
	}
	return undefined;
}

/** What lstat says of each path of a disk: a file, a folder or neither. */
type Found = { file?: boolean; folder?: boolean; uid?: number; mode?: number };

/** A look at a disk of `nodes` by path, root's own unless they say otherwise. */
function looking(nodes: Record<string, Found>, asked: string[] = []): Lstat {
	return (path) => {
		asked.push(path);
		const node: Found | undefined = nodes[path];
		if (node === undefined) return undefined;
		return {
			uid: node.uid ?? 0,
			mode: node.mode ?? 0o755,
			isFile: () => node.file === true,
			isDirectory: () => node.folder === true,
		};
	};
}

/** The image's word as root lays it: its file, in folders of root's alone. */
const LAID: Record<string, Found> = {
	"/": { folder: true },
	"/etc": { folder: true },
	"/etc/pi-fence": { folder: true },
	[SUDO_ALLOWED]: { file: true, mode: 0o644 },
};

describe("the image's word on sudo", () => {
	it("is a regular file root owns at /etc/pi-fence/sudo-allowed, each folder above it root's alone", () => {
		const asked: string[] = [];
		expect(sudoAllowed(looking(LAID, asked)), "root's own file").toBe(true);
		expect(asked, "another path was read").toEqual([
			"/",
			"/etc",
			"/etc/pi-fence",
			SUDO_ALLOWED,
		]);
		expect(SUDO_ALLOWED).toBe("/etc/pi-fence/sudo-allowed");
	});

	it.each<[string, Record<string, Found>]>([
		["its folder is empty", { ...LAID, [SUDO_ALLOWED]: undefined as never }],
		["a folder stands there", { ...LAID, [SUDO_ALLOWED]: { folder: true } }],
		["a link stands there", { ...LAID, [SUDO_ALLOWED]: {} }],
		[
			"the worker owns it",
			{ ...LAID, [SUDO_ALLOWED]: { file: true, uid: 1001 } },
		],
		[
			"the worker owns its folder",
			{ ...LAID, "/etc/pi-fence": { folder: true, uid: 1001 } },
		],
		[
			"its folder's group may write in it",
			{ ...LAID, "/etc/pi-fence": { folder: true, mode: 0o775 } },
		],
		[
			"anyone may write in a folder above it",
			{ ...LAID, "/etc": { folder: true, mode: 0o757 } },
		],
		["its folder is a link", { ...LAID, "/etc/pi-fence": {} }],
	])("is no word where %s", (_, nodes) => {
		expect(sudoAllowed(looking(nodes)), "sudo is allowed").toBe(false);
	});

	it("is no word where nothing is there or a folder can't be looked in", () => {
		expect(
			sudoAllowed(() => undefined),
			"allowed by nothing",
		).toBe(false);
		expect(
			sudoAllowed(() => {
				throw new Error("EACCES");
			}),
			"allowed by a folder it can't look in",
		).toBe(false);
	});

	/** Whether only root can change the folder at `path`, as the disk has it. */
	const rootsAlone = (path: string): boolean => {
		const found = lstatSync(path, { throwIfNoEntry: false });
		return (
			found?.isDirectory() === true &&
			found.uid === 0 &&
			(found.mode & 0o022) === 0
		);
	};

	/** A link in /etc, root's, that leads to a regular file root owns. */
	const link = ["/etc/os-release", "/etc/localtime", "/etc/mtab"].find(
		(path) => {
			try {
				const led = statSync(path);
				return (
					lstatSync(path).isSymbolicLink() && led.isFile() && led.uid === 0
				);
			} catch {
				return false;
			}
		},
	);

	it.runIf(link !== undefined && rootsAlone("/") && rootsAlone("/etc"))(
		"looks at what stands at the name on the disk itself, never where a link there leads",
		() => {
			expect(sudoAllowed(undefined, link), `allowed by the link ${link}`).toBe(
				false,
			);
		},
	);
});

describe("the machine's own road for sudo", () => {
	const SW = "/run/current-system/sw/bin";
	const WRAPPERS = "/run/wrappers/bin";

	/** A disk holding `programs`, every step to each root's alone. */
	function disk(programs: readonly string[]): Look {
		const folders = new Set(["/"]);
		for (const program of programs) {
			const parts = program.split("/").filter(Boolean).slice(0, -1);
			parts.forEach((_, at) => {
				folders.add(`/${parts.slice(0, at + 1).join("/")}`);
			});
		}
		return {
			lstat: (path) => {
				if (!(folders.has(path) || programs.includes(path))) {
					throw new Error(`ENOENT ${path}`);
				}
				return { uid: 0, mode: 0o755, isSymbolicLink: () => false };
			},
			readlink: () => "",
			runnable: (path) => programs.includes(path),
			rootOwners: () => [0],
		};
	}

	const SYSTEMS = ["env", "setsid", "setpriv", "bash"].map(
		(program) => `${SW}/${program}`,
	);

	it("takes sudo from where the system keeps its setuid programs, and the rest from the system's own", () => {
		const road = machinesSudo(disk([`${WRAPPERS}/sudo`, ...SYSTEMS]));
		expect(road.programs()).toEqual({
			sudo: `${WRAPPERS}/sudo`,
			env: `${SW}/env`,
			setsid: `${SW}/setsid`,
			setpriv: `${SW}/setpriv`,
			bash: `${SW}/bash`,
		});
	});

	it("has none where sudo is only among the system's other programs, which isn't the setuid one", () => {
		const road = machinesSudo(disk([`${SW}/sudo`, ...SYSTEMS]));
		expect(road.programs()).toBeUndefined();
	});

	it("has none where the system lacks one of the road's programs", () => {
		const road = machinesSudo(
			disk([`${WRAPPERS}/sudo`, ...SYSTEMS.filter((at) => !at.endsWith("iv"))]),
		);
		expect(road.programs()).toBeUndefined();
	});

	it("looks for none of them on PATH", () => {
		const user = userInfo().username;
		const looked: string[] = [];
		const look = disk([]);
		machinesSudo({
			...look,
			lstat: (path) => {
				looked.push(path);
				return look.lstat(path);
			},
		}).programs();
		const elsewhere = looked.filter(
			(path) =>
				!(
					path === "/" ||
					"/run/wrappers/bin/".startsWith(`${path}/`) ||
					`${SW}/`.startsWith(`${path}/`) ||
					`/etc/profiles/per-user/${user}/bin/`.startsWith(`${path}/`)
				),
		);
		expect(elsewhere).toEqual([]);
	});

	it("stands only where the image allows it and the system has its programs", () => {
		const programs = {
			sudo: "s",
			env: "e",
			setsid: "i",
			setpriv: "p",
			bash: "b",
		};
		const road = (allowed: boolean, has: boolean): SudoRoad => ({
			allowed: () => allowed,
			programs: () => (has ? programs : undefined),
		});
		expect(sudoStands(road(true, true)), "allowed, with its programs").toBe(
			true,
		);
		expect(sudoStands(road(true, false)), "allowed, a program missing").toBe(
			false,
		);
		expect(sudoStands(road(false, true)), "not allowed").toBe(false);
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
		// The way the refusal sends every caller: its lines are one word.
		[
			"sudo sh -c 'set -e\nmake\nmake install'",
			["sh", "-c", "set -e\nmake\nmake install"],
		],
		// A quote inside single quotes, as a shell's writer closes and reopens them.
		[
			"sudo sh -c 'echo '\\''hi'\\'' > /etc/x'",
			["sh", "-c", "echo 'hi' > /etc/x"],
		],
		["sudo echo a\\ b \\$HOME", ["echo", "a b", "$HOME"]],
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
		"sudo echo a\\",
		"sudo echo a\\\nb",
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
	const SEALED: SudoPrograms = {
		sudo: "/sealed/sudo",
		env: "/sealed/env",
		setsid: "/sealed/setsid",
		setpriv: "/sealed/setpriv",
		bash: "/sealed/bash",
	};
	const road = (allowed: boolean, has = true): SudoRoad => ({
		allowed: () => allowed,
		programs: () => (has ? SEALED : undefined),
	});
	const place = {
		home: "/home/w",
		env: {
			USER: "w",
			TERM: "xterm",
			PATH: "/work/.direnv/bin:/usr/bin",
			SUDO_ASKPASS: "/work/ask",
			PI_BASH_CALL: "a-mark",
		},
	};

	it("runs a lone call as the system's sudo, each word quoted again, under the relay and in an environment of its own", () => {
		const out = sudoOutside(
			'sudo sh -c \'echo "a b" > /etc/x\' "it\'s"',
			road(true),
			place,
		);
		const text = out !== undefined && "text" in out ? out.text : "";
		expect(text.slice(0, text.indexOf(" -c "))).toBe(
			"exec -a env '/sealed/env' -i 'HOME=/home/w' 'PATH=/etc/profiles/per-user/w/bin:/run/current-system/sw/bin' 'USER=w' 'LOGNAME=w' 'TERM=xterm' '/sealed/setsid' --wait '/sealed/setpriv' --pdeathsig TERM '/sealed/bash'",
		);
		expect(text).toContain(` -c '${SUDO_RELAY_MARK.replace("'", "'\\''")}\n`);
		expect(text.slice(text.lastIndexOf(" _ "))).toBe(
			" _ '/sealed/bash' '/sealed/sudo' 'sh' '-c' 'echo \"a b\" > /etc/x' 'it'\\''s'",
		);
		for (const kept of ["direnv", "SUDO_ASKPASS", "a-mark"]) {
			expect(text, "the session's own environment went out").not.toContain(
				kept,
			);
		}
	});

	it("refuses a call that holds more, in few words that end on the way to say it as one", () => {
		const out = sudoOutside("sudo true && id", road(true), place);
		expect(out).toEqual({ refused: SUDO_ALONE });
		expect(SUDO_ALONE).toContain("sudo sh -c '...'");
		expect(SUDO_ALONE.length).toBeLessThan(240);
		// Its other way is one the road takes as it is written.
		expect(loneSudo("sudo bash /run/user/1001/fix.sh")).toBeDefined();
	});

	it("changes nothing where the image doesn't allow it, the system lacks one of the road's programs, or there is no road", () => {
		expect(sudoOutside("sudo true", road(false), place)).toBeUndefined();
		expect(sudoOutside("sudo true && id", road(false), place)).toBeUndefined();
		expect(sudoOutside("sudo true", road(true, false), place)).toBeUndefined();
		expect(
			sudoOutside("sudo true && id", road(true, false), place),
		).toBeUndefined();
		expect(sudoOutside("sudo true", undefined, place)).toBeUndefined();
	});

	it("asks nothing of the machine for a command that doesn't begin with sudo", () => {
		const never: SudoRoad = {
			allowed: () => {
				throw new Error("the image's word was read");
			},
			programs: () => {
				throw new Error("sudo was looked for");
			},
		};
		expect(sudoOutside("cd /tmp && sudo true", never, place)).toBeUndefined();
		expect(sudoOutside("echo sudo", never, place)).toBeUndefined();
	});

	it("tells its relay by the words a shell was started with", () => {
		const out = sudoOutside("sudo sleep 60", road(true), place);
		const text = out !== undefined && "text" in out ? out.text : "";
		const relay = /-c '(# sudo'\\''s relay[\s\S]*)' _ /.exec(text)?.[1] ?? "";
		const script = relay.replaceAll("'\\''", "'");
		const relays = (argv: readonly string[]) =>
			sudoRelay(argv) ? "the relay" : "not the relay";
		expect(relays(["/sealed/bash", "-c", script, "_"])).toBe("the relay");
		expect(relays(["/sealed/bash", "-c", "sudo sleep 60"])).toBe(
			"not the relay",
		);
		expect(relays(["/sealed/sh", "-c", script])).toBe("not the relay");
		expect(relays(["/sealed/bash", script])).toBe("not the relay");
		expect(relays([])).toBe("not the relay");
	});
});

describe("a fenced session's command that begins with sudo, through stand-ins", () => {
	const bash = onPath("bash") ?? "/bin/bash";
	const env = onPath("env") ?? "/usr/bin/env";
	let folder: string;
	let home: string;
	let runtimeDir: string;
	let sudo: string;
	let setsid: string;
	let setpriv: string;
	let fence: Extract<Sandbox, { kind: "fence" }>;

	/** The road on a machine whose image allows it or doesn't, to `program` as sudo. */
	const road = (allowed: boolean, program: string = sudo): SudoRoad => ({
		allowed: () => allowed,
		programs: () => ({ sudo: program, env, setsid, setpriv, bash }),
	});

	/** What a sudo call run inside the fence says first: the PATH's own ran there. */
	const FENCED = ["the fence was laid", "a planted sudo"];

	/** The session's environment, a folder a fenced command can write on its PATH. */
	const session = () => ({
		PATH: `${folder}/planted:${process.env.PATH ?? ""}`,
		XDG_RUNTIME_DIR: runtimeDir,
		PI_SESSION_ID: "s-sudo",
		PI_BASH_CALL: "a-mark",
		USER: "someone",
	});

	/** What `command` runs as, for a session holding `sandbox` in `cwd`. */
	function textOf(command: string, sandbox: Sandbox, cwd: string): string {
		const wrap = wrapFor(sandbox, { cwd, env: session() }, home);
		return wrap ? wrap(command) : command;
	}

	/** Runs `command` as a session holding `sandbox` would, in the folder or `cwd`. */
	function run(command: string, sandbox: Sandbox, cwd: string = folder) {
		return spawnSync(bash, ["-c", textOf(command, sandbox, cwd)], {
			cwd,
			env: session(),
			encoding: "utf8",
			stdio: ["ignore", "pipe", "pipe"],
		});
	}

	/** Writes a program of `lines` at `path`, run by this machine's bash. */
	function program(path: string, lines: readonly string[]): string {
		writeFileSync(path, [`#!${bash}`, ...lines, ""].join("\n"));
		chmodSync(path, 0o755);
		return path;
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
		const bwrap = program(join(folder, "bwrap"), [
			'while [ "$1" != -- ]; do shift; done',
			"shift",
			"echo 'the fence was laid'",
			'exec "$@"',
		]);
		const landrun = join(folder, "landrun");
		copyFileSync(LANDRUN_STAND_IN, landrun);
		chmodSync(landrun, 0o755);
		// Says which sudo ran, each word it was given and what it was run in.
		const says = (which: string) => [
			`echo "${which} sudo"`,
			'printf "word:%s\\n" "$@"',
			'echo "path:$PATH"',
			'echo "home:$HOME"',
			'echo "mark:$PI_BASH_CALL"',
		];
		sudo = program(join(folder, "sudo"), says("the system's"));
		// One a fenced command could have laid on the session's PATH.
		program(join(folder, "planted/sudo"), says("a planted"));
		// Stand-ins that only run what follows their own words, so a case
		// that stops nothing needs neither program on this machine.
		setsid = program(join(folder, "setsid"), ["shift", 'exec "$@"']);
		setpriv = program(join(folder, "setpriv"), ["shift 2", 'exec "$@"']);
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

	it("runs a lone call outside the fence, as the system's sudo with its own words and the system's PATH, where the image allows it", () => {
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
			"path:/etc/profiles/per-user/someone/bin:/run/current-system/sw/bin",
			`home:${home}`,
			"mark:",
			"",
		]);
		expect(result.status).toBe(0);
	});

	it("keeps its exit and what it is given to read", () => {
		const reads = program(join(folder, "reads"), ["cat", "exit 7"]);
		const text = textOf(
			"sudo true",
			sessionsSudo(fence, road(true, reads)),
			folder,
		);
		const result = spawnSync(bash, ["-c", text], {
			cwd: folder,
			env: session(),
			encoding: "utf8",
			input: "handed in\n",
		});
		expect(result.stdout).toBe("handed in\n");
		expect(result.status).toBe(7);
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

	it("gives no road to a language server's fence, a strict session, or a fence drawn from a sandbox by no name", () => {
		const served = { ...fence, served: true };
		expect(sessionsSudo(served, road(true))).toBe(served);
		const strict: Sandbox = { kind: "strict", landrun: fence.landrun };
		expect(sessionsSudo(strict, road(true))).toBe(strict);
		const none: Sandbox = { kind: "none" };
		expect(sessionsSudo(none, road(true))).toBe(none);
		const unnamed = { ...fence, note: 'PI_SANDBOX="STRICT" names no sandbox' };
		expect(sessionsSudo(unnamed, road(true))).toBe(unnamed);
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
		const strict: Sandbox = {
			kind: "strict",
			landrun: fence.landrun,
			nixDoors: { ownSocket: () => false, rootsAlone: () => true },
			grants: () => ({ read: [], write: [] }),
		};
		// From a folder of its own, since a strict session's command is
		// refused, whatever it is, where its folder holds the home.
		const result = run(
			"sudo -n true",
			sessionsSudo(strict, road(true)),
			join(folder, "work"),
		);
		expect(result.stdout.split("\n")[0], result.stderr).toBe("a planted sudo");
	});

	it("keeps a command fenced for a caller outside pi, even one handed a session's road", () => {
		const text = fenceRunText(
			{
				kind: "fence",
				words: ["sudo", "-n", "true"],
				folder: join(folder, "work"),
			},
			{
				env: { XDG_RUNTIME_DIR: runtimeDir, PI_SESSION_ID: "s-sudo" },
				home,
				sandbox: sessionsSudo(fence, road(true)),
			},
		);
		expect(text, "the run was refused").toHaveProperty("text");
		const ran = "text" in text ? text.text : "";
		expect(ran).toContain(fence.bwrap);
		expect(ran, "its sudo went out").not.toContain(sudo);
	});

	const realSetsid = onPath("setsid");
	const realSetpriv = onPath("setpriv");

	it.runIf(
		process.platform === "linux" &&
			realSetsid !== undefined &&
			realSetpriv !== undefined,
	)(
		"ends what sudo started when its shell's group is killed, as a stop kills it",
		async () => {
			// A sudo that runs what it is asked as this account, so the kill
			// the relay asks root for is one this test can make.
			const runs = program(join(folder, "runs"), [
				'[ "$1" = -n ] && shift',
				'exec "$@"',
			]);
			const stopped: SudoRoad = {
				allowed: () => true,
				programs: () => ({
					sudo: runs,
					env,
					setsid: realSetsid ?? "",
					setpriv: realSetpriv ?? "",
					bash,
				}),
			};
			const pidFile = join(folder, "started");
			const text = textOf(
				`sudo ${bash} -c 'echo $$ > ${pidFile}; exec sleep 300'`,
				sessionsSudo(fence, stopped),
				folder,
			);
			const shell = spawn(bash, ["-c", text], {
				cwd: folder,
				env: session(),
				detached: true,
				stdio: "ignore",
			});
			const alive = (pid: number) => {
				try {
					process.kill(pid, 0);
					return true;
				} catch {
					return false;
				}
			};
			const written = () =>
				existsSync(pidFile) && /^\d+\n$/.test(readFileSync(pidFile, "utf8"));
			await until(
				"what sudo was asked to run to write its pid",
				written,
				10_000,
			);
			const started = Number(readFileSync(pidFile, "utf8"));
			try {
				expect(alive(started), "what sudo started is alive").toBe(true);

				// pi's stop: the shell's group, killed outright. The relay left it.
				process.kill(-(shell.pid ?? 0), "SIGKILL");

				await until(
					"what sudo started to end once its shell's group was killed",
					() => !alive(started),
					10_000,
				);
			} finally {
				// Whatever a failed case left: this test's own program, by its pid.
				if (alive(started)) process.kill(started, "SIGKILL");
			}
		},
		20_000,
	);
});
