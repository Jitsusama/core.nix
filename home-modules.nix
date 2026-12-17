# The home-manager modules and roles core.nix offers, which flake.nix gives
# as `homeModules`: each by its name and its file, in alphabetical order
# within its group, with what the file takes. To see how a home-manager
# file fits, find its path here. flake.nix says, where it reads this, why
# the list is a file of its own, and hands it the flake's own outputs, its
# moduleFrom, the mycelium it holds and the inputs these lines hand on.
{
  self,
  moduleFrom,
  mycelium,
  lufa,
  neovim-pi,
  printf,
  qmk,
  spicetify-nix,
  wallpapers,
}:
{
  agents = ./modules/agents/home.nix;
  backlight = ./modules/backlight/home.nix;
  bat = ./modules/bat/home.nix;
  broot = ./modules/broot/home.nix;
  btop = ./modules/btop/home.nix;
  cadence = moduleFrom ./modules/cadence/home.nix { inherit (self.homeModules) quickshell; };
  call-transcripts = moduleFrom ./modules/call-transcripts/home.nix {
    inherit mycelium;
    inherit (self.homeModules) people quickshell;
  };
  call-under-load = ./modules/call-under-load/home.nix;
  camera = ./modules/camera/home.nix;
  cargo = ./modules/cargo/home.nix;
  chrome = ./modules/chrome/home.nix;
  claude = ./modules/claude/home.nix;
  code-health = ./modules/code-health/home.nix;
  collector = ./modules/collector/home.nix;
  curl = ./modules/curl/home.nix;
  delta = ./modules/delta/home.nix;
  dictation = moduleFrom ./modules/dictation/home.nix { inherit (self.homeModules) quickshell; };
  dig = ./modules/dig/home.nix;
  direnv = ./modules/direnv/home.nix;
  disk-account = ./modules/disk-account/home.nix;
  disk-guard = ./modules/disk-guard/home.nix;
  du = ./modules/du/home.nix;
  eero = ./modules/eero/home.nix;
  ergodox = moduleFrom ./modules/ergodox/home.nix { inherit qmk lufa printf; };
  fd = ./modules/fd/home.nix;
  file-link-keys = ./modules/file-link-keys/home.nix;
  find = ./modules/find/home.nix;
  firmware-notice = ./modules/firmware-notice/home.nix;
  fontconfig = ./modules/fontconfig/home.nix;
  fzf = ./modules/fzf/home.nix;
  gcloud-broker = ./modules/gcloud-broker/home.nix;
  gcp-provider = moduleFrom ./modules/gcp-provider/home.nix {
    inherit (self.homeModules) mycelium;
  };
  gh = ./modules/gh/home.nix;
  ghostty = moduleFrom ./modules/ghostty/home.nix { inherit wallpapers; };
  gimp = moduleFrom ./modules/gimp/home.nix { inherit (self.homeModules) niri quickshell; };
  git = ./modules/git/home.nix;
  git-upkeep = ./modules/git-upkeep/home.nix;
  github-broker = ./modules/github-broker/home.nix;
  gnupg = ./modules/gnupg/home.nix;
  google = moduleFrom ./modules/google/home.nix {
    inherit mycelium;
    inherit (self.homeModules) people quickshell;
  };
  gtk = ./modules/gtk/home.nix;
  health = ./modules/health/home.nix;
  home-manager = ./modules/home-manager/home.nix;
  homebrew = ./modules/homebrew/home.nix;
  identity = ./modules/identity/home.nix;
  inkscape = moduleFrom ./modules/inkscape/home.nix {
    inherit (self.homeModules) niri quickshell;
  };
  inlyne = ./modules/inlyne/home.nix;
  jobs-broker = ./modules/jobs-broker/home.nix;
  jq = ./modules/jq/home.nix;
  keys = ./modules/keys/home.nix;
  kitty = moduleFrom ./modules/kitty/home.nix { inherit (self.homeModules) quickshell; };
  lag-watch = ./modules/lag-watch/home.nix;
  libvirt = ./modules/libvirt/home.nix;
  link-keys = ./modules/link-keys/home.nix;
  load-proof = ./modules/load-proof/home.nix;
  local-sites = ./modules/local-sites/home.nix;
  lock-follows = ./modules/lock-follows/home.nix;
  looks = ./modules/looks/home.nix;
  lsd = ./modules/lsd/home.nix;
  machine = ./modules/machine/home.nix;
  margin-cat = moduleFrom ./modules/margin-cat/home.nix {
    inherit (self.homeModules) niri quickshell;
  };
  meaning = ./modules/meaning/home.nix;
  merge-net = ./modules/merge-net/home.nix;
  merge-ready = ./modules/merge-ready/home.nix;
  model-relay = ./modules/model-relay/home.nix;
  mpv = ./modules/mpv/home.nix;
  mycelium = moduleFrom ./modules/mycelium/home.nix {
    inherit mycelium;
    coreMade = self.lastModified or null;
  };
  name-lookups = ./modules/name-lookups/home.nix;
  necromass = moduleFrom ./modules/necromass/home.nix {
    inherit (self.homeModules) omni;
    inherit mycelium;
  };
  neovim = moduleFrom ./modules/neovim/home.nix { inherit neovim-pi; };
  net = ./modules/net/home.nix;
  network-revive = ./modules/network-revive/home.nix;
  night-shift = ./modules/night-shift/home.nix;
  niri = ./modules/niri/home.nix;
  nix-offload = ./modules/nix-offload/home.nix;
  nixfmt = ./modules/nixfmt/home.nix;
  noise-cancelled = ./modules/noise-cancelled/home.nix;
  notices = ./modules/notices/home.nix;
  omni = ./modules/omni/home.nix;
  onepassword = moduleFrom ./modules/onepassword/home.nix { inherit (self.homeModules) passwords; };
  open-quests = moduleFrom ./modules/open-quests/home.nix { inherit mycelium; };
  open-with = ./modules/open-with/home.nix;
  opencode = ./modules/opencode/home.nix;
  openssl = ./modules/openssl/home.nix;
  ostioles = ./modules/ostioles/home.nix;
  pain-points = ./modules/pain-points/home.nix;
  passwords = moduleFrom ./modules/passwords/home.nix { inherit (self.homeModules) quickshell; };
  pi = ./modules/pi/home.nix;
  people = moduleFrom ./modules/people/home.nix { inherit (self.homeModules) quickshell; };
  pi-keys = ./modules/pi-keys/home.nix;
  pi-packages = ./modules/pi-packages/home.nix;
  pineapple = ./modules/pineapple/home.nix;
  pnpm = ./modules/pnpm/home.nix;
  podman = ./modules/podman/home.nix;
  portal = ./modules/portal/home.nix;
  programs = ./modules/programs/home.nix;
  prompt = ./modules/prompt/home.nix;
  qt = ./modules/qt/home.nix;
  quest-backup = ./modules/quest-backup/home.nix;
  quests = ./modules/quests/home.nix;
  quickshell = moduleFrom ./modules/quickshell/home.nix { inherit wallpapers; };
  reader = ./modules/reader/home.nix;
  repos = moduleFrom ./modules/repos/home.nix { inherit mycelium; };
  rests-on-battery = ./modules/rests-on-battery/home.nix;
  rhythm = ./modules/rhythm/home.nix;
  ripgrep = ./modules/ripgrep/home.nix;
  rtk = ./modules/rtk/home.nix;
  sccache = ./modules/sccache/home.nix;
  screen-text = ./modules/screen-text/home.nix;
  second-copy = ./modules/second-copy/home.nix;
  secret-asks = moduleFrom ./modules/secret-asks/home.nix { inherit (self.homeModules) quickshell; };
  secure-enclave-signing = ./modules/secure-enclave-signing/home.nix;
  session-backup = ./modules/session-backup/home.nix;
  sessions-come-back = moduleFrom ./modules/sessions-come-back/home.nix { inherit mycelium; };
  signing = ./modules/signing/home.nix;
  slack = moduleFrom ./modules/slack/home.nix {
    inherit mycelium;
    inherit (self.homeModules) people quickshell;
  };
  sound = ./modules/sound/home.nix;
  spend-watch = ./modules/spend-watch/home.nix;
  spotify = moduleFrom ./modules/spotify/home.nix {
    inherit spicetify-nix;
    inherit (self.homeModules) quickshell;
  };
  ssh-tpm-agent = ./modules/ssh-tpm-agent/home.nix;
  subvolumes = ./modules/subvolumes/home.nix;
  sudo = ./modules/sudo/home.nix;
  swayidle = ./modules/swayidle/home.nix;
  swayimg = moduleFrom ./modules/swayimg/home.nix { inherit (self.homeModules) niri quickshell; };
  system = ./modules/system/home.nix;
  telnet = ./modules/telnet/home.nix;
  theme = ./modules/theme/home.nix;
  to-do = ./modules/to-do/home.nix;
  tpm-signing = ./modules/tpm-signing/home.nix;
  tree = ./modules/tree/home.nix;
  tree-sitter = ./modules/tree-sitter/home.nix;
  trial = ./modules/trial/home.nix;
  try-lines = ./modules/try-lines/home.nix;
  tuple = moduleFrom ./modules/tuple/home.nix {
    inherit (self.homeModules) niri people quickshell;
  };
  unlisted = ./modules/unlisted/home.nix;
  vivid = ./modules/vivid/home.nix;
  wezterm = moduleFrom ./modules/wezterm/home.nix { inherit wallpapers; };
  wifid = ./modules/wifid/home.nix;
  windows = ./modules/windows/home.nix;
  yq = ./modules/yq/home.nix;
  yubikey-signing = ./modules/yubikey-signing/home.nix;
  yubikey-spare = ./modules/yubikey-spare/home.nix;
  zathura = ./modules/zathura/home.nix;
  zoom = ./modules/zoom/home.nix;
  zoxide = ./modules/zoxide/home.nix;
  zsh = ./modules/zsh/home.nix;

  base = moduleFrom ./roles/base/home.nix { inherit (self) homeModules; };
  workstation = moduleFrom ./roles/workstation/home.nix { inherit (self) homeModules; };
}
