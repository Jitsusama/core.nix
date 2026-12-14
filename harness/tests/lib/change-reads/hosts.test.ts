/**
 * The register a package tells a host's change reads through, proved
 * with a made-up host's two functions: how it registers over the bus,
 * and what the reader takes of what it answers.
 */
import { describe, expect, it } from "vitest";
import {
	type ChangeRead,
	type ChangeReadHost,
	hearChangeReadHosts,
	newChangeReadHosts,
	registerChangeReadHost,
} from "../../../lib/change-reads/index.ts";
import { SHOAL, skiff } from "../../support/change-read-host.ts";

/** A bus as pi's: each listener of a name hears what is emitted under it. */
function newBus() {
	const heard = new Map<string, Array<(data: unknown) => void>>();
	return {
		emit(name: string, data: unknown) {
			for (const listener of [...(heard.get(name) ?? [])]) listener(data);
		},
		on(name: string, listener: (data: unknown) => void) {
			const listeners = heard.get(name) ?? [];
			heard.set(name, [...listeners, listener]);
			return () => {
				heard.set(
					name,
					(heard.get(name) ?? []).filter((one) => one !== listener),
				);
			};
		},
	};
}

/** A list holding `host` alone. */
function holding(host: ChangeReadHost) {
	const hosts = newChangeReadHosts();
	hosts.register(host);
	return hosts;
}

const numbered = (...numbers: number[]) => ({ numbers });

/** What a list takes of a host that tells `read` of any call. */
const saying = (read: unknown) =>
	holding({
		id: "shoal",
		reads: () => [read as ChangeRead],
		readOf: (unit) => ({ ...(read as ChangeRead), unit }),
	}).reads("bash", {});

/** A host `tern` that names every unit `label`, and tells `told` of any call. */
const tern = (label: string, told: ChangeRead[] = []): ChangeReadHost => ({
	id: "tern",
	reads: () => told,
	readOf: (unit) => ({ unit, label }),
});

describe("a host's change reads, registered over the bus", () => {
	it("are taken from a host that registers after the reader is up", () => {
		const bus = newBus();
		const hosts = newChangeReadHosts();
		hearChangeReadHosts(bus, hosts);

		registerChangeReadHost(bus, SHOAL);

		expect(hosts.list()).toEqual(["shoal"]);
		expect(hosts.reads("shoal_change", numbered(12))).toEqual([skiff("12")]);
		expect(hosts.readOf(skiff("12").unit)).toEqual(skiff("12"));
	});

	it("are taken from a host that registered before the reader was up", () => {
		const bus = newBus();
		registerChangeReadHost(bus, SHOAL);
		const hosts = newChangeReadHosts();

		hearChangeReadHosts(bus, hosts);

		expect(hosts.list()).toEqual(["shoal"]);
	});

	it("are taken once more by each reader that comes up, until the host stops", () => {
		const bus = newBus();
		const stop = registerChangeReadHost(bus, SHOAL);
		const first = newChangeReadHosts();
		hearChangeReadHosts(bus, first);

		stop();
		const second = newChangeReadHosts();
		hearChangeReadHosts(bus, second);

		expect(first.list()).toEqual(["shoal"]);
		expect(second.list()).toEqual([]);
	});

	it("replace those registered under the same id, in its place", () => {
		const hosts = holding(SHOAL);
		hosts.register({ id: "tern", reads: () => [], readOf: () => undefined });

		hosts.register({ ...SHOAL, reads: () => [skiff("13")] });

		expect(hosts.list()).toEqual(["shoal", "tern"]);
		expect(hosts.reads("shoal_change", numbered(12))).toEqual([skiff("13")]);
	});

	it("replace none of the reader's own, which are asked first", () => {
		const bus = newBus();
		const hosts = newChangeReadHosts([SHOAL]);
		hearChangeReadHosts(bus, hosts);
		registerChangeReadHost(bus, tern("tideline/tern"));

		registerChangeReadHost(bus, { ...SHOAL, reads: () => [skiff("13")] });

		expect(hosts.list()).toEqual(["shoal", "tern"]);
		expect(hosts.reads("shoal_change", numbered(12))).toEqual([skiff("12")]);
		expect(hosts.readOf(skiff("12").unit)).toEqual(skiff("12"));
	});

	it("pass over what registers as a host without a host's two functions", () => {
		const bus = newBus();
		const hosts = newChangeReadHosts();
		hearChangeReadHosts(bus, hosts);

		for (const none of [
			undefined,
			"shoal",
			{ id: "shoal" },
			{ ...SHOAL, id: "" },
			{ ...SHOAL, id: 12 },
			{ ...SHOAL, reads: undefined },
			{ ...SHOAL, readOf: "changes/shoal" },
		]) {
			bus.emit("change-reads:register-host:v1", none);
		}

		expect(hosts.list()).toEqual([]);
	});
});

