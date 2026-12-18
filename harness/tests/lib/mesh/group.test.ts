/**
 * Groups: how they are written, and who hears them.
 */
import { describe, expect, it } from "vitest";
import {
	ALL,
	groupNamed,
	groupsNamed,
	hears,
	isJoinable,
	MOST_GROUP_CHARS,
	needNamed,
	orchestratorLeftOut,
	personLeftOut,
	personNamed,
	saidGroup,
	saidGroups,
} from "../../../lib/mesh/group.ts";

describe("the person in `to`", () => {
	it("is read as the address of the person's steward", () => {
		expect(personNamed("person, #harness", "WCJQSG")).toEqual({
			to: "WCJQSG, #harness",
			missing: false,
		});
		expect(personNamed("Person", "WCJQSG").to).toBe("WCJQSG");
	});

	// Until 16 December it then read as `orchestrator`, the cell above.
	it("is left out, and said, where no steward is set", () => {
		expect(personNamed("person, 85PKB2", undefined)).toEqual({
			to: "85PKB2",
			missing: true,
		});
		expect(personNamed("Person", undefined)).toEqual({
			to: "",
			missing: true,
		});
	});

	// As with `need`: a group called #person, and a quest whose address
	// is PERSON, are still reached as themselves.
	it("is only the bare word, leaving a group or address of that name", () => {
		for (const steward of ["WCJQSG", undefined]) {
			expect(personNamed("#person, @PERSON", steward)).toEqual({
				to: "#person, @PERSON",
				missing: false,
			});
		}
	});

	it("is left out for the steward itself, which says it in its reply", () => {
		expect(
			[personLeftOut("person, #harness"), personLeftOut("Person")],
			"the rest, then nothing",
		).toEqual(["#harness", undefined]);
	});

	// An empty `to` routes by rule or back to the asker, and one spaced
	// its own way must not read as having lost the word.
	it("leaves a `to` that never names it as written", () => {
		expect([personLeftOut(""), personLeftOut("#harness,#ops ")]).toEqual([
			"",
			"#harness,#ops ",
		]);
	});

	it("names the steward once, though it was also named by address", () => {
		expect(personNamed("WCJQSG, person", "WCJQSG").to).toBe("WCJQSG");
	});

	it("leaves a `to` that does not name it as written", () => {
		expect(personNamed("#harness,85PKB2", "WCJQSG")).toEqual({
			to: "#harness,85PKB2",
			missing: false,
		});
	});
});

describe("a need in `to`", () => {
	it("is taken out, and said, as the bare word in any case", () => {
		expect(needNamed("need, #harness")).toEqual({
			to: "#harness",
			asked: true,
		});
		expect(needNamed(" Need ")).toEqual({ to: "", asked: true });
	});

	it("leaves a group called #need reachable, and a `to` that does not name it as written", () => {
		expect(needNamed("#need")).toEqual({ to: "#need", asked: false });
		expect(needNamed("#needs, 85PKB2")).toEqual({
			to: "#needs, 85PKB2",
			asked: false,
		});
	});
});

// Until 16 December the word was read as the address of the session a
// mark on a quest above the sender's named. It names nobody now.
describe("the word `orchestrator` in `to`", () => {
	it("is left out, and said, however it is written", () => {
		expect(orchestratorLeftOut("orchestrator, #harness")).toEqual({
			to: "#harness",
			named: true,
		});
		expect(orchestratorLeftOut("@Orchestrator")).toEqual({
			to: "",
			named: true,
		});
		expect(orchestratorLeftOut("85PKB2, #orchestrator")).toEqual({
			to: "85PKB2",
			named: true,
		});
	});

	it("leaves a `to` that does not name it as written", () => {
		expect(orchestratorLeftOut("#harness,85PKB2 ")).toEqual({
			to: "#harness,85PKB2 ",
			named: false,
		});
	});
});

