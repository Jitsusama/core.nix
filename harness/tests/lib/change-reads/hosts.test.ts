/**
 * The register a package tells a host's change reads through, proved
 * with a made-up host's two functions: how it registers over the bus,
 * and what the reader takes of what it answers.
 */
import { describe, expect, it } from "vitest";
import {
	CHANGE_READS_READY,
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
		bus.emit(CHANGE_READS_READY, undefined);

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

	it("pass over what registers as a host without a host's two functions", () => {
		const bus = newBus();
		const hosts = newChangeReadHosts();
		hearChangeReadHosts(bus, hosts);

		for (const none of [
			undefined,
			"shoal",
			{ id: "shoal" },
			{ ...SHOAL, id: "" },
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

	// What a host answers is wanted of the node and said to a model.
	it("is no read outside the shape the node names a change in", () => {
		const saying = (read: unknown) =>
			holding({
				id: "shoal",
				reads: () => [read as ChangeRead],
				readOf: (unit) => ({ ...(read as ChangeRead), unit }),
			}).reads("bash", {});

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

	it("is nothing from a host that answers no list", () => {
		const hosts = holding({
			...SHOAL,
			reads: () => skiff("12") as unknown as ChangeRead[],
		});

		expect(hosts.reads("shoal_change", numbered(12))).toEqual([]);
	});

	it("names a unit by the first host that knows it, and no unit none does", () => {
		const hosts = holding(SHOAL);
		hosts.register({
			id: "tern",
			reads: () => [],
			readOf: (unit) => ({ unit, label: "tern" }),
		});

		expect(hosts.readOf(skiff("12").unit)).toEqual(skiff("12"));
		expect(hosts.readOf("changes/tern/tideline/skiff/12")).toEqual({
			unit: "changes/tern/tideline/skiff/12",
			label: "tern",
		});
		expect(hosts.readOf("runs/osprey/build/12")).toBeUndefined();
	});
});
