# look-whole, which copies the whole file a look from another machine names
# out of its quest's folder here, through no link and held to the sum the
# look named; look-whole.sh says how, and how it ends.
{
  writeShellApplication,
  coreutils,
}:
writeShellApplication {
  name = "look-whole";
  runtimeInputs = [ coreutils ];
  text = builtins.readFile ./look-whole.sh;
}
