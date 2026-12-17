/**
 * Where a heavy build runs: refused on the person's own machine,
 * naming a lent builder or a room, and left alone everywhere else and
 * for anything that only reads. The place is the one the queue knew
 * before a config told it (`told-before.ts`), handed in as a config
 * hands it.
 */

import { describe, expect, it } from "vitest";
import {
	heavyBuildOf,
	heavyBuildRefusal,
	namesHeavyBuild,
} from "../../../../lib/internal/priority/builds-away.ts";
import { PLACE_TOLD } from "./place-told.ts";

const home = "/home/joel";
const tree = `${home}/wharf/trees/fix/src`;
/** The person's own machine, told so by its config. */
const own = { machine: "tern", ownMachine: "tern" };
const inTree = { ...PLACE_TOLD, home, cwd: `${tree}/areas/tools`, ...own };
const inSrc = { ...PLACE_TOLD, home, cwd: `${home}/src/core.nix`, ...own };

const TEC_BUILDS = [
	"tex build //areas/tools/x:y",
	"tex test //areas/tools/x/...",
	"tex install //a:b",
	"timeout 3000 tex build //a:b 2>&1 | tail -5",
	"cd ~/wharf/trees/fix/src && tex --verbose build //a:b",
	"bash -c 'tex test //a:b'",
	"find . -name BUILD -exec tex build {} +",
	"/usr/bin/nice tex build //a:b",
	"nice -n 19 tex build //a:b",
	"ionice -c 3 tex build //a:b",
	"nohup tex build //a:b",
	"timeout -s KILL 600 tex build //a:b",
	"systemd-run --user --scope tex build //a:b",
	"jobs-broker run --quest X -- tex build //a:b",
	"stdbuf -o L tex build //a:b",
	"/run/current-system/sw/bin/timeout 60 tex test //a:b",
	"env -C /tmp tex build //a:b",
	// An option's folder named for a builder, or a sender, hides nothing.
	"env -C ~/wharf/trees/fix/src/nix tex build //a:b",
	"env -C /tmp/ssh tex build //a:b",
	"/usr/bin/nice nix shell nixpkgs#jq -c tex build //a:b",
	// A shell's body under a wrapper the queue doesn't strip.
	"jobs-broker run -- bash -c 'tex build //a:b'",
	"/usr/bin/nice sh -c 'tex test //a:b'",
	"env -C /tmp bash -c 'tex build //a:b'",
	"watch -n 60 tex build //a:b",
	"strace -f tex build //a:b",
	"systemd-inhibit --what=idle tex test //a:b",
	"xargs -n 1 tex build < targets",
	// A verb that ends at a redirect, with no space before it.
	"tex build>log",
	"tex test>/tmp/out 2>&1",
	"tex test<targets",
	"/usr/bin/nice ~/.bin/tex build //a:b",
	// A sender's name given as an option's value sends nothing away.
	"env -C ssh tex build //a:b",
	"jobs-broker run --quest ssh -- tex build //a:b",
	// Wrappers that hand their quoted words to a shell.
	"watch -n 60 'tex build //a:b'",
	"flock /tmp/l -c 'tex build //a:b'",
	"nice watch 'tex test //a:b'",
	"parallel tex build ::: //a:b //c:d",
	"chronic tex build //a:b",
	"flock -xn /tmp/l tex build //a:b",
] as const;

const NIX_BUILDS = [
	"nix build .#checks.x86_64-linux.lint",
	"nix flake check",
	"nix --option tarball-ttl 86400 build .#x",
	"nix-build -A x",
	"nice nix build .#x",
	"/usr/bin/ionice -c 3 nix flake check",
	"timeout -s KILL 600 nix build .#x",
	"systemd-run --user --scope nix-build -A x",
	"sudo -u mosh nix build .#x",
	"/usr/bin/flock -xn /tmp/l nix build .#x",
	"flock -w5 /tmp/l nix build .#x",
] as const;

