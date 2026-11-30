# Every machine, a server included: zsh and its prompt, git and the
# command-line tools used daily.
{ homeModules }:
{
  imports = [
    homeModules.home-manager
    homeModules.zsh
    homeModules.prompt
    homeModules.git
    homeModules.repos
    homeModules.omni
    homeModules.system
    homeModules.bat
    homeModules.delta
    homeModules.broot
    homeModules.direnv
    homeModules.fzf
    homeModules.lsd
    homeModules.zoxide
    homeModules.btop
    homeModules.curl
    homeModules.dig
    homeModules.du
    homeModules.fd
    homeModules.find
    homeModules.gh
    homeModules.gnupg
    homeModules.jq
    homeModules.nixfmt
    homeModules.openssl
    homeModules.ripgrep
    homeModules.telnet
    homeModules.tree
    homeModules.tree-sitter
    homeModules.vivid
    homeModules.yq
  ];
}
