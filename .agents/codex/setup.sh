#!/usr/bin/env bash
# Sets up a cloud computer for work on Atrium. Written for Codex cloud, for x86-64 Linux.
#
# It needs the internet: GitHub, PyPI, and the system's package manager if Clang is missing. After
# it, all of Atrium's checks run offline. In Codex cloud it is the environment's install script, or
# in the older version its setup and maintenance script:
#
#   bash .agents/codex/setup.sh
#
# It installs the Blood that workspace.blood pins, Python packages to check results with, and five
# openly licensed building models to try. All of it goes into the home folder, none of it into the
# repository. Running it again changes nothing, unless the pin has moved.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../.."

# Blood links its programs and tests with Clang 16 or newer.
as_root() { if [ "$(id -u)" = 0 ]; then "$@"; else sudo -n "$@"; fi; }
find_clang() {
  local name major
  for name in clang $(compgen -c clang- | grep -E '^clang-[0-9]+$' | sort -t- -k2 -rnu); do
    major=$("$name" -dumpversion 2>/dev/null | cut -d. -f1) || continue
    if [ "${major:-0}" -ge 16 ] 2>/dev/null; then
      command -v "$name"
      return 0
    fi
  done
  return 1
}
if ! clang=$(find_clang); then
  as_root apt-get update -qq
  as_root apt-get install -y -qq clang lld >/dev/null
  clang=$(find_clang) || {
    echo "setup: this system has no Clang 16 or newer, which Blood needs" >&2
    exit 1
  }
fi

# Blood's own installer, at the commit of v0.0.23. It checks the compiler against the SHA-256
# list of its release. It can install other versions too, so a new pin needs no change here.
installer_commit=f3fc22cb0beab5bef698feaf274a7d472deb61af
installer_sha256=efcfc001edd1fe2ca77705a0efbed7b780ce7efc7516ed6d64ec13699e1c6fc3

version=$(sed -nE 's/^[[:space:]]*toolchain:[[:space:]]*"([0-9]+\.[0-9]+\.[0-9]+)".*/\1/p' workspace.blood)
[[ "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || {
  echo "setup: can't read the Blood version from workspace.blood" >&2
  exit 1
}

work=$(mktemp -d)
trap 'rm -rf -- "$work"' EXIT
curl -fsSL --retry 3 --max-time 60 -o "$work/install.sh" \
  "https://raw.githubusercontent.com/anomalyco/blood/$installer_commit/tools/install/install.sh"
echo "$installer_sha256  $work/install.sh" | sha256sum --check --quiet
sh "$work/install.sh" --root "$HOME/.blood" --version "$version" --repo anomalyco/blood

# The agent gets a new shell, so its settings have to come from a file.
{
  echo 'export PATH="$HOME/.blood/bin:$PATH"'
  echo "export BLOOD_CC=\"$clang\""
} > "$HOME/.atrium-env"
. "$HOME/.atrium-env"
grep -qsF .atrium-env "$HOME/.bashrc" || printf '\n. "$HOME/.atrium-env"\n' >> "$HOME/.bashrc"

# Only for checking results. Nothing in the repository may import or need them.
checks="$HOME/atrium-checks"
[ -x "$checks/bin/pip" ] || python3 -m venv --clear "$checks" || {
  as_root apt-get update -qq
  as_root apt-get install -y -qq python3-venv >/dev/null
  python3 -m venv --clear "$checks"
}
"$checks/bin/python" -m pip install --quiet --disable-pip-version-check \
  shapely==2.2.0 pyproj==3.8.0 ifcopenshell==0.9.0 pyogrio==0.13.0

# Real buildings, from the sources that tools/ifc-to-geojson/REAL-FILES.md lists with their
# licences. They never go into the repository. A job can be done without them, so a source that is
# down doesn't stop the setup.
models="$HOME/atrium-models"
mkdir -p "$models"
model() { # name, SHA-256, address
  echo "$2  $models/$1" | sha256sum --check --status 2>/dev/null && return 0
  if curl -fsSL --retry 2 --max-time 120 -o "$work/model" "$3" &&
    echo "$2  $work/model" | sha256sum --check --status; then
    mv "$work/model" "$models/$1"
  else
    echo "setup: couldn't get the model $1, going on without it" >&2
  fi
}
raw=https://raw.githubusercontent.com
model DigitalHub.ifc eff9b18a0a2fce6180d8f25c8cfe0e986d4d2e4a7a3ee69f375a105b20ca593c \
  "$raw/RWTH-E3D/DigitalHub/36565d529b4dadeca625de2b793d7e16700171e9/Version_1/FM_ARC_DigitalHub_v1.ifc"
model Institute.ifc cfb2124497b25d9a72101075e84be0feb44ff669cb1bd3251be11efebeea945c \
  "$raw/marwiss/IFC-Examples/c7c8a994cafcc5786ee3522a521436e53424c3fb/kit/AC20-Institute-Var-2.ifc"
model SmileyWest.ifc 26734e67bdc0fd2ab30cb560bddc279a0a4f23eb4d28861509524e4bbe201c48 \
  "$raw/marwiss/IFC-Examples/c7c8a994cafcc5786ee3522a521436e53424c3fb/kit/AC-20-Smiley-West-10-Bldg.ifc"
model LargeBuilding.ifc 102f8123f85eae5e237d7f6a9dcbc364bd5f1c0cfb94b40a7eeb2d7eac9bb725 \
  "$raw/andrewisen/bim-whale-ifc-samples/595fa90e3af7120d004fcb37a79d8657f1d1c9c2/LargeBuilding/IFC/LargeBuilding.ifc"
model Duplex.ifc b347a2c8aa8fff6db896a4417a9c50c22ac0ccd7c5cfc22b99b8d29336c606ed \
  "https://media.githubusercontent.com/media/buildingsmart-community/Community-Sample-Test-Files/9246c02f479e39f928ce11545f89c9b53023a932/IFC%202.3.0.1%20(IFC%202x3)/Duplex%20Apartment/Duplex_A_20110907.ifc"

# Compile and link once, to see that all of it works.
blood --version
blood check
blood build ifc_to_geojson.main -o "$work/ifc-to-geojson"
"$work/ifc-to-geojson" --help >/dev/null
"$checks/bin/python" -c 'import ifcopenshell, pyogrio, pyproj, shapely; print("IfcOpenShell", ifcopenshell.version, "PROJ", pyproj.proj_version_str, "Shapely", shapely.__version__, "GDAL", pyogrio.__gdal_version_string__)'
echo "setup: ready. Python for checks: $checks/bin/python, models: $models"