const NIX_NAMING_WHARF = [
	"nix build ~/wharf/trees/fix/src/areas/tools#x",
	"nom build ~/wharf/trees/fix/src/areas/tools#x",
	"cd '/home/joel/wharf/trees/fix/src' && nix build .#x",
	"cd ~/wharf/trees/fix/src && nix-offload there --here",
	"cd ~/wharf/trees/fix/src && nix-fast-build --flake .#checks",
	"(cd ~/wharf/trees/fix/src && nix build .#x)",
	"cd ~/wharf/trees/fix/src >/dev/null 2>&1 && nix build .#x",
	"X=$(cd ~/wharf/trees/fix/src && nix build .#x)",
	"pushd ~/wharf/trees/fix/src && nix build .#x",
	"nix flake check $HOME/wharf/trees/fix/src/areas/tools",
	"cd ~/wharf/trees/fix/src/areas/tools && nix build .#x",
	"nix build path:/home/joel/wharf/trees/fix/src#x",
	"nice nom build ~/wharf/trees/fix/src/areas/tools#x",
	// A wrapper that moves the build into Wharf, from outside it.
	"env -C ~/wharf/trees/fix/src nix build .#x",
	"direnv exec ~/wharf/trees/fix/src nix build .#x",
	"systemd-run --user --scope --working-directory=/home/joel/wharf/trees/fix/src nix build .#x",
	"env -C ../../wharf/trees/fix/src nix build .#x",
	"systemd-run --user --scope --working-directory=../../wharf nix build .#x",
	// Round 000015 on #2768: a property, a folder only the shell works
	// out, grouped and shortened options, and a tree run inside.
	"systemd-run --user --scope -p WorkingDirectory=/home/joel/wharf/trees/fix/src nix build .#x",
	"systemd-run --user --property=WorkingDirectory=~/wharf/trees/fix/src nix build .#x",
	"env -C ~/wharf/trees/$T/src nix build .#x",
	'direnv exec "$HOME/wharf/trees/$TREE/src" nix build .#x',
	"env -iC ~/wharf/trees/fix/src nix build .#x",
	"env --chd ~/wharf/trees/fix/src nix build .#x",
	"bwrap --bind ~/wharf/trees/fix/src /src --chdir /src nix build .#x",
	"chroot ~/wharf/trees/fix/src nix build .#x",
	"systemd-run --user -p 'WorkingDirectory=~/wharf/trees/fix/src' nix build .#x",
	"env -vC/home/joel/wharf/trees/fix/src nix build .#x",
	// A bwrap with no --chdir runs at the caller's path, bound from Wharf.
	'bwrap --bind ~/wharf/trees/fix/src "$PWD" nix build .#x',
	"bwrap --bind ~/wharf/trees/fix/src /home/joel/src/core.nix nix build .#x",
	// Round 000001 on #2772: the caller's folder spelled as the shell
	// reads it, a mount at the root, a wrapper's move before bwrap, the
	// last mount winning, and an overlay.
	"bwrap --bind ~/wharf/trees/fix/src ~/src/core.nix nix build .#x",
	'bwrap --bind ~/wharf/trees/fix/src "$PWD"/ nix build .#x',
	"bwrap --bind ~/wharf/trees/fix/src /home/joel/src/core.nix/ nix build .#x",
	"bwrap --bind ~/wharf / nix build .#x",
	"env -C /tmp bwrap --bind ~/wharf/trees/fix/src /tmp nix build .#x",
	"bwrap --bind /tmp/y /home/joel --bind ~/wharf/trees/fix/src /home/joel/src/core.nix nix build .#x",
	'bwrap --overlay-src ~/wharf/trees/fix/src --tmp-overlay "$PWD" nix build .#x',
	// Round 000005 on #2775: a sure Wharf mount before one it can't read,
	// a relative folder outside read from where bwrap was started, and a
	// wrapper inside bwrap moving into a Wharf mount.
	'bwrap --bind ~/wharf/trees/fix/src /home/joel/src/core.nix --bind /tmp/y "$TMPDIR" nix build .#x',
	"env -C /home/joel bwrap --bind wharf/trees/fix/src /home/joel nix build .#x",
	"bwrap --bind ~/wharf/trees/fix/src /src env -C /src nix build .#x",
	// Round 000008 on #2776: a quoted inside with a space, which reaches
	// the reader empty; a relative folder mounted from a folder in doubt;
	// bwrap's HOME where no mount holds the caller's folder; and a
	// relative inside, which bwrap reads from its root.
	'bwrap --bind ~/wharf/trees/fix/src /home/joel/src/core.nix --bind /tmp/y "/tmp/a b" nix build .#x',
	'env -C "$T" bwrap --bind wharf/trees/fix/src "$PWD" nix build .#x',
	"env -C /tmp bwrap --bind ~/wharf/trees/fix/src /home/joel nix build .#x",
	"bwrap --bind ~/wharf/trees/fix/src home/joel/src/core.nix nix build .#x",
	// Round 000013 on #2779: a relative source below bwrap's --chdir from a
	// folder in doubt, an inner wrapper's relative folder, a HOME the shell
	// gives bwrap, and a HOME fallen back on where the source holding the
	// caller's folder lacks it (round 000008 on #2782, D).
	'env -C "$T" bwrap --bind wharf/trees/fix/src /src --chdir /src/a nix build .#x',
	"bwrap --bind /tmp/y /home/joel/src/core.nix --bind ~/wharf/trees/fix/src /home/joel/src/core.nix/sub env --chdir sub nix build .#x",
	"HOME=/tmp/h bwrap --bind ~/wharf/trees/fix/src /tmp/h nix build .#x",
	"env HOME=/tmp/h bwrap --bind ~/wharf/trees/fix/src /tmp/h nix build .#x",
	"bwrap --bind ~/wharf/trees/fix/src /home/joel --bind /tmp/empty /home/joel/src nix build .#x",
	// Round 000005 on #2779: a two-value option bwrap's list lacked, and
	// an option newer than bwrap 0.13.1, before the mounts.
	"bwrap --chmod 0755 /tmp --bind ~/wharf/trees/fix/src /src --chdir /src nix build .#x",
	"bwrap --newer-than-these --bind ~/wharf/trees/fix/src /src --chdir /src nix build .#x",
	// Round 000008 on #2782: a folder bound from a descriptor, a link
	// bwrap's --chdir follows, options read from a descriptor, and an
	// inner --chdir past an option bwrap's list lacks.
	"bwrap --bind-fd 3 /src --chdir /src nix build .#x 3<~/wharf/trees/fix/src",
	"bwrap --bind ~/wharf/trees/fix/src /src --symlink /src /w --chdir /w nix build .#x",
	"bwrap --args 3 nix build .#x 3<args.bin",
	// Round 000013 on #2787: a bind through a link made before it, and a
	// Wharf folder a redirect alone names.
	"bwrap --dir /src --symlink src /x --bind ~/wharf/trees/fix/src /x/a --chdir /src/a nix build .#x",
	"nix build .#x <~/wharf/trees/fix/src/in",
	// A HOME= word that is flock's lock file, not the HOME bwrap is given,
	// and a Wharf tree at bwrap's root, where it falls back to running.
	"flock HOME=/tmp bwrap --bind ~/wharf/trees/fix/src /home/joel --bind /tmp/empty /home/joel/src nix build .#x",
	"bwrap --bind ~/wharf/trees/fix/src / --bind /tmp/e /home nix build .#x",
	// Round 000022 on #2789: a link onto the caller's folder (a), a mount
	// climbing out past a link (b), a link onto a folder only the shell
	// names (c), and a root under a caller's folder bwrap may leave
	// unmade, or a HOME it may unset (d).
	'bwrap --bind ~/wharf/trees/fix/src /w --symlink /w "$PWD" nix build .#x',
	"bwrap --bind /tmp/e /src/sub --symlink /src/sub /l --bind ~/wharf/trees/fix/src /l/../sub --chdir /src/sub nix build .#x",
	'bwrap --bind ~/wharf/trees/fix/src /w --symlink /w "$T" nix build .#x',
	"bwrap --bind ~/wharf/trees/fix/src / --bind /tmp/h /home --bind-try /tmp/e /home/joel/src/core.nix nix build .#x",
	"bwrap --bind ~/wharf/trees/fix/src / --bind /tmp/h /home/joel --unsetenv HOME nix build .#x",
	"bwrap --newer-than-these --bind ~/wharf/trees/fix/src /home/joel/src/core.nix env --chdir /tmp nix build .#x",
	"/usr/bin/nice nix-fast-build --flake ~/wharf/trees/fix/src#checks",
	// A folder climbing past a link may be anywhere below a mount, Wharf
	// under the root's, and a mount past a link in doubt may be anywhere
	// (round 000036 on #2789, F4 and F2).
	"bwrap --ro-bind / / --symlink usr/lib /lib64 --chdir /home/joel env -C wharf/trees/fix/src/a/.. nix build .#x",
	"bwrap --ro-bind / / --symlink usr/lib /lib64 --chdir home/joel/wharf/trees/fix/src/a/.. nix build .#x",
	"bwrap --bind ~/wharf/trees/fix/src / --symlink /tmp/s /home/x/../joel/src --bind /tmp/c /home/joel/src/core.nix --bind /tmp/hh /tmp --setenv HOME /tmp/h nix build .#x",
	// A try-bind may leave the mount before it in place, a tmpfs hides
	// the caller's folder, and a quoted or HOME climb is still a climb.
	'bwrap --bind ~/wharf/trees/fix/src "$PWD" --bind-try /tmp/missing "$PWD" nix build .#x',
	"bwrap --bind ~/wharf/trees/fix/src / --bind /tmp/c /home/joel/src/core.nix --bind /tmp/h /tmp/h --setenv HOME /tmp/h --tmpfs /home nix build .#x",
	'bwrap --bind /tmp/e /src/sub --symlink /src/sub /l --bind ~/wharf/trees/fix/src "/l/.."/sub --chdir /src/sub nix build .#x',
	"bwrap --bind ~/wharf/trees/fix/src /home/joel/src/core.nix --bind-try /tmp/missing /home/joel/src/core.nix nix build .#x",
	// A quoted source, and a link a later tmpfs hides (round 000006 on
	// #2794, F2 and F1).
	'bwrap --bind "/home/joel/wharf" "$T" nix build .#x',
	"bwrap --symlink /src /tmp/l --tmpfs /tmp --bind ~/wharf/trees/fix/src /tmp/l --chdir /tmp/l nix build .#x",
	"bwrap --bind ~/wharf/trees/fix/src /src --symlink /src/sub /l --setenv HOME /l/.. --bind /tmp/c /home/joel/src/core.nix nix build .#x",
	// A Wharf tree bound past more places than are walked after an option
	// bwrap's list lacks (round 000005 on #2789, A).
	`bwrap --newer-than-these ${"--ro-bind /tmp/e /tmp/e ".repeat(20)}--bind ~/wharf/trees/fix/src /home/joel/src/core.nix nix build .#x`,
] as const;