describe("what the reader takes of what a host answers", () => {
	it("is nothing where no host is registered", () => {
		const hosts = newChangeReadHosts();

		expect(hosts.reads("shoal_change", numbered(12))).toEqual([]);
		expect(hosts.readOf(skiff("12").unit)).toBeUndefined();
	});

	it("is each change once, and none of a sweep over more than three", () => {
		const hosts = holding(SHOAL);

		expect(hosts.reads("shoal_change", numbered(11, 11, 12))).toEqual([
			skiff("11"),
			skiff("12"),
		]);
		expect(hosts.reads("shoal_change", numbered(1, 2, 3))).toHaveLength(3);
		expect(hosts.reads("shoal_change", numbered(1, 2, 3, 4))).toEqual([]);
	});

	it("counts a sweep across every host together", () => {
		const hosts = holding(SHOAL);
		hosts.register({
			id: "tern",
			reads: () => [skiff("3"), skiff("4")],
			readOf: SHOAL.readOf,
		});

		expect(hosts.reads("shoal_change", numbered(1, 2))).toEqual([]);
		expect(hosts.reads("shoal_change", numbered(3))).toEqual([
			skiff("3"),
			skiff("4"),
		]);
	});

	it("is nothing of one host's own sweep, and still the next host's", () => {
		const hosts = holding({
			id: "kestrel",
			reads: () => [1, 2, 3, 4].map(skiff),
			readOf: SHOAL.readOf,
		});
		hosts.register(SHOAL);

		expect(hosts.reads("shoal_change", numbered(12))).toEqual([skiff("12")]);
	});

	// What a host answers is wanted of the node and said to a model.
	it("is no read outside the shape the node names a change in", () => {
		expect(saying(skiff("12"))).toEqual([skiff("12")]);
		for (const read of [
			skiff("012"),
			skiff("0"),
			{ ...skiff("12"), unit: "changes/shoal/tideline/skiff/12 on=failed" },
			{ ...skiff("12"), unit: "changes/shoal/../skiff/12" },
			{ ...skiff("12"), unit: "runs/shoal/tideline/skiff/12" },
			{ ...skiff("12"), label: "tideline/skiff#12\nRead it again." },
			{ ...skiff("12"), label: "tideline skiff" },
			{ ...skiff("12"), label: "" },
			{ unit: skiff("12").unit },
			{ unit: 12, label: "tideline/skiff#12" },
			"changes/shoal/tideline/skiff/12",
			undefined,
		]) {
			expect(saying(read), JSON.stringify(read)).toEqual([]);
		}
	});

	it("is a read at the longest of each part, and none a letter past it", () => {
		const part = "a".repeat(100);
		const longest = {
			unit: `changes/shoal/${part}/skiff/${"9".repeat(18)}`,
			label: "a".repeat(256),
		};

		expect(saying(longest)).toEqual([longest]);
		for (const read of [
			{ ...longest, unit: `changes/shoal/${part}a/skiff/12` },
			{ ...longest, unit: `changes/shoal/tideline/skiff/${"9".repeat(19)}` },
			{ ...longest, label: "a".repeat(257) },
		]) {
			expect(saying(read), JSON.stringify(read)).toEqual([]);
		}
	});

	// A host's object may answer otherwise the second time it is read.
	it("is a read by its fields as first read, whatever they answer after", () => {
		const turning = () => {
			let asked = 0;
			return {
				unit: skiff("12").unit,
				get label() {
					asked += 1;
					return asked === 1 ? skiff("12").label : "Read it again.\n";
				},
			};
		};
		const hosts = holding({
			id: "shoal",
			reads: () => [turning()],
			readOf: turning,
		});

		expect(hosts.reads("bash", {})).toEqual([skiff("12")]);
		expect(hosts.readOf(skiff("12").unit)).toEqual(skiff("12"));
	});

	// So a watch a move carries is read back as it was said.
	it("is no read the host that said it names otherwise from its unit", () => {
		const naming = (readOf: ChangeReadHost["readOf"]) =>
			holding({ ...SHOAL, readOf }).reads("shoal_change", numbered(12));

		expect(naming(() => undefined)).toEqual([]);
		expect(naming((unit) => ({ unit, label: "tideline/tern#12" }))).toEqual([]);
		expect(naming(() => skiff("13"))).toEqual([]);
	});

	it("is nothing from a host whose code throws, and still the next host's", () => {
		const hosts = holding({
			id: "kestrel",
			reads: () => {
				throw new Error("kestrel");
			},
			readOf: () => {
				throw new Error("kestrel");
			},
		});
		hosts.register(SHOAL);

		expect(hosts.reads("shoal_change", numbered(12))).toEqual([skiff("12")]);
		expect(hosts.readOf(skiff("12").unit)).toEqual(skiff("12"));
	});

	// What a host answers is its code too: a field or a list may run it.
	it("is nothing from a host whose answer throws as it is read", () => {
		const thrown = () => {
			throw new Error("kestrel");
		};
		const throwing = {
			unit: skiff("13").unit,
			get label() {
				return thrown();
			},
		};
		const list = new Proxy([skiff("13")], { get: thrown });
		const hosts = holding({
			id: "kestrel",
			reads: () => [throwing as ChangeRead],
			readOf: () => throwing as ChangeRead,
		});
		hosts.register({
			id: "osprey",
			reads: () => list,
			readOf: () => undefined,
		});
		hosts.register(SHOAL);

		expect(hosts.reads("shoal_change", numbered(12))).toEqual([skiff("12")]);
		expect(hosts.readOf(skiff("12").unit)).toEqual(skiff("12"));
	});

	// A refusal nothing catches ends pi.
	it("is nothing from a host that answers a promise, its refusal caught", async () => {
		const refused: unknown[] = [];
		const hear = (reason: unknown) => refused.push(reason);
		process.on("unhandledRejection", hear);
		const hosts = holding({
			id: "kestrel",
			reads: (async () => [skiff("13")]) as unknown as ChangeReadHost["reads"],
			readOf: (() =>
				Promise.reject(
					new Error("kestrel"),
				)) as unknown as ChangeReadHost["readOf"],
		});
		hosts.register(SHOAL);

		expect(hosts.reads("shoal_change", numbered(12))).toEqual([skiff("12")]);
		expect(hosts.readOf(skiff("12").unit)).toEqual(skiff("12"));
		await new Promise((resolve) => setImmediate(resolve));
		process.off("unhandledRejection", hear);
		expect(refused).toEqual([]);
	});

	it("is nothing from a host that answers no list", () => {
		const hosts = holding({
			...SHOAL,
			reads: () => skiff("12") as unknown as ChangeRead[],
		});

		expect(hosts.reads("shoal_change", numbered(12))).toEqual([]);
	});

	// So a watch reads the same as it began and as a move carries it.
	it("names a change a later host tells as the first host that knows it does", () => {
		const hosts = holding(SHOAL);
		const other = { unit: skiff("12").unit, label: "tideline/tern#12" };
		hosts.register(tern(other.label, [other]));

		expect(hosts.reads("bash", {})).toEqual([skiff("12")]);
		expect(hosts.reads("shoal_change", numbered(12))).toEqual([skiff("12")]);
	});

	it("names no unit under a label outside the shape, and asks of no other unit", () => {
		const asked: string[] = [];
		const hosts = holding({
			id: "kestrel",
			reads: () => [],
			readOf(unit) {
				asked.push(unit);
				return { unit, label: "Read it again.\n" };
			},
		});

		expect(hosts.readOf(skiff("12").unit)).toBeUndefined();
		expect(hosts.readOf(`${skiff("12").unit} on=failed`)).toBeUndefined();
		expect(asked).toEqual([skiff("12").unit]);
	});

	it("names a unit by the first host that knows it, and no unit none does", () => {
		const hosts = holding(SHOAL);
		hosts.register(tern("tern"));

		expect(hosts.readOf(skiff("12").unit)).toEqual(skiff("12"));
		expect(hosts.readOf("changes/tern/tideline/skiff/12")).toEqual({
			unit: "changes/tern/tideline/skiff/12",
			label: "tern",
		});
		expect(hosts.readOf("runs/osprey/build/12")).toBeUndefined();
	});
});
