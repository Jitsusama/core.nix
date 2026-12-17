import { describe, expect, it } from "vitest";
import { scriptsRun } from "../../../../lib/core/internal/guardian/cloud-script-steps.ts";
import { judgeWithScripts } from "../../../../lib/core/internal/guardian/cloud-scripts.ts";
import {
	type CloudJudgement,
	judgeProductionCloud,
} from "../../../../lib/core/internal/guardian/production-cloud-gate.ts";

// The rows of 16 December, found beside `coproc`: a file run behind a
// keyword past bash's `time`, or behind a program that runs the rest
// of its words, said nothing where the same file run plainly said one
// grave call. The steps reading knew twelve such programs and took
// any other for the command's own, so it read no file past it. Each
// shape here was run on bash 5.3 with the program's own build, but
// for `parallel`, `nsenter`, `runuser` and `chroot`, which are read
// from their manuals: the first isn't on the machine that measured
// and the rest ask to be root before they run anything.

// A made-up production project, as the person's settings would name one.
const PROD: CloudJudgement = {
	projects: [{ id: "acme-prod", number: "111122223333" }],
};

const DELETE = "gcloud projects delete acme-prod";

/** Every path holds one line that deletes in production. */
const judge = (command: string) =>
	judgeWithScripts(command, PROD, () => `${DELETE}\n`);

/** The files a command runs: the program each is handed to, and its path. */
const runs = (command: string) =>
	scriptsRun(command).map((run) => [run.by ?? "", run.path, ...run.args]);

const GEN = [["python3", "gen.py"]];

describe("a file run behind a keyword past time", () => {
	it.each([
		["time { python3 gen.py; }", "a group"],
		["time ! python3 gen.py", "a bang"],
		["time if python3 gen.py; then :; fi", "an if"],
		["time while python3 gen.py; do :; done", "a while"],
		["time coproc python3 gen.py", "a coproc"],
		["time coproc gen { python3 gen.py; }", "a named coproc's group"],
		["time -p { python3 gen.py; }", "past time's flag"],
		["time -- { python3 gen.py; }", "past the end of its flags"],
		["time -p -- ! python3 gen.py", "past both"],
		["if time { python3 gen.py; }; then :; fi", "past a keyword before"],
	])("is read: `%s`, %s", (command) => {
		expect(runs(command)).toEqual(GEN);
		expect(judge(command)?.graveIn).toEqual(["gen.py"]);
	});

	it.each([
		["time python3 gen.py", []],
		["time -p python3 gen.py", []],
		["time -p -- python3 gen.py --all", ["--all"]],
		["/usr/bin/time -v python3 gen.py", []],
	])("is read still where no keyword follows: `%s`", (command, args) => {
		expect(runs(command)).toEqual([["python3", "gen.py", ...args]]);
	});
});