const LEFT_ALONE = [
	"tex query //a/...",
	"tex --help build",
	"nix eval --raw .#x.drvPath",
	"nix path-info .#x",
	"nix derivation show .#x",
	"echo 'tex build //a:b'",
	"nix-offload there --changed",
	"nix-offload there --run -- tex build //a:b",
	"ssh room tex build //a:b",
	"nice ssh room tex build //a:b",
	"/usr/bin/timeout 600 nix-offload there --run -- tex build //a:b",
	"nohup tex query //a/...",
	"/usr/bin/nice /usr/bin/ssh room tex build //a:b",
	// A folder named for a verb is a search, not a build.
	"timeout 30 rg tex build/",
	"jobs-broker run -- ssh room bash -c 'tex build //a:b'",
	"git log --grep 'nix build'",
	"nix build --help",
	"cd ~/src/mycelium && nix build .#x",
	"nix build github:Jitsusama/mycelium/abc#checks.x",
	"nix build nixpkgs#hello",
	"nix build path:/home/joel/src/core.nix#x",
	"nix build git+file:///home/joel/src/core.nix#x",
	// The integration cell's Mac builds, typed from a Wharf folder.
	`timeout 900 ssh -o BatchMode=yes kestrel 'nix build --no-link "github:Jitsusama/mycelium/abc#checks.aarch64-darwin.mycelium" > /tmp/x.out 2>&1'`,
	// A sender after a wrapper's option that takes no value sends away.
	"env -i ssh room tex build //a:b",
	"timeout --foreground 60 ssh room tex build //a:b",
	"timeout -s KILL 60 ssh room tex build //a:b",
	"systemd-run --user --scope ssh room tex build //a:b",
	"sudo -E nice -n 5 ssh room tex build //a:b",
] as const;