describe("a group's name", () => {
	it("is made canonical however it is typed", () => {
		expect(groupNamed("#Harness")).toBe("#harness");
		expect(groupNamed(" #osprey/power ")).toBe("#osprey/power");
		expect(groupNamed("p9r1ki")).toBe("@P9R1KI");
		expect(groupNamed("@P9R1KI")).toBe("@P9R1KI");
	});

	it("is the machine's for #machine, all, #all and #global", () => {
		expect(groupNamed("#machine")).toBe(ALL);
		expect(groupNamed("machine")).toBe(ALL);
		expect(groupNamed("all")).toBe(ALL);
		expect(groupNamed("#all")).toBe(ALL);
		expect(groupNamed("#global")).toBe(ALL);
	});

	// The groups of a hypha's work are kept as `#quest/<tag>` in what is
	// written, so a session that names one by the word hypha reaches
	// the members it has, and joins no empty group of that name.
	it("is a hypha's group as it is kept, where it is typed with the word hypha", () => {
		expect(
			[
				groupNamed("#hypha/5gv2ah"),
				groupNamed(" #Hypha/WCJQSG/5gv2ah "),
				groupNamed("#quest/5gv2ah"),
			],
			"the said word, however it is cased, and the kept one as it was",
		).toEqual(["#quest/5gv2ah", "#quest/wcjqsg/5gv2ah", "#quest/5gv2ah"]);
		expect(
			[groupNamed("#hypha"), groupNamed("#hyphae/5gv2ah")],
			"a group that only begins with the word is itself",
		).toEqual(["#hypha", "#hyphae/5gv2ah"]);
		expect(groupsNamed("#hypha/5gv2ah, #quest/5gv2ah")).toEqual([
			"#quest/5gv2ah",
		]);
	});

	// What a session reads is what it then types, so a hypha's group is
	// said by the word the door reads back, and no other group changes.
	it("is said with the word hypha where it is a hypha's, and reads back as it is kept", () => {
		expect(
			[saidGroup("#quest/5gv2ah"), saidGroup("#quest/wcjqsg/5gv2ah")],
			"a hypha's group and one under it",
		).toEqual(["#hypha/5gv2ah", "#hypha/wcjqsg/5gv2ah"]);
		expect(
			[
				saidGroup("#quest"),
				saidGroup("#quests/5gv2ah"),
				saidGroup("#repo/quest/x"),
				saidGroup("@5GV2AH"),
				saidGroup(ALL),
			],
			"a group that is no hypha's is said as it is kept",
		).toEqual(["#quest", "#quests/5gv2ah", "#repo/quest/x", "@5GV2AH", ALL]);
		expect(saidGroups(["#quest/5gv2ah", "#harness", "@P9R1KI"])).toBe(
			"#hypha/5gv2ah, #harness, @P9R1KI",
		);
		expect(groupNamed(saidGroup("#quest/wcjqsg/5gv2ah"))).toBe(
			"#quest/wcjqsg/5gv2ah",
		);
	});

	it("is nothing for what cannot be one", () => {
		expect(groupNamed("#two words")).toBeUndefined();
		expect(groupNamed("#osprey//power")).toBeUndefined();
		expect(groupNamed("#")).toBeUndefined();
		expect(groupNamed("two words")).toBeUndefined();
	});

	it("is read from a list as typed, keeping what is not one as written", () => {
		expect(groupsNamed("#Harness, #global, all, p9r1ki,, #a b")).toEqual([
			"#harness",
			ALL,
			"@P9R1KI",
			"#a b",
		]);
	});
});

describe("who hears a group", () => {
	it("is whoever is in it or in one of its parts", () => {
		expect(
			hears(["#osprey/power"], "#osprey"),
			"a member of #osprey/power hears #osprey",
		).toBe(true);
		expect(
			hears(["#osprey/power"], "#osprey/power"),
			"a member of #osprey/power hears it",
		).toBe(true);
		expect(
			hears(["#osprey"], "#osprey/power"),
			"a member of #osprey does not hear #osprey/power",
		).toBe(false);
		// A prefix that is not a parent is not one.
		expect(
			hears(["#ospreyprime"], "#osprey"),
			"a member of #ospreyprime does not hear #osprey",
		).toBe(false);
	});

	it("is everyone, for the machine's", () => {
		expect(hears([], ALL), "a peer in no group hears the machine's").toBe(true);
	});
});

describe("joining", () => {
	it("is for named groups and other peers' home groups, not the machine's", () => {
		expect(isJoinable("#harness"), "#harness is joinable").toBe(true);
		expect(isJoinable("@P9R1KI"), "@P9R1KI is joinable").toBe(true);
		expect(isJoinable(ALL), "the machine's group is not joinable").toBe(false);
	});

	it("is for no group longer than a presence may name", () => {
		const longest = `#${"a".repeat(MOST_GROUP_CHARS - 1)}`;

		expect(
			isJoinable(longest),
			"the longest name a presence may hold is joinable",
		).toBe(true);
		expect(
			isJoinable(`${longest}a`),
			"a name past the longest is not joinable",
		).toBe(false);
	});
});