describe("a file run behind a program that runs its words", () => {
	it.each([
		["xargs python3 gen.py"],
		["xargs -n 1 -P 2 python3 gen.py"],
		["xargs -d , -a list.txt python3 gen.py"],
		["xargs --max-args 1 --arg-file list.txt python3 gen.py"],
		["watch python3 gen.py"],
		["watch -n 5 -d python3 gen.py"],
		["watch --interval 0.5 -x python3 gen.py"],
		["chrt 1 python3 gen.py"],
		["chrt -f 50 python3 gen.py"],
		["chrt -d --sched-runtime 5000 0 python3 gen.py"],
		["taskset 1 python3 gen.py"],
		["taskset 0x3 python3 gen.py"],
		["taskset ff python3 gen.py"],
		["taskset -c 0-3,5 python3 gen.py"],
		["flock /tmp/l python3 gen.py"],
		["flock -n /tmp/l python3 gen.py"],
		["flock -w 10 -E 3 deploy.lock python3 gen.py"],
		["unshare python3 gen.py"],
		["unshare -n python3 gen.py"],
		["unshare -U -w /srv python3 gen.py"],
		["unshare --map-user deploy --root /srv python3 gen.py"],
		["systemd-run python3 gen.py"],
		["systemd-run --user --wait python3 gen.py"],
		["systemd-run -u job -p MemoryMax=1G python3 gen.py"],
		["systemd-run --unit job --working-directory /srv python3 gen.py"],
		["parallel -j 4 python3 gen.py"],
		["parallel --jobs 4 --results out python3 gen.py"],
		["strace python3 gen.py"],
		["strace -f -o trace.log python3 gen.py"],
		["strace -e trace=open -s 200 python3 gen.py"],
		["chroot /srv python3 gen.py"],
		["chroot --userspec=deploy:ops /srv python3 gen.py"],
		["chroot --userspec deploy:ops /srv python3 gen.py"],
		["nsenter -t 1 -m python3 gen.py"],
		["nsenter --target 1 --setuid deploy python3 gen.py"],
		["runuser -u deploy -- python3 gen.py"],
		["runuser -u deploy -g ops python3 gen.py"],
		["sudo flock /tmp/l nice xargs python3 gen.py"],
		["if flock /tmp/l python3 gen.py; then :; fi"],
	])("is read: `%s`", (command) => {
		expect(runs(command)).toEqual(GEN);
		expect(judge(command)?.graveIn).toEqual(["gen.py"]);
	});

	it.each([
		["xargs -I {} python3 gen.py {}", ["{}"]],
		["parallel python3 gen.py ::: 1 2", [":::", "1", "2"]],
		["taskset 1 python3 gen.py 2", ["2"]],
	])("is read with the words it is handed: `%s`", (command, args) => {
		expect(runs(command)).toEqual([["python3", "gen.py", ...args]]);
	});

	// One word and no more stands between each of these and its program.
	it.each([
		["flock ./a.lock ./b.sh ./c.sh", ["", "./b.sh", "./c.sh"]],
		["taskset 1 ./b.sh ./c.sh", ["", "./b.sh", "./c.sh"]],
		["chroot ./root ./b.sh ./c.sh", ["", "./b.sh", "./c.sh"]],
		["chrt 1 ./b.sh 2", ["", "./b.sh", "2"]],
		["flock /tmp/l -c ./b.sh", ["", "./b.sh"]],
	])("is the word past the one it takes: `%s`", (command, run) => {
		expect(runs(command)).toEqual([run]);
	});

	it.each([
		["builtin source gen.sh", [["source", "gen.sh"]]],
		["builtin . gen.sh prod", [["source", "gen.sh", "prod"]]],
	])("is read past builtin as the shell's own: `%s`", (command, found) => {
		expect(runs(command)).toEqual(found);
	});
});

// Before these programs were known, one written by a path was read as
// a file run by that path, as a script named `watch` in a folder is.
// It may be that file still, so it is read as one as well as passed.
describe("a runner written by a path", () => {
	it.each([
		["scripts/watch deploy.sh", [["", "scripts/watch", "deploy.sh"]]],
		[
			"./flock /tmp/l python3 gen.py",
			[
				["", "./flock", "/tmp/l", "python3", "gen.py"],
				["python3", "gen.py"],
			],
		],
		[
			"/usr/bin/xargs bash gen.sh",
			[
				["", "/usr/bin/xargs", "bash", "gen.sh"],
				["bash", "gen.sh"],
			],
		],
		[
			"sudo bin/parallel -j 2 ./gen.sh",
			[
				["", "bin/parallel", "-j", "2", "./gen.sh"],
				["", "./gen.sh"],
			],
		],
		["./builtin cd ops", [["", "./builtin", "cd", "ops"]]],
		["tools/find . -name x", [["", "tools/find", ".", "-name", "x"]]],
		[
			"tools/find . -exec bash gen.sh \\;",
			[
				["", "tools/find", ".", "-exec", "bash", "gen.sh", ";"],
				["bash", "gen.sh"],
			],
		],
		[
			"find . -exec scripts/watch bash gen.sh \\;",
			[
				["", "scripts/watch", "bash", "gen.sh"],
				["bash", "gen.sh"],
			],
		],
	])("is read as a file too: `%s`", (command, found) => {
		expect(runs(command)).toEqual(found);
	});

	it("is passed alone where it is one the reading ever knew", () => {
		expect(runs("/usr/bin/env python3 gen.py")).toEqual(GEN);
		expect(runs("./sudo python3 gen.py")).toEqual(GEN);
	});
});

