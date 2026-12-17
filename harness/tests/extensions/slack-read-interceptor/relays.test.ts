/**
 * A Slack read is told whichever gateway serves it: a helper is known
 * by how pi's MCP surface names one, and a served tool by the shape of
 * pi's MCP name, so no gateway's own name is needed to tell one.
 */
import { describe, expect, it } from "vitest";
import { slackReads } from "../../../extensions/slack-read-interceptor/reads.ts";

const TIME = "1744741123.450239";
const THREAD = {
	unit: `slack/acme/channels/C0123ABCD/${TIME}`,
	label: `the Slack thread ${TIME} in C0123ABCD`,
	thread: true,
};
const args = { channel_id: "C0123ABCD", message_ts: TIME };

/** The units a call reads in the workspace `acme`. */
const read = (tool: string, input: unknown) => slackReads(tool, input, "acme");

/** What a helper called `runner` reads when it runs `tool`. */
const run = (runner: string, tool = "slack_read_thread") =>
	read(runner, { tool_name: tool, arguments: args });

describe("a Slack read through a gateway under any name", () => {
	it.each([
		"relay_server_run_tool",
		"relay_server_run_read_tool",
		"tide_run_tool",
		"mcp__relay_server__relay_server_run_read_tool",
		"mcp__tide__run_tool",
		"mcp__holm-two__run_read_tool",
		"mcp__holm.two__holm_run_tool",
	])("is told when its helper is `%s`", (runner) => {
		expect(run(runner)).toEqual([THREAD]);
	});

	it.each([
		"mcp__relay_server__slack_read_thread",
		"mcp__tide__slack_read_thread",
		"mcp__holm-two__slack_read_thread",
	])("is told when the read goes by pi's MCP name as `%s`", (tool) => {
		expect(read(tool, args)).toEqual([THREAD]);
		expect(run("run_tool", tool)).toEqual([THREAD]);
	});

	it.each([
		// A tool that only holds a helper's name runs nothing by name.
		"run_tool_later",
		"rerun_tool",
		"run_toolbox",
		"relay_server_run",
	])("passes over `%s`, which is no helper", (runner) => {
		expect(run(runner)).toEqual([]);
	});

	it.each([
		"mcp__slack_read_thread",
		"mcp____slack_read_thread",
		"mcp__tide__more__slack_read_thread",
		"tide__slack_read_thread",
		"tide_slack_read_thread",
	])("passes over `%s`, which is no read by pi's MCP name", (tool) => {
		expect(read(tool, args)).toEqual([]);
	});
});
