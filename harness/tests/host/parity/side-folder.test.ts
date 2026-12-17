/**
 * The folder each side of a parity recording works under. pi counts a
 * session's system prompt by its characters, and the prompt names the
 * folder the session works in, so a side whose folder is longer counts
 * more. On 16 December 2026 a change that lengthened the prompt put
 * plain pi's count at 16,049 tokens and the host's, four characters of
 * folder longer, at 16,050: the compaction note rounds that to the
 * hundred, so the two sides sent the provider unlike notes and the
 * compaction scenario failed on a host that differed in nothing.
 */
import { expect, it } from "vitest";
import { sideFolder } from "./record.ts";

it("records both sides under folders of one length, so nothing a side counts differs", () => {
	expect(sideFolder("pi")).toHaveLength(sideFolder("hosted").length);
});

it("records each side under a folder of its own, opening with its name", () => {
	expect(sideFolder("pi")).not.toBe(sideFolder("hosted"));
	expect(sideFolder("pi")).toMatch(/^pi/);
	expect(sideFolder("hosted")).toMatch(/^hosted/);
});
