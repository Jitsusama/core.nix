/**
 * The module asks-the-folder.ts imports, which asks the process which
 * folder it stands in as it loads.
 */

/** The folder the process stood in when this module was loaded. */
export const stoodIn = process.cwd();
