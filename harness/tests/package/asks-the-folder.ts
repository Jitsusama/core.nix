/**
 * A module that asks the process which folder it stands in as it
 * loads, which no module of the package may: every-extension.ts loads
 * it beside the extensions, so its count of such asks is seen to count
 * one.
 */

/** The folder the process stood in when this module was loaded. */
export const stoodIn = process.cwd();
