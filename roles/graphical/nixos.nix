# A NixOS machine with a screen in front of Joel: fonts, sound, Bluetooth for
# headphones and mice, how well each Bluetooth link is doing, for the
# launcher to say, a command that starts its controller again, a plugged-in
# monitor's own controls, which memory modules the firmware lists, for the
# launcher to say what RAM it is, which programs
# stream from a USB camera, a desk light lit while one does, a keyring the
# TPM unlocks, 1Password, and niri, started at boot by greetd, with the
# console, the consoles signed in on, and Plymouth, which asks for the disk's
# PIN, in the theme of the account it signs in. Every account gets niri's
# configuration, kitty, Quickshell for the launcher, notifications
# and lock screen, which swayidle locks, a backlight that follows the
# light, and GTK programs and the monospace default in the theme. It also
# gets the programs Joel views, draws, reads, watches, listens and pairs
# with: swayimg, which opens pictures and drawings, zathura, which opens
# documents, the reader, which opens markdown files as pages, GIMP, Inkscape, mpv, which opens video, the camera, Spotify
# and Tuple. When a program asks what to open something with, the launcher
# asks rather than GNOME's dialog, and the programs nobody starts from it
# stay out of it. A chord, tapped or held, types what Joel
# says where he's typing. The compositor and sound get the CPU and memory
# before anything Joel starts, and calls, music and what he waits on get the
# network before the work he started, and a write a program makes behind an
# upload goes out soon after, and a socket that asks for no receive buffer
# has room for a burst, so a VPN over QUIC waits rather than drops; lag-watch keeps a standing watch on whether
# they wait, load-proof proves on demand that they don't under full load,
# and call-under-load makes a test call each hour under whatever load there is;
# pi-keys samples four times a day what a key typed into pi waits on, and
# pain-points names the launcher's openings that slowed Joel most each day.
# Where fwupd runs, each firmware update it offers is said once, as a notice.
# Where the system installs WARP's warp-cli, the launcher's Network shows
# how its link stands, from the shell's own warp daemon. On a machine in a mycelium realm,
# the agents daemon makes Agents' rows ready for the launcher, and the machine's node
# opens a page in the desktop's browser for a session of the realm, on the hosts the
# machine names, puts text on its clipboard once the shell shows a sign of the copy
# and shows what a session sent, to the bytes
# the machine names, and brings a session's own window to the front, each for a session
# its person wrote to lately (desktop-acts).
{ nixosModules, homeModules }:
{
  imports = [
    nixosModules.backlight
    nixosModules.base
    nixosModules.bluetooth
    nixosModules.bluetooth-again
    nixosModules.bluetooth-links
    nixosModules.camera
    nixosModules.camera-guard
    nixosModules.console
    nixosModules.creative-pebble-x-plus
    nixosModules.dbus
    nixosModules.ddcutil
    nixosModules.desk-facts
    nixosModules.desktop-acts
    nixosModules.dictation
    nixosModules.fonts
    nixosModules.gnome-keyring
    nixosModules.greetd
    nixosModules.kmscon
    nixosModules.lag-watch
    nixosModules.litra
    nixosModules.memory-modules
    nixosModules.mpv
    nixosModules.mx-brio-seat
    nixosModules.niri
    nixosModules.niri-off-cpu
    nixosModules.onepassword
    nixosModules.open-with
    nixosModules.pipewire
    nixosModules.plymouth
    nixosModules.quickshell
    nixosModules.reader
    nixosModules.shaper
    nixosModules.shure-mv7
    nixosModules.slices
    nixosModules.swayimg
    nixosModules.tcp
    nixosModules.udp
    nixosModules.unlisted
    nixosModules.usb-camera-holders
    nixosModules.zathura
  ];
  home-manager.sharedModules = [
    homeModules.agents
    homeModules.backlight
    homeModules.call-transcripts
    homeModules.call-under-load
    homeModules.camera
    homeModules.dictation
    homeModules.firmware-notice
    homeModules.fontconfig
    homeModules.gimp
    homeModules.google
    homeModules.gtk
    homeModules.inkscape
    homeModules.margin-cat
    homeModules.niri
    homeModules.kitty
    homeModules.lag-watch
    homeModules.load-proof
    homeModules.looks
    homeModules.meaning
    homeModules.noise-cancelled
    homeModules.notices
    homeModules.onepassword
    homeModules.open-with
    homeModules.pain-points
    homeModules.pi-keys
    homeModules.mpv
    homeModules.qt
    homeModules.quests
    homeModules.quickshell
    homeModules.reader
    homeModules.rhythm
    homeModules.screen-text
    homeModules.spotify
    homeModules.swayidle
    homeModules.swayimg
    homeModules.tuple
    homeModules.zathura
  ];
}
