# A NixOS machine Joel carries: Colemak on its own keyboard, power profiles
# that follow the charger, and wifid, over networkd and wpa_supplicant, for
# whichever network it meets, with network-revive giving his own services
# another go when it does, a lid that suspends it except at a desk, sleep
# once it's left idle on battery, and a cable plugged back in that wakes it.
# It hibernates with a fast compressor for its image. A paired Bluetooth
# keyboard types at its disk prompt. Each account can read the home
# network's eero, at home or away, and the whole home network, its modem
# included, with net; a machine that names the home's switch reads it too,
# its password kept from every account. Any of his laptops can revive or
# restore an Apple silicon Mac that won't start, over a USB-C cable. Each
# account can name the timed units that rest while it's on battery. Its
# hardware-report gathers what its devices and services say of themselves,
# to read beside the machine's checklist after an install or a change.
{ nixosModules, homeModules }:
{
  imports = [
    nixosModules.base
    nixosModules.bluetooth-disk-prompt
    nixosModules.hardware-report
    nixosModules.hibernate
    nixosModules.idevicerestore
    nixosModules.idle-sleep
    nixosModules.keyd
    nixosModules.lid
    nixosModules.net
    nixosModules.network-revive
    nixosModules.power-profiles-daemon
    nixosModules.usb-wake
    nixosModules.wifid
  ];
  home-manager.sharedModules = [
    homeModules.eero
    homeModules.net
    homeModules.rests-on-battery
  ];
}
