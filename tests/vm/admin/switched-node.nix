# switched_node.py as a module of the driver's Python, which the VM tests
# of a switch under a running node give their drivers with
# `extraPythonPackages` and import by name.
{ runCommandLocal }:
python:
python.toPythonModule (
  runCommandLocal "switched-node" { } ''
    mkdir -p $out/${python.python.sitePackages}
    cp ${./switched_node.py} $out/${python.python.sitePackages}/switched_node.py
  ''
)
