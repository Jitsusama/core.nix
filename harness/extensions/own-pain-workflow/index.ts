/**
 * Own Pain Workflow Extension
 *
 * Every session reads its own finished calls for a pain, a call
 * refused or a tool that failed, and keeps each as a line in one file
 * for the machine. The session whose call makes a pain sore, the same
 * one met five times in a day on the machine, is told once and puts it
 * to the network as a need, so a cell takes up the cause; no cell
 * watches for it and no person says so.
 *
 * It registers no tool and no command, adds nothing to any prompt,
 * writes no session entry and calls no model. It listens to pi's
 * events, and sends one message, to its own session, each time that
 * session's call makes a pain sore. Where the session answers that
 * the pain was its own doing, by an echo, it adds one line under that
 * echo's answer. A day with nothing sore costs no token.
 */

import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { registerOwnPain } from "./reading.ts";

export default function ownPainWorkflow(pi: ExtensionAPI) {
	registerOwnPain(pi);
}
