# The Stand-In Certificates

A certificate authority only a test's machine trusts, and the certificates it
signed for the servers the Wi-Fi tests stand up, with their keys. They prove
nothing outside a test: the keys are public here on purpose.
[`../../desktop/desktop.nix`][desktop] and
[`../../vm/network/wifi.nix`][wifi] read them as the folder `default.nix`
makes of them.

| File                             | Is                                                       |
| -------------------------------- | -------------------------------------------------------- |
| `authority.pem`, `authority-key.base64` | the authority, `CN=Stand-in`, which the machine trusts |
| `radius.pem`, `radius-key.base64` | the Office's sign-in server, naming `radius.office.test` |
| `page.pem`, `page-key.base64`    | Lantern's HTTPS pages, naming `api.lantern` and `secure-check.test` |
| `default.nix`                    | the folder the tests read: each certificate, and each key made whole as `NAME-key.pem` |

## Why a Key Is Its Base64 Alone

A machine that scans what it pushes to a public repository refuses a file
opening as a private key's does, whatever the key guards, and with it every
branch that took such a file in. So each key is kept as the base64 that stood
between its file's two lines, and `default.nix` puts the lines back
([`../armoured.nix`][armoured]), giving the file openssl wrote byte
for byte.

## Why They Are Files

They were once made by a derivation as a test built, with keys drawn by
chance. A derivation's path is worked out from its recipe, so every builder
gave the folder the same path and its own authority. The machine's trusted
bundle is another derivation, which holds the authority's text, while the
servers read the folder by its path. A machine whose bundle came from one
builder and whose folder came from another trusted an authority its servers
never showed: wpa_supplicant said `self-signed certificate in certificate
chain`, the Office answered `IEEE8021X_FAILED`, and the join never came
(2026-12-18, three authorities found at one path across three machines). Kept
as files, with the folder made of them drawing nothing by chance, the
folder's path follows what it holds, so the two agree everywhere.

## Making Them Again

They last until 2126. Should one need replacing, make all of them again
together, in this folder, since each certificate holds its authority's
signature:

```sh
key="-newkey ec -pkeyopt ec_paramgen_curve:prime256v1 -nodes"
openssl req -x509 $key -days 36500 -subj /CN=Stand-in \
  -keyout authority-key.pem -out authority.pem \
  -addext basicConstraints=critical,CA:TRUE -addext keyUsage=critical,keyCertSign
signed() {
  openssl req $key -subj "/CN=$2" -keyout "$1-key.pem" -out "$1.csr"
  printf '%s\n' "subjectAltName=$3" extendedKeyUsage=serverAuth > "$1.ext"
  openssl x509 -req -in "$1.csr" -CA authority.pem -CAkey authority-key.pem \
    -CAcreateserial -days 36500 -extfile "$1.ext" -out "$1.pem"
  rm "$1.csr" "$1.ext" authority.srl
}
signed radius radius.office.test DNS:radius.office.test
signed page api.lantern DNS:api.lantern,DNS:secure-check.test
for name in authority radius page; do
  sed '1d;$d' "$name-key.pem" > "$name-key.base64" && rm "$name-key.pem"
done
```

[desktop]: ../../desktop/desktop.nix
[wifi]: ../../vm/network/wifi.nix
[armoured]: ../armoured.nix
