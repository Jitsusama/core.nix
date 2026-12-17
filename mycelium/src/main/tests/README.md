# The Command's Cases Kept Apart

The cases of `../../main.rs`, the command, that stand in files of
their own. The command's `mod tests` names this folder as where its
modules' files are read from, so a module of those cases is a file
here under its own module's name. The `path` line that says so
stands above the `cfg(test)` line, which stays straight over
`mod tests`: the red-first script finds the command's cases by that
pair of lines.

Each file is named for what its cases share and says what it holds
in its own opening comment. This note lists no file and no case,
so a new one adds no line here.