/**
 * A Nix build outside Wharf whose wrapper's words name Wharf without
 * moving it there (round 000001 on #2765, G).
 */
const NAMING_WHARF_IN_PLACE = [
	"WHARF=~/wharf/trees/fix/src nix build .#x",
	"env WHARF=~/wharf/trees/fix/src nix build .#x",
	"flock ~/wharf/.lock nix build .#x",
	"timeout 60 flock /home/joel/wharf/.lock nix build .#x",
	"systemd-run --user -p WorkingDirectory=/home/joel/src/x nix build .#x",
	"bwrap --ro-bind ~/wharf /wharf --chdir /tmp nix build .#x",
	"bwrap --setenv WHARF ~/wharf/trees/fix/src nix build .#x",
	"bwrap --bind ~/wharf/trees/fix/src /home/joel/src/core.nix --bind /tmp/y /home/joel nix build .#x",
	// A mount in doubt below a folder Wharf is never in (round 000036 on
	// #2789, F4).
	'bwrap --ro-bind /nix /nix --bind /tmp/x "$T" --chdir /nix/store nix build .#x',
	// A folder bound onto itself stays where it was (round 000006 on
	// #2794, F3).
	'bwrap --ro-bind / / --bind "$TMPDIR" "$TMPDIR" nix build .#x',
	// A builder's own folder option moves no wrapper (round 000001 on
	// #2772, E).
	"env nix-fast-build --chdir ../../wharf/trees/fix/src",
] as const;

