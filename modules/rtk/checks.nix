# The checks of rtk's settings, which checks.nix gathers with every other
# folder's; its opening comment says what each kind of check proves.
{
  account,
  bareDarwin,
  bareNixos,
  holds,
  self,
  ...
}:
let
  taking.home-manager.users.someone.imports = [ self.homeModules.rtk ];
  # Where each system's rtk reads its settings, under the account's home.
  onAMac = "Library/Application Support/rtk/config.toml";
  elsewhere = "rtk/config.toml";
  # The file an account has at each place, or none.
  macs = machine: (account machine).home.file.${onAMac}.source or null;
  others = machine: (account machine).xdg.configFile.${elsewhere}.source or null;
  linux = bareNixos [ taking ];
  mac = bareDarwin [ taking ];
in
{
  # An account that imports the module has rtk's settings where its
  # system's rtk reads them and nowhere else, and one that doesn't has
  # none: no role imports it, so nothing else would say the file stopped
  # being written, or was written where a Mac's rtk never looks.
  an-account-taking-rtks-settings-has-them-where-rtk-reads =
    holds "an-account-taking-rtks-settings-has-them-where-rtk-reads"
      "rtk's settings aren't where an account's rtk reads them, or are where it doesn't."
      (
        others linux == ./config.toml
        && macs linux == null
        && macs mac == ./config.toml
        && others mac == null
        && others (bareNixos [ ]) == null
      );
}
