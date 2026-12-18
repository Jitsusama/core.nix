/**
 * Where each realm's node is asked and the realm its reader is told:
 * a caller whose environment names no realm and no runtime folder, as
 * a sweep the machine's timer runs, still asks the worker sockets the
 * machine laid and tells the reader each one's realm.
 */
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	realmAt,
	realmSaid,
	socketsToAsk,
} from "../../../lib/mesh/nodes-asked.ts";

let root: string;

beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "nodes-asked-"));
});

afterEach(() => {
	rmSync(root, { recursive: true, force: true });
});

/** A file standing in for a socket: only its standing there is read. */
function standing(path: string): string {
	mkdirSync(dirname(path), { recursive: true });
	writeFileSync(path, "");
	return path;
}

describe("the socket each realm's node is asked at", () => {
	it("asks at the worker socket the machine lays for a realm", () => {
		const laid = join(root, "laid");
		const worker = standing(join(laid, "home-worker.sock"));
		const own = standing(join(root, "runtime", "home.sock"));

		expect(socketsToAsk([own], laid)).toEqual([worker]);
	});

	it("asks at the node's own socket where the machine lays no worker socket", () => {
		const own = standing(join(root, "runtime", "home.sock"));

		expect(socketsToAsk([own], join(root, "never-made"))).toEqual([own]);
	});

	it("asks each realm at its own, and none for a realm with neither", () => {
		const laid = join(root, "laid");
		const worker = standing(join(laid, "work-worker.sock"));
		const home = standing(join(root, "runtime", "home.sock"));

		expect(
			socketsToAsk(
				[
					home,
					join(root, "runtime", "work.sock"),
					join(root, "runtime", "gone.sock"),
				],
				laid,
			),
		).toEqual([home, worker]);
	});

	it("asks each worker socket the machine laid where no realm's socket is named", () => {
		const laid = join(root, "laid");
		const work = standing(join(laid, "work-worker.sock"));
		const home = standing(join(laid, "home-worker.sock"));

		expect(socketsToAsk([], laid)).toEqual([home, work]);
	});

	it("asks a laid worker socket of a realm the environment's folder doesn't list, after those it does", () => {
		const laid = join(root, "laid");
		const work = standing(join(laid, "work-worker.sock"));
		const home = standing(join(laid, "home-worker.sock"));

		expect(socketsToAsk([join(root, "runtime", "work.sock")], laid)).toEqual([
			work,
			home,
		]);
	});

	it("asks nothing in the folder that isn't a realm's worker socket by its name", () => {
		const laid = join(root, "laid");
		standing(join(laid, "work.bearing"));
		standing(join(laid, "work.sock"));
		standing(join(laid, "Odd Name-worker.sock"));
		standing(join(laid, "-worker.sock"));

		expect(socketsToAsk([], laid)).toEqual([]);
	});

	it("asks none where the folder was never made and no socket is named", () => {
		expect(socketsToAsk([], join(root, "never-made"))).toEqual([]);
	});
});

describe("the realm of the node asked at a socket", () => {
	it("reads a worker socket in the machine's folder as its realm's", () => {
		expect(realmAt("/run/laid/work-worker.sock", "/run/laid")).toBe("work");
	});

	it("reads a node's own socket as its realm's name whole", () => {
		expect(realmAt("/run/user/1/mycelium/night-worker.sock", "/run/laid")).toBe(
			"night-worker",
		);
	});
});

describe("the realm a reader is told as its ask opens", () => {
	it("tells the socket's realm, as one word, where the environment names none", () => {
		expect(realmSaid({}, "/run/laid/work-worker.sock", "/run/laid")).toEqual([
			"--realm=work",
		]);
	});

	it("tells it where the environment's realm is empty", () => {
		expect(
			realmSaid(
				{ MYCELIUM_REALM: " " },
				"/run/user/1/mycelium/home.sock",
				"/run/laid",
			),
		).toEqual(["--realm=home"]);
	});

	it("tells none where the environment names a realm, which the reader reads", () => {
		expect(
			realmSaid(
				{ MYCELIUM_REALM: "home" },
				"/run/laid/work-worker.sock",
				"/run/laid",
			),
		).toEqual([]);
	});

	it("tells none where the socket's name is no realm's", () => {
		expect(realmSaid({}, "/run/elsewhere/A Node.sock", "/run/laid")).toEqual(
			[],
		);
	});
});