/** A zone's dev environment built here, by dex or by Nix, however wrapped. */
const DEV_ENV_BUILDS = [
	"dex up",
	"dex up --bare",
	"timeout 1200 dex up --bare 2>&1 | tail -5",
	"cd system/scm/delta && dex up",
	"/usr/bin/env dex up",
	"/usr/bin/timeout 600 dex up --bare",
	"env -- dex up",
	"dex --verbose up",
	"jobs-broker run -- dex up --bare",
	"nix develop",
	"nix develop -c make",
	"nix print-dev-env .#default",
	"nix shell .#tools -c true",
	"nix --option tarball-ttl 86400 develop",
	"/usr/bin/env nix develop",
	"/usr/bin/timeout 600 nix print-dev-env",
	"env -- nix shell .#tools -c true",
	"nice -n 5 nohup nix develop",
	"jobs-broker run -- nix develop -c make",
	"nix develop --override-input nixpkgs github:NixOS/nixpkgs",
	"nix develop --profile /tmp/p",
	"nix develop -c psql -h localhost",
	"/usr/bin/ionice -c 3 nix develop",
	"ionice -c 3 dex up",
	// An option's folder hides nothing, and each dex past a wrapper is read.
	"env -C /tmp/dev dex up",
	"env -C /usr/bin/dev dex up",
	"/usr/bin/timeout -s KILL 600 dex up",
	"/usr/bin/env -u VAR nix develop",
	"env -C /dir dex up",
	"systemd-run --unit x dex up",
	"stdbuf -o L nix develop",
	"jobs-broker run --quest X -- dex up",
	"nix develop --override-flake nixpkgs github:o/r",
	"nix develop --system x86_64-linux",
	"nix develop --some-setting value",
	"nix develop -f . shell",
] as const;

