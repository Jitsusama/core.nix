# The names of core's checks and options that say a name docs/glossary.md
# replaces and stay, for now or for good, given to
# tests/repository/names.nix. A kept name no longer found fails, so a rename
# takes its entry off here.
{
  # Names whose word means something the glossary doesn't replace, often a
  # program's own word for its own thing.
  otherSenses = {
    a-mac-refuses-another-accounts-pi-hosts = "a pi host is the harness's process holding many pi conversations, not a machine";
    a-quiet-file-says-nothing = "quiet is FileView printing no errors, not Do not disturb";
    backlight-passes-clippy = "the backlight program sets a screen's brightness";
    bluetooth-keeps-its-power-limits = "the limits are a radio's SAR table, not an allowance";
    chrome-recent-sites-reads-a-history-mid-write = "Chrome's History database, by its name";
    clipboard-history-passes-clippy = "the clipboard-history program, by its name";
    "jitsusama.backlight" = "the backlight program's options, for a screen's brightness";
    "jitsusama.kernel.cpu" = "the CPU Clang's -march and -mtune name, in Clang's word";
    "jitsusama.kernel.packageOverlays" = "an overlay is Nix's, not a meter";
    "jitsusama.keys.google-drive" = "Google Drive's keys, as Google names its file store, not a disk";
    "jitsusama.mycelium.readers.changes.hosts" =
      "a host is where changes are kept for review, the HOST of mycelium's changes/HOST/OWNER/NAME, not a machine";
    "jitsusama.nix-offload.lines" =
      "a line is a builder's entry in Nix's machines files, not a connection";
    "jitsusama.pi.agentProxy.osLoginKnownHosts" =
      "the known-hosts file is OpenSSH's, named as it names it, here the one gcloud keeps";
    "jitsusama.pi.hostRestartWaitsWhile" =
      "a pi host's process restarts as systemd restarts it; the machine isn't rebooted";
    "jitsusama.pi.hosts" =
      "a pi host is the harness's process holding many pi conversations, not a machine";
    "jitsusama.theme.icons" = "the icon theme is GTK's, named as it names it";
    "jitsusama.theme.palette" = "a theme's palette is its colours, not the launcher";
    "jitsusama.theme.syntax.operator" = "an operator is a code token, such as =, not a person";
    "jitsusama.update-to-main.batches" =
      "a batch is one build's share of a switch's pieces, not a fleet of agents";
    "jitsusama.update-to-main.holdAccountRestarts" =
      "an account's daemons restart as systemd restarts them; the machine isn't rebooted";
    "jitsusama.update-to-main.holdRestarts" =
      "a daemon restarts as systemd restarts it; the machine isn't rebooted";
    linux-builder-lets-only-those-named-restart-it = "a VM and a service restart; the Mac isn't rebooted";
    mycelium-counts-name-their-lines = "a line is one of a source file's, which the crate's counts name, not a connection";
    nix-offload-lines-reach-root-alone = "a line is a builder's entry in Nix's machines files, not a connection";
    pi-fence-display-passes-clippy = "a Wayland display is a compositor's socket, not a screen";
    pi-hosts-are-known-to-necromass = "a pi host is the harness's process holding many pi conversations, not a machine";
    pi-hosts-build-through-the-agents-door = "a pi host is the harness's process holding many pi conversations, not a machine";
    pi-hosts-ignore-sigusr1 = "a pi host is the harness's process holding many pi conversations, not a machine";
    pi-hosts-keep-async-context = "a pi host is the harness's process holding many pi conversations, not a machine";
    pi-hosts-refuse-an-unproven-runtime = "a pi host is the harness's process holding many pi conversations, not a machine";
    pi-hosts-refuse-code-loading-variables = "a pi host is the harness's process holding many pi conversations, not a machine";
    pi-hosts-restart-waits-on-calls = "a pi host's process restarts as systemd restarts it; the machine isn't rebooted";
    pi-hosts-start-with-the-session = "a pi host is the harness's process holding many pi conversations, not a machine";
    platform-profiles-reach-the-legacy-file = "the kernel's platform_profile file, by its name";
    quickshell-restarts-with-its-files = "a program restarts; the machine isn't rebooted";
    the-mac-pi-host-outlives-a-log-out = "a pi host is the harness's process holding many pi conversations, not a machine";
    the-mac-pi-host-starts-as-its-account = "a pi host is the harness's process holding many pi conversations, not a machine";
    the-panel-slows-on-a-low-battery = "the panel's refresh rate slows, not lag";
    the-splash-keeps-systemd-quiet = "quiet is the kernel's quiet argument, not Do not disturb";
    vm-apps-come-first = "app is systemd's app.slice, by its name";
  };

  # Names waiting on a rename, each with the hypha that owns it. The eight
  # that say quest wait on the hypha that renames the quest system
  # (QEST-20261216-O4Z7Q7): the glossary took hypha once the tool said it,
  # and each program, option and check here is renamed with its readers, in
  # a change of its own.
  waiting = {
    "jitsusama.open-quests.into" = "O4Z7Q7: the open-quests list's option, renamed with the list";
    "jitsusama.spend-watch.paths.quests" =
      "O4Z7Q7: spend-watch's path to the hyphae's folder, renamed with the folder";
    open-quests-are-listed-each-hour = "O4Z7Q7: the open-quests list's check, renamed with the list";
    open-quests-lists-what-each-quest-leaves-open = "O4Z7Q7: the open-quests list's check, renamed with the list";
    quests-makes-the-launchers-rows = "O4Z7Q7: the quests program's check, renamed with the program";
    quests-passes-clippy = "O4Z7Q7: the quests program's check, renamed with the program";
    quests-runs-in-each-account = "O4Z7Q7: the quests program's check, renamed with the program";
    the-launcher-finds-the-quests = "O4Z7Q7: the launcher's check, renamed once the launcher says hypha";
  };
}
