"""Answer as a made machine's metadata server, for the VM test that boots one.

made-node.nix, beside this, runs it on the address Compute Engine's server answers at. It
says the attributes a provider writes for a machine it makes, each as the server says one: to
a GET that carries Google's header, the instance's name, each attribute, and the attributes'
names a line each. What the machine says back, a PUT of a guest attribute, is kept as a file
of its path under the folder given, for the tests to read. Anything else is refused as the
server refuses it.

    python made-node-metadata.py ADDRESS FOLDER REALM NAME
"""

from __future__ import annotations

import sys
from http import HTTPStatus
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

INSTANCE = "/computeMetadata/v1/instance/"
GUEST = INSTANCE + "guest-attributes/"
# Keys of the shape a provider makes, for this machine alone; nobody holds their halves.
LINK = "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAILinkLinkLinkLinkLinkLinkLinkLinkLinkLink home-links"
RUN = "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIRunRunRunRunRunRunRunRunRunRunRunRunRun home-runs"


def answers(realm: str, name: str) -> dict[str, str]:
    """Give what the server says at each path below the instance's."""
    attributes = {
        "mycelium-realm": realm,
        "mycelium-from": "home",
        "mycelium-leaves-at": "2099-01-01T00:00:00Z",
        "mycelium-carries": "none",
        "mycelium-link-key": LINK,
        "mycelium-run-key": RUN,
    }
    said = {f"attributes/{key}": value for key, value in attributes.items()}
    said["attributes/"] = "".join(f"{key}\n" for key in attributes)
    said["name"] = name
    return said


def handler(folder: Path, said: dict[str, str]) -> type[BaseHTTPRequestHandler]:
    """Give the handler that answers from said and keeps guest attributes under folder."""

    class Metadata(BaseHTTPRequestHandler):
        def answer(self, status: HTTPStatus, body: str = "") -> None:
            sent = body.encode()
            self.send_response(status)
            self.send_header("Content-Length", str(len(sent)))
            self.end_headers()
            self.wfile.write(sent)

        def flavoured(self) -> bool:
            if self.headers.get("Metadata-Flavor") == "Google":
                return True
            self.answer(HTTPStatus.FORBIDDEN)
            return False

        def do_GET(self) -> None:  # The name http.server calls for a GET.
            if not self.flavoured():
                return
            asked = self.path.removeprefix(INSTANCE)
            if self.path.startswith(INSTANCE) and asked in said:
                self.answer(HTTPStatus.OK, said[asked])
            else:
                self.answer(HTTPStatus.NOT_FOUND)

        def do_PUT(self) -> None:  # The name http.server calls for a PUT.
            if not self.flavoured():
                return
            parts = self.path.removeprefix(GUEST).split("/")
            plain = all(part.replace("-", "").isalnum() for part in parts)
            if not self.path.startswith(GUEST) or not plain:
                self.answer(HTTPStatus.BAD_REQUEST)
                return
            length = int(self.headers.get("Content-Length", "0"))
            kept = folder.joinpath(*parts)
            kept.parent.mkdir(parents=True, exist_ok=True)
            kept.write_bytes(self.rfile.read(length))
            self.answer(HTTPStatus.OK)

    return Metadata


def main() -> None:
    """Serve at the address given, on the metadata server's port, until stopped."""
    address, folder, realm, name = sys.argv[1:]
    server = ThreadingHTTPServer((address, 80), handler(Path(folder), answers(realm, name)))
    server.serve_forever()


if __name__ == "__main__":
    main()