/** Dev environments built elsewhere, or asked about, or another verb. */
const DEV_ENV_LEFT = [
	"dex up --help",
	"dex tree list",
	"dex cd x",
	"git commit -m 'dex up'",
	"echo dex up later",
	"nix-offload there --run -- dex up",
	"ssh room dex up",
	"nix shell nixpkgs#git -c git status",
	"nix develop github:o/r#x -c true",
	"nix develop --help",
	"make -C dex up",
	"docker compose -p dex up -d",
	"npm run dex -- up",
	"mkdir dex up",
	"timeout 60 ssh room dex up",
	"/usr/bin/env nix-offload there --run -- dex up",
	"timeout 60 ssh room nix develop",
	"nix develop -f ~/src/x/default.nix shell",
	"nix develop --impure github:o/r -c true",
] as const;

/**
 * Builds whose program is spelt through a quote, `$'...'` among them,
 * which the shell takes away and the reading reads past.
 */
const SPELT_THROUGH_QUOTES = [
	"t$'e'x build //a:b",
	"te$''x build //a:b",
	"$'tex' build //a:b",
	"n$'i'x build .#x",
	"n''om build .#x",
	"d$'e'x up",
	"d''ex up",
];

describe("a Wharf build on the person's machine", () => {
	it.each(TEC_BUILDS)("is refused for tex: %s", (command) => {
		const reason = heavyBuildRefusal(command, inSrc);
		expect(reason, "refused wherever it stands").toMatch(
			/is a heavy build, refused on/u,
		);
		expect(reason).toContain("mesh_sprout");
	});

	it.each(NIX_BUILDS)("is refused for nix in a Wharf tree: %s", (command) => {
		const reason = heavyBuildRefusal(command, inTree);
		expect(reason).toContain("nix-offload there --changed");
	});

	it.each(NIX_NAMING_WHARF)("is refused naming Wharf: %s", (command) => {
		expect(heavyBuildRefusal(command, inSrc), command).toContain(
			"lent builder",
		);
	});

	it.each(LEFT_ALONE)("is left alone as a read: %s", (command) => {
		expect(heavyBuildRefusal(command, inTree)).toBeUndefined();
	});

	it.each(NAMING_WHARF_IN_PLACE)(
		"is left alone where it stands: %s",
		(command) => {
			expect(heavyBuildOf(command, inSrc), command).toBeUndefined();
		},
	);

	it("leaves a Nix build outside Wharf alone", () => {
		expect(heavyBuildRefusal("nix build .#x", inSrc)).toBeUndefined();
		expect(
			heavyBuildRefusal("nixos-rebuild build --flake .#tern", inSrc),
		).toBeUndefined();
	});

	it.each(["path:.#x", "path:./areas#x", "git+file:.#x", "path:$PWD#x"])(
		"counts %s as the flake where it stands",
		(flake) => {
			expect(heavyBuildOf(`nix build ${flake}`, inTree)?.by).toBe("nix");
		},
	);

	it("keeps a subshell's cd to the subshell", () => {
		const out = "(cd ~/src/core.nix && nix build .#y); nix build .#x";
		expect(heavyBuildOf(out, inTree)?.run).toBe("nix build .#x");
		const away = "(cd ~/wharf/trees/fix/src); nix build .#x";
		expect(heavyBuildOf(away, inSrc)).toBeUndefined();
	});

	it("follows each cd to where the build runs", () => {
		const away =
			"cd ~/wharf/trees/fix/src && nix eval .#x; cd ~/src/core.nix && nix build .#y";
		expect(
			heavyBuildRefusal(away, inSrc),
			"a build after a cd out",
		).toBeUndefined();
		const back =
			"cd ~/src/core.nix && nix build .#y; cd ~/wharf && nix build .#x";
		expect(heavyBuildOf(back, inSrc)?.run).toBe("nix build .#x");
		expect(
			heavyBuildOf("cd && nix build .#x", inTree),
			"cd alone goes home",
		).toBeUndefined();
		expect(
			heavyBuildOf("cd /tmp; bash -c 'nix build .#x'", inTree),
			"a shell started after the cd",
		).toBeUndefined();
		expect(heavyBuildOf("cd ~/wharf; bash -c 'nix build .#x'", inSrc)?.by).toBe(
			"nix",
		);
	});

	it.each(DEV_ENV_BUILDS)("is refused for a zone's dev env: %s", (command) => {
		const reason = heavyBuildRefusal(command, inTree);
		expect(reason, "refused in a Wharf tree").toContain("home line");
		expect(reason, "not the cores' night").not.toContain("load to 38");
		expect(reason).toContain("mesh_sprout");
	});

	it.each(DEV_ENV_LEFT)("leaves a dev env alone: %s", (command) => {
		expect(heavyBuildRefusal(command, inTree)).toBeUndefined();
	});

	it("leaves dex up and nix develop outside Wharf alone", () => {
		expect(heavyBuildRefusal("dex up", inSrc), "dex up").toBeUndefined();
		expect(heavyBuildRefusal("nix develop", inSrc), "develop").toBeUndefined();
		expect(
			heavyBuildRefusal(`nix shell nixpkgs#jq -c jq . ${tree}/a.json`, inSrc),
			"a Wharf path given to the program within",
		).toBeUndefined();
	});

	it("refuses a Nix dev env naming a Wharf flake from outside Wharf", () => {
		const reason = heavyBuildRefusal(`nix develop ${tree}#x`, inSrc);
		expect(reason, "named by its path").toContain("home line");
	});

	// The guard asks this before it reads a command at all, on every
	// machine, so it may pass over nothing the reading would refuse
	// (council 000027, F26).
	it.each([
		...TEC_BUILDS,
		...NIX_BUILDS,
		...NIX_NAMING_WHARF,
		...NAMING_WHARF_IN_PLACE,
		...DEV_ENV_BUILDS,
		't"e"x build //a:b',
		"te\\\nx build //a:b",
		"'nix' build .#x",
		...SPELT_THROUGH_QUOTES,
	])("is named as one that could build Wharf: %s", (command) => {
		expect(
			namesHeavyBuild(command, PLACE_TOLD),
			"read on past the cheap look",
		).toBe(true);
	});

	// The look is held to the reading, not to a list of spellings: each
	// of these the reading itself takes as a build (council 000028,
	// F48 and F52).
	it.each(SPELT_THROUGH_QUOTES)(
		"is refused spelt through a quote the shell takes away: %s",
		(command) => {
			expect(heavyBuildRefusal(command, inTree)).toContain("mesh_sprout");
		},
	);

	it.each([
		"ls -la",
		"git status",
		"pnpm vitest run a.test.ts",
		"",
		// Most commands hold one of these, and none runs a program
		// (council 000028, F58).
		"ls x 2>/dev/null",
		"cat a > /dev/stderr; read -r line < /dev/tty",
		'git log >"/dev"/null',
	])("is not named by a command with no builder's name: %s", (command) => {
		expect(namesHeavyBuild(command, PLACE_TOLD), "passed over unread").toBe(
			false,
		);
	});

	it("leaves every other machine alone", () => {
		const other = { ...inTree, machine: "skiff" };
		expect(heavyBuildRefusal("tex build //a:b", other)).toBeUndefined();
		expect(heavyBuildRefusal("nix build .#x", other)).toBeUndefined();
	});

	it("leaves a machine told no machine of the person's own alone", () => {
		const untold = { ...PLACE_TOLD, home, cwd: inTree.cwd, machine: "tern" };
		expect(heavyBuildRefusal("tex build //a:b", untold)).toBeUndefined();
		expect(heavyBuildRefusal("nix build .#x", untold)).toBeUndefined();
	});

	it("quotes what it refuses, cut short when long", () => {
		const long = `tex build //${"a".repeat(300)}:b`;
		const reason = heavyBuildRefusal(long, inSrc) ?? "";
		expect(reason.startsWith("`tex build //aaa"), reason).toBe(true);
		expect(reason).toContain("...` is a heavy build");
	});

	it("says which tool builds", () => {
		expect(heavyBuildOf("tex build //a:b", inSrc)).toEqual({
			run: "tex build //a:b",
			by: "builder",
			builder: PLACE_TOLD.heavyBuilders[0],
		});
		expect(heavyBuildOf("nix build .#x", inTree)?.by).toBe("nix");
	});
});
