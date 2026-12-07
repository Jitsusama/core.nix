# bat, cat with code coloured, and its helpers for diffs, man pages and
# watching a command, in a theme drawn from the machine's.
{
  config,
  lib,
  pkgs,
  ...
}:
let
  inherit (config.jitsusama.theme) colours terminal;

  # bat reads TextMate's theme format, the theme's (../theme/tmtheme.nix),
  # its code on the terminal's own background.
  themeFile = import ../theme/tmtheme.nix {
    inherit
      lib
      pkgs
      colours
      terminal
      ;
  } colours.background;

  # bat finds a theme of its own only in its cache, which home-manager
  # rebuilds at every activation: 0.7 s of each switch on the laptop, and
  # 0.9 s of a test machine's boot, on the path to signing in. It's built
  # here once instead, and the account's cache folder is it.
  #
  # bat writes the moment it built a cache into its metadata.yaml, and
  # decides nothing by it: it holds a cache only to the version the file
  # names. Left in, no two builds of the cache were the same bytes, so two
  # machines building one system disagreed on it. The moment is put back to
  # none, and a metadata.yaml that no longer says it that way fails the
  # build.
  cache = pkgs.runCommandLocal "bat-cache" { } ''
    mkdir -p source/themes
    cp ${themeFile}/Jitsusama.tmTheme source/themes/
    ${lib.getExe config.programs.bat.package} cache --build --source source --target $out
    sed -i -E 's/^(  (secs|nanos)_since_epoch:) [0-9]+$/\1 0/' $out/metadata.yaml
    [ "$(grep -c -E '^  (secs|nanos)_since_epoch: 0$' $out/metadata.yaml)" = 2 ] || {
      echo "bat's metadata.yaml no longer says when it was built as two numbers:"
      cat $out/metadata.yaml
      exit 1
    }
  '';
  cacheFolder = "${config.xdg.cacheHome}/bat";
in
{
  imports = [ ../theme/home.nix ];

  programs.bat = {
    enable = true;
    config = {
      style = "changes";
      theme = "Jitsusama";
    };
    themes.Jitsusama = {
      src = themeFile;
      file = "Jitsusama.tmTheme";
    };
    extraPackages = [
      pkgs.bat-extras.batdiff
      pkgs.bat-extras.batman
      # batgrep has been broken since 2025-10-27.
      pkgs.bat-extras.batwatch
    ];
  };

  programs.zsh.shellAliases.cat = "bat";

  xdg.cacheFile.bat.source = cache;
  home.activation = {
    batCache = lib.mkForce (lib.hm.dag.entryAfter [ "linkGeneration" ] "");
    # A cache home-manager built before is a folder of its own, in the way of
    # the link to the one built here.
    batCacheBuiltOnce = lib.hm.dag.entryBefore [ "checkLinkTargets" ] ''
      if [ -d ${lib.escapeShellArg cacheFolder} ] && [ ! -L ${lib.escapeShellArg cacheFolder} ]; then
        run rm -rf ${lib.escapeShellArg cacheFolder}
      fi
    '';
  };

  # Man pages read through bat too, as plain text it colours: col strips the
  # overstrikes man uses for bold, and MANROFFOPT keeps them from being
  # written as escapes that col can't strip.
  home.sessionVariables = {
    MANPAGER = "sh -c 'col -bx | ${lib.getExe config.programs.bat.package} --language=man --plain'";
    MANROFFOPT = "-c";
  };
}
