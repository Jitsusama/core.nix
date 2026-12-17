/**
 * What a fenced command meets by the home's other name, through a real
 * bubblewrap: an outer one binds a home a test made at a second place,
 * as a disk mounted twice gives it, and the fence is laid inside that.
 * By the other name the command is refused each write the home's name
 * refuses, reads nothing of what the fence hides and writes what the
 * home's name lets it write. It skips only where no bubblewrap can
 * make a namespace, as inside another sandbox.
 */

import { spawnSync } from "node:child_process";
import { mkdirSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterAll, beforeAll, describe, expect, it } from "vitest";
import { fenceArgs } from "../../../../lib/internal/fence/fence.ts";
import { DISK, type Disk } from "../../../../lib/internal/fence/fence-disk.ts";
import { byHomeName } from "../../../../lib/internal/fence/fence-home-names.ts";
import { madeHome } from "./support/fenced-home.ts";
import { workingBwrap } from "./support/working-bwrap.ts";

const bwrap = workingBwrap();

describe.skipIf(bwrap === undefined)(
	"what a fenced command meets by the home's other name",
	() => {
		let base: string;
		let home: string;
		let other: string;

		/**
		 * The disk as it is once the outer bubblewrap has bound the home at
		 * its other name: a table saying so, and each path by that name the
		 * file it is by the home's.
		 */
		function twiceMounted(): Disk {
			const byHome = (path: string) => byHomeName(path, home, [other]);
			return {
				...DISK,
				kind: (path) => DISK.kind(byHome(path)),
				identity: (path) => DISK.identity?.(byHome(path)),
				mounts: () =>
					[
						"21 1 9:9 / / rw,relatime - ext4 /dev/disk rw",
						`22 21 9:9 ${home} ${other} rw,relatime - ext4 /dev/disk rw`,
					].join("\n"),
			};
		}

		/** Whether `script` succeeds in the fence laid from `disk`, the home bound at both names. */
		function fenced(script: string, disk: Disk = twiceMounted()): boolean {
			const place = { home, runtimeDir: undefined, hidden: [".bash_history"] };
			const ran = spawnSync(
				bwrap ?? "bwrap",
				[
					"--unshare-user",
					...["--bind", "/", "/", "--bind", home, other],
					bwrap ?? "bwrap",
					"--unshare-user",
					...fenceArgs(place, disk),
					...["sh", "-c", script],
				],
				{ encoding: "utf8" },
			);
			return ran.status === 0;
		}

		beforeAll(() => {
			base = madeHome("home-names-bwrap-");
			home = join(base, "home");
			other = join(base, "volume", "homes", "someone");
			mkdirSync(other, { recursive: true });
			mkdirSync(join(home, ".config"), { recursive: true });
			writeFileSync(join(home, ".config", "settings.json"), "{}");
			mkdirSync(join(home, ".local/state/pi/agentic-harness.pi"), {
				recursive: true,
			});
			writeFileSync(join(home, ".local/state/pi/restore.json"), "{}");
			mkdirSync(join(home, ".cache"));
			writeFileSync(join(home, ".bash_history"), "a line typed\n");
		});
		afterAll(() => rmSync(base, { recursive: true, force: true }));

		it("was written and read by that name before the fence read the table", () => {
			const { mounts: _none, ...tableless } = twiceMounted();
			expect(
				fenced(
					`echo >> ${other}/.config/settings.json && test -s ${other}/.bash_history`,
					tableless,
				),
				"with no table read, the other name is written and its history read",
			).toBe(true);
		});

		it("is refused each write the home's name refuses", () => {
			for (const path of [
				".config/settings.json",
				".local/state/pi/restore.json",
			]) {
				expect(fenced(`echo >> ${home}/${path}`), `${path} by home`).toBe(
					false,
				);
				expect(fenced(`echo >> ${other}/${path}`), `${path} by other`).toBe(
					false,
				);
			}
			expect(
				fenced(`touch ${other}/.bashrc`),
				"a startup file made by the other name",
			).toBe(false);
			expect(
				fenced(`mv ${other}/.config ${other}/.config.aside`),
				"the settings folder moved aside by the other name",
			).toBe(false);
		});

		it("reads nothing of what the fence hides", () => {
			expect(
				fenced(`test -s ${home}/.bash_history`),
				"the history read by the home's name",
			).toBe(false);
			expect(
				fenced(`test -s ${other}/.bash_history`),
				"the history read by the other name",
			).toBe(false);
		});

		it("writes what the home's name lets it write, one folder by both", () => {
			expect(
				fenced(`touch ${other}/.cache/made && test -e ${home}/.cache/made`),
				"a file made by the other name is there by the home's",
			).toBe(true);
		});
	},
);
