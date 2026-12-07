# shaper_rig.py as a module of the driver's Python, which the shaper's VM
# tests give their drivers with `extraPythonPackages` and import by name.
{ runCommandLocal }:
python:
python.toPythonModule (
  runCommandLocal "shaper-rig" { } ''
    mkdir -p $out/${python.python.sitePackages}
    cp ${./shaper_rig.py} $out/${python.python.sitePackages}/shaper_rig.py
  ''
)
