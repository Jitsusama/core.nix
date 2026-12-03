# The Devices VM Tests

What a laptop's devices do on a running machine, booted in QEMU: a desk's
speakers and lights plugged in, pulled out and back, a lid shut, a machine
left idle, a USB hub allowed to wake it, and the cameras programs read. Each
test's opening comment says what stands in for the device a VM lacks.

| File                                     | Holds                                                       |
| ---------------------------------------- | ----------------------------------------------------------- |
| `deep-rest.nix`, `-vm-test.py`           | the XPS 14's cores kept from deep rest, and let go at once   |
| `desk-facts.nix`, `-vm-test.py`          | desk-facts following a USB sound card through a replug      |
| `desk-lights.nix`, `-vm-test.py`         | the desk's lights told what to do again once plugged back   |
| `idle-sleep.nix`, `-vm-test.py`          | a machine left idle, sleeping only on battery               |
| `lid.nix`, `-vm-test.py`                 | a lid shut on battery and charger, with a monitor and not   |
| `lid-hinge.nix`, `-vm-test.py`           | a lid shut with its hinge coming down, left open, slammed   |
| `lid-hinge-stand-in-hinge.sh`            | that test's stand-in hinge                                  |
| `usb-wake.nix`, `-vm-test.py`            | the USB 2 and 1.1 root hubs allowed to wake it, not USB 3's |
| `ir-camera.nix`, `-vm-test.py`           | a stand-in IR camera relayed only to the programs reading   |
| `loopback-holders.nix`, `-vm-test.py`    | which programs hold a loopback camera open                  |
| `loopback-rate.nix`, `-vm-test.py`       | PipeWire taking a loopback after Chromium asked its rate    |
| `loopback-rate-ask.py`                   | that test's Chromium, asking a rate spelled as it spells it |
| `mx-brio-at-switch.nix`, `-vm-test.py`   | a switch taking hold of an MX Brio already plugged in       |
| `relay-waits.nix`, `-vm-test.py`         | the cameras' relay waiting 90 s for a frame, 10 s for more  |

Two stand-ins sit in the tests folder's `stand-ins/`, since the desktop's
tests take them too: both lid tests take their lid from
`../../stand-ins/stand-in-lid/`, and the desk-lights test its light from
`../../stand-ins/desk-light-stand-in.py`.

- `ir-camera/`: the stand-in infrared camera, and the reader that names each
  frame it saved.
- `loopback-holders/`: the programs that hold a loopback camera open, one
  under a name it's given.