// A `cd` a program runs moves that program and not the shell, so the
// files after it are looked for where they were before it.
describe("a cd past a runner", () => {
	/** Where a file is looked for past a `cd ops` and then `command`. */
	const lookedFor = (command: string) =>
		scriptsRun(`cd ops; ${command}; ./gen.sh`).map((run) => run.path);

	it.each([
		["xargs cd /srv"],
		["flock /tmp/l cd /srv"],
		["xargs popd"],
		["watch cd -"],
		["find . -exec cd /srv \\;"],
	])("moves nothing: `%s`", (command) => {
		expect(lookedFor(command)).toEqual(lookedFor("true"));
	});

	it("moves the shell where the shell's own builtin runs it", () => {
		expect(lookedFor("builtin cd /srv")).toEqual(lookedFor("cd /srv"));
		expect(lookedFor("time { cd /srv; }")).toContain("/srv/gen.sh");
	});
});

describe("a file find runs", () => {
	it.each([
		["find . -exec python3 gen.py \\;", [["python3", "gen.py"]]],
		["find . -name x -exec python3 gen.py {} +", [["python3", "gen.py", "{}"]]],
		["find . -execdir python3 gen.py ';'", [["python3", "gen.py"]]],
		["find . -ok python3 gen.py \\;", [["python3", "gen.py"]]],
		["find . -okdir sudo -u deploy ./gen.sh \\;", [["", "./gen.sh"]]],
		[
			"find . -exec bash a.sh \\; -o -exec python3 gen.py {} \\;",
			[
				["bash", "a.sh"],
				["python3", "gen.py", "{}"],
			],
		],
		["sudo find / -exec python3 gen.py \\;", [["python3", "gen.py"]]],
	])("is read, each to its end: `%s`", (command, found) => {
		expect(runs(command)).toEqual(found);
		expect(judge(command)?.grave.length).toBeGreaterThan(0);
	});

	it("is none where find runs nothing", () => {
		expect(runs("find . -name gen.py -print")).toEqual([]);
		expect(runs("find ./gen.py -newer ./a.sh")).toEqual([]);
	});
});

describe("a string env splits and runs", () => {
	it.each([
		['env -S "python3 gen.py"'],
		['env -S"python3 gen.py"'],
		['env --split-string="python3 gen.py"'],
		['env --split-string "python3 gen.py"'],
		['env -i TZ=UTC -S "python3 gen.py"'],
		['sudo env -S "python3 gen.py"'],
	])("is read as the command it is: `%s`", (command) => {
		expect(runs(command)).toEqual(GEN);
		expect(judge(command)?.graveIn).toEqual(["gen.py"]);
	});

	it.each([
		[`env -S "${DELETE}"`],
		[`env -S"${DELETE}"`],
		[`env --split-string="${DELETE}"`],
		[`env -u HOME -S "${DELETE} --quiet"`],
	])("is judged for the cloud call in it: `%s`", (command) => {
		expect(judgeProductionCloud(command, PROD)?.grave).toHaveLength(1);
	});

	it("is no script where env is handed no such flag", () => {
		expect(judgeProductionCloud(`env echo "${DELETE}"`, PROD)).toBeNull();
		expect(judgeProductionCloud(`echo -S "${DELETE}"`, PROD)).toBeNull();
	});
});

// Known and left unread: each row is a file the shell has run and
// this guard does not find. One that starts being found is a row to
// move up, not a failure to hush.
describe("a file whose name or machine isn't in the command", () => {
	it.each([
		["ssh host python3 gen.py", "it runs on another machine"],
		["ls | xargs bash", "the file is named by what xargs reads"],
	])("is not read, a known gap: `%s`, %s", (command) => {
		expect(runs(command)).toEqual([]);
	});

	it("is looked for by the word that stands where its name will", () => {
		expect(runs("parallel bash ::: gen.sh")).toEqual([
			["bash", ":::", "gen.sh"],
		]);
		expect(runs("find . -name '*.sh' -exec bash {} \\;")).toEqual([
			["bash", "{}"],
		]);
		expect(runs("ls | xargs -I {} bash {}")).toEqual([["bash", "{}"]]);
	});
});
