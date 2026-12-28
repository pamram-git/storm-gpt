#!/usr/bin/env bash
# STORM — rebuild on macOS (Apple silicon) in one go: engine, command line, interface, application,
# STORM Editor (lot P18.8).
# Counterpart of build.ps1 (Windows), lot P13.2. Same steps, same checks, same expected fingerprints:
# the fingerprints are read from build.ps1, which stays their only source.
#
# Steps, stopping at the first error:
#   1. git pull (skipped with --no-pull)
#   2. cargo build --release                 (storm, storm-tools)
#   3. npm install (when dependencies are missing), npm run build   (interface)
#   4. cargo build --release -p storm-app    (storm-app, with the fresh interface)
#   4b. npm run build in app/editor-ui, cargo build --release -p storm-editor   (STORM Editor)
#   5. storm-dbs cloned beside storm (first time) or updated, then storm-tools dbs-images (photos and
#      credits next to the executables) and storm-tools dbs-orbits (orbit file of the checks)
#   6. storm-tools third-party-notices: THIRD-PARTY-NOTICES.txt, LICENSE.txt and CREDITS.md
#   7. prints the version of what was built
# Options:
#   --check     also runs the reference bench, the demo, the built-in scenarios (5 min), space on,
#               and compares the fingerprints with the container's and Windows'
#   --bundle    also builds STORM.app, STORM Editor.app and the disk images (cargo tauri build): the
#               .dmg of STORM made by Tauri, and STORM-<version>-macos.dmg with both applications
#               and a link to /Applications; signed and notarised when the Apple variables are set
#               (see below), else signed ad hoc (runs on this Mac only)
#   --archive   copies the executables (and the .dmg files) to $STORM_VERSIONS/v<version>-macos/
#   --no-pull   builds the local copy as it is
#
# Signing and notarisation (optional, Apple Developer Program account), read by Tauri:
#   APPLE_SIGNING_IDENTITY="Developer ID Application: Name (TEAMID)"
#   and either APPLE_API_ISSUER, APPLE_API_KEY, APPLE_API_KEY_PATH (App Store Connect key)
#   or APPLE_ID, APPLE_PASSWORD (app-specific password), APPLE_TEAM_ID.
#   They can be kept in ~/.storm/apple.env (never in the repository); this script reads that file.
#
# Examples:
#   ./build.sh
#   ./build.sh --check
#   ./build.sh --check --bundle --archive
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
CHECK=0; BUNDLE=0; ARCHIVE=0; NOPULL=0
for a in "$@"; do
  case "$a" in
    --check|-Check) CHECK=1 ;;
    --bundle|-Bundle|--installer|-Installer) BUNDLE=1 ;;
    --archive|-Archive) ARCHIVE=1 ;;
    --no-pull|-NoPull) NOPULL=1 ;;
    -h|--help) sed -n '2,36p' "$0"; exit 0 ;;
    *) echo "Option inconnue : $a (voir ./build.sh --help)"; exit 2 ;;
  esac
done

BASE="$ROOT/data/base/storm-base-osint.bin"
BIN="$ROOT/target/release"
VERSIONS="${STORM_VERSIONS:-$HOME/STORM-versions}"

c_cyan=$'\e[36m'; c_green=$'\e[32m'; c_red=$'\e[31m'; c_yellow=$'\e[33m'; c_off=$'\e[0m'
step() { printf '\n%s=== %s%s\n' "$c_cyan" "$1" "$c_off"; }
warn() { printf '%s%s%s\n' "$c_yellow" "$1" "$c_off"; }
die()  { printf '\n%sARRÊT : %s%s\n' "$c_red" "$1" "$c_off"; exit 1; }
START=$(date +%s)

[ "$(uname -s)" = "Darwin" ] || die "build.sh est le script macOS ; sous Windows, lancer build.cmd."

# ---- Prerequisites ---------------------------------------------------------------------------------
xcode-select -p >/dev/null 2>&1 || die "outils de développement Apple absents : lancer « xcode-select --install », puis relancer."
command -v cargo >/dev/null 2>&1 || { [ -f "$HOME/.cargo/env" ] && . "$HOME/.cargo/env"; }
command -v cargo >/dev/null 2>&1 || die "Rust absent : curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh, puis relancer."
command -v npm >/dev/null 2>&1 || die "Node.js absent : installer la version LTS (https://nodejs.org ou « brew install node »), puis relancer."

# ---- Expected fingerprints, read from build.ps1 ---------------------------------------------------
ps1="$ROOT/build.ps1"
hash_of() { sed -n "s/^[$]$1 = '\([0-9a-f]*\)'.*/\1/p" "$ps1" | head -1; }
# Entries 'name' = 'hash' of an ordered table that starts on the line "$<var> = [ordered]@{".
table_of() {
  awk -v v="\$$1" '
    index($0, v " = [ordered]@{") == 1 { on = 1 }
    on { line = $0; while (match(line, /'"'"'[^'"'"']+'"'"' = '"'"'[0-9a-f]+'"'"'/)) {
           e = substr(line, RSTART, RLENGTH); gsub(/'"'"'/, "", e); sub(/ = /, " ", e); print e
           line = substr(line, RSTART + RLENGTH) }
         if ($0 ~ /}/) exit }' "$ps1"
}
BENCH_HASH=$(hash_of BenchHash); DEMO_HASH=$(hash_of DemoHash)
[ -n "$BENCH_HASH" ] || die "empreintes introuvables dans build.ps1"

run() { "$@" || die "échec : $*"; }

# ---- Build -----------------------------------------------------------------------------------------
cd "$ROOT"
if [ "$NOPULL" = 0 ] && ! git symbolic-ref --quiet --short HEAD >/dev/null 2>&1; then
  warn "Pas de branche ($(git describe --tags --always 2>/dev/null)) : compilation de la copie locale sans git pull"
  NOPULL=1
fi
if [ "$NOPULL" = 0 ]; then
  step 'Mise à jour du code (git pull)'
  before=$(shasum "$0" | cut -d' ' -f1)
  run git pull --ff-only
  # The pull may have changed this script (new steps): run the new version.
  if [ "$(shasum "$0" | cut -d' ' -f1)" != "$before" ]; then
    warn 'build.sh a changé avec la mise à jour : relance avec la nouvelle version'
    exec bash "$0" "$@" --no-pull
  fi
fi

# Release builds must not carry the developer's paths (user name, build folder); the simulation never
# reads them, so the fingerprints do not change. The broadest prefix comes first.
CARGO_HOME_="${CARGO_HOME:-$HOME/.cargo}"; RUSTUP_HOME_="${RUSTUP_HOME:-$HOME/.rustup}"
flags=()
[ -n "${RUSTFLAGS:-}" ] && read -r -a flags <<<"$RUSTFLAGS"
flags+=("--remap-path-prefix=$HOME=/home" "--remap-path-prefix=$RUSTUP_HOME_=/rustup" "--remap-path-prefix=$CARGO_HOME_=/cargo"
        "--remap-path-prefix=$(dirname "$ROOT")=/build" "--remap-path-prefix=$ROOT=/storm")
CARGO_ENCODED_RUSTFLAGS="$(IFS=$'\x1f'; echo "${flags[*]}")"; export CARGO_ENCODED_RUSTFLAGS; unset RUSTFLAGS
[ "${RUST_MIN_STACK:-0}" -ge 268435456 ] 2>/dev/null || export RUST_MIN_STACK=268435456

step 'Moteur et ligne de commande (cargo build --release)'
run cargo build --release

step 'Interface (npm)'
(
  cd "$ROOT/app/ui"
  missing=$(node -e 'const p=require("./package.json");const fs=require("fs");console.log(Object.keys(p.dependencies).filter(d=>!fs.existsSync("node_modules/"+d+"/package.json")).join(", "))')
  if [ -n "$missing" ]; then echo "Dépendances manquantes : $missing"; npm install --no-audit --no-fund || exit 1; fi
  npm run build
) || die "échec de la construction de l'interface"

step 'Application (cargo build --release -p storm-app)'
run cargo build --release -p storm-app

step 'STORM Editor (npm run build, cargo build --release -p storm-editor)'
# The editor's page takes its libraries and shared modules from app/ui (installed above).
(cd "$ROOT/app/editor-ui" && npm run build) || die "échec de la construction de l'interface de STORM Editor"
run cargo build --release -p storm-editor

DBS="$(dirname "$ROOT")/storm-dbs"
step 'Photos des plateformes (dépôt storm-dbs, storm-tools dbs-images)'
if [ ! -d "$DBS" ]; then
  (cd "$(dirname "$ROOT")" && git clone https://github.com/pamram-git/storm-dbs.git) || die "clonage de storm-dbs impossible"
elif [ "$NOPULL" = 0 ] && [ -d "$DBS/.git" ]; then
  (cd "$DBS" && git pull --ff-only) || die "mise à jour de storm-dbs impossible"
fi
if [ -d "$DBS/images" ]; then
  rm -rf "$BIN/images"
  run "$BIN/storm-tools" dbs-images "$DBS" "$BIN/images"
else warn "Pas de dossier images dans $DBS : photos non exportées"; fi
# Background music (P, 20/12/2026): shipped beside the executables, never built into them; the
# player's own file in Documents/STORM/musique comes first.
step "Musique d'ambiance (data/musique)"
rm -rf "$BIN/musique" && mkdir -p "$BIN/musique" && cp "$ROOT"/data/musique/* "$BIN/musique/" || warn "musique d'ambiance non copiée"
# Alert sounds (lot P21 bis, P 24/12/2026): shipped beside the executables, copied into the
# player's folder Documents/STORM/sons at the first launch, where the player may replace them.
step "Sons d'alerte (data/sons)"
rm -rf "$BIN/sons" && cp -R "$ROOT/data/sons" "$BIN/sons" || warn "sons d'alerte non copiés"
# Air tutorials (P, 28/12/2026): shipped beside the executables, copied by STORM at start-up into
# the player's folder Documents/STORM/scenarios (a tutorial the player modified is kept).
step "Tutoriels (data/tutorials)"
rm -rf "$BIN/tutorials" && cp -R "$ROOT/data/tutorials" "$BIN/tutorials" || warn "tutoriels non copiés"
ORBITS="$BIN/orbits-dev.tle"
if [ -d "$DBS/orbits/2026-11-28" ]; then
  step "Fichier d'orbites de développement (storm-tools dbs-orbits)"
  run "$BIN/storm-tools" dbs-orbits "$DBS" 2026-11-28 "$ORBITS"
else warn "Pas de dossier orbits/2026-11-28 dans $DBS : contrôles espace sans éléments publics"; fi

step 'Licences des composants tiers (storm-tools third-party-notices)'
run "$BIN/storm-tools" third-party-notices "$ROOT" "$BIN/THIRD-PARTY-NOTICES.txt"
cp "$ROOT/LICENSE" "$BIN/LICENSE.txt"; cp "$ROOT/CREDITS.md" "$BIN/CREDITS.md"

VERSION=$("$BIN/storm" version)
step "Version construite : $VERSION"

# ---- Application bundle and disk image -------------------------------------------------------------
DMG=""; SUITE=""
if [ "$BUNDLE" = 1 ]; then
  step 'Application macOS (cargo tauri build : STORM.app et .dmg)'
  if ! command -v cargo-tauri >/dev/null 2>&1; then
    warn 'Première fois : installation de la ligne de commande Tauri (quelques minutes)'
    run cargo install tauri-cli --version '^2' --locked
  fi
  [ -f "$HOME/.storm/apple.env" ] && { set -a; . "$HOME/.storm/apple.env"; set +a; }
  if [ -n "${APPLE_SIGNING_IDENTITY:-}" ]; then
    echo "Signature : $APPLE_SIGNING_IDENTITY"
    if [ -n "${APPLE_API_KEY:-}${APPLE_ID:-}" ]; then echo 'Notarisation Apple : oui'; else warn 'Notarisation Apple : non (variables APPLE_API_KEY ou APPLE_ID absentes)'; fi
  else
    # Ad hoc signature: required on Apple silicon, valid on this Mac only (Gatekeeper refuses it elsewhere).
    export APPLE_SIGNING_IDENTITY='-'
    warn "Pas d'identité Developer ID (~/.storm/apple.env) : signature ad hoc, application utilisable sur ce Mac seulement"
  fi
  (cd "$ROOT/app/src-tauri" && cargo tauri build --config tauri.macos.bundle.json) || die "échec de cargo tauri build"
  APP="$BIN/bundle/macos/STORM.app"
  [ -d "$APP" ] || die "STORM.app introuvable dans $BIN/bundle/macos"
  echo "  $APP"
  DMG=$(ls -t "$BIN"/bundle/dmg/*.dmg 2>/dev/null | head -1 || true)
  [ -n "$DMG" ] && echo "  $DMG"
  codesign --verify --deep --strict "$APP" && echo '  Signature du paquet : valide' || warn '  Signature du paquet : invalide'
  spctl -a -t exec "$APP" >/dev/null 2>&1 && echo '  Gatekeeper : accepté' || warn '  Gatekeeper : refusé (normal sans signature Developer ID notarisée)'

  step 'STORM Editor.app (cargo tauri build)'
  (cd "$ROOT/app/editor-tauri" && cargo tauri build --config tauri.macos.bundle.json) || die "échec de cargo tauri build (STORM Editor)"
  EDAPP="$BIN/bundle/macos/STORM Editor.app"
  [ -d "$EDAPP" ] || die "STORM Editor.app introuvable dans $BIN/bundle/macos"
  echo "  $EDAPP"
  codesign --verify --deep --strict "$EDAPP" && echo '  Signature du paquet : valide' || warn '  Signature du paquet : invalide'

  # One disk image with both applications side by side (« Play in STORM » looks for STORM.app next
  # to STORM Editor.app, then in /Applications) and a link to drop them into /Applications.
  step 'Image disque STORM + STORM Editor (hdiutil)'
  num=$(sed -n 's/.*v\([0-9]*\.[0-9]*\.[0-9]*\).*/\1/p' <<<"$VERSION")
  SUITE="$BIN/bundle/dmg/STORM-${num:-dev}-macos.dmg"
  stage=$(mktemp -d); mkdir -p "$BIN/bundle/dmg"
  ditto "$APP" "$stage/STORM.app" && ditto "$EDAPP" "$stage/STORM Editor.app" && ln -s /Applications "$stage/Applications" \
    || die "préparation de l'image disque impossible"
  rm -f "$SUITE"
  hdiutil create -volname "STORM ${num:-dev}" -srcfolder "$stage" -fs HFS+ -format UDZO -ov "$SUITE" >/dev/null \
    || die "échec de hdiutil create"
  rm -rf "$stage"
  if [ "${APPLE_SIGNING_IDENTITY:-}" != "-" ]; then
    codesign --sign "$APPLE_SIGNING_IDENTITY" --timestamp "$SUITE" && echo '  Image disque signée' || warn '  Image disque non signée'
  fi
  echo "  $SUITE"
fi

# ---- Checks ----------------------------------------------------------------------------------------
OK=1
check() { # name, expected, command...
  local name="$1" want="$2"; shift 2
  local text got; text=$("$@" 2>&1 || true)
  if grep -q "fingerprint $want" <<<"$text"; then printf '%s  %-22s %s  ok%s\n' "$c_green" "$name" "$want" "$c_off"
  else got=$(sed -n 's/.*fingerprint \([0-9a-f]*\).*/\1/p' <<<"$text" | tail -1)
       printf '%s  %-22s %s  ÉCART (attendue %s)%s\n' "$c_red" "$name" "${got:-?}" "$want" "$c_off"; OK=0; fi
}
if [ "$CHECK" = 1 ]; then
  [ -f "$ORBITS" ] && export STORM_ORBITS="$ORBITS"
  step 'Banc de référence (storm bench 2000 600)'
  out=$("$BIN/storm" bench 2000 600); echo "$out"
  if grep -q "hash=$BENCH_HASH" <<<"$out"; then printf '%sBanc : empreinte attendue (%s)%s\n' "$c_green" "$BENCH_HASH" "$c_off"
  else printf '%sBanc : EMPREINTE DIFFÉRENTE (attendue %s)%s\n' "$c_red" "$BENCH_HASH" "$c_off"; OK=0; fi

  step 'Scénarios intégrés et tutoriel TA-01 (5 min chacun)'
  # The tutorials (TA-01 since 28/12/2026) are shipped files of data/tutorials.
  while read -r name want; do
    f="$ROOT/data/scenarios/$name.toml"; [ -f "$f" ] || f="$ROOT/data/tutorials/$name.toml"
    check "$name" "$want" "$BIN/storm" scenario "$BASE" "$f" 5
  done < <(table_of ScenarioHashes)

  step 'Espace activé (5 min, STORM_SPACE=1)'
  while read -r name want; do STORM_SPACE=1 check "$name" "$want" "$BIN/storm" scenario "$BASE" "$ROOT/data/scenarios/$name.toml" 5; done < <(table_of SpaceHashes)

  step 'Renseignement, GNSS, SATCOM, alerte, contre-espace, espace, géopolitique'
  check suwalki-bataillon "$(hash_of IntelHash)" "$BIN/storm" intel "$BASE" "$ROOT/data/scenarios/suwalki-bataillon.toml" 12 0
  check gnss-demo "$(hash_of GnssHash)" "$BIN/storm" gnss-demo "$BASE" 8
  check satcom-demo "$(hash_of SatcomHash)" "$BIN/storm" satcom-demo "$BASE"
  check warning-demo "$(hash_of WarningHash)" "$BIN/storm" warning-demo "$BASE" 4
  check counterspace-demo "$(hash_of CounterHash)" "$BIN/storm" counterspace-demo "$BASE"
  check space-demo "$(hash_of SpaceDemoHash)" "$BIN/storm" space-demo "$BASE" "$ROOT/data/scenarios/espace-baltique.toml"
  check geo-demo "$(hash_of GeoDemoHash)" "$BIN/storm" geo-demo "$BASE" "$ROOT/data/scenarios/crise-baltique.toml"

  step 'Démonstration (storm demo, 2000 unités : continu, sauvegarde et reprise, rejeu)'
  out=$("$BIN/storm" demo "$BASE" 2000 30 | tee /dev/stderr)
  if grep -q "fingerprint $DEMO_HASH" <<<"$out" && grep -q 'identical bit for bit' <<<"$out"; then
    printf '%sDémonstration : empreinte attendue (%s), continu = reprise = replay%s\n' "$c_green" "$DEMO_HASH" "$c_off"
  else printf '%sDémonstration : EMPREINTE DIFFÉRENTE (attendue %s)%s\n' "$c_red" "$DEMO_HASH" "$c_off"; OK=0; fi
  unset STORM_ORBITS
fi

# ---- Archive ---------------------------------------------------------------------------------------
if [ "$ARCHIVE" = 1 ]; then
  [ "$OK" = 1 ] || die 'archivage refusé : un contrôle a échoué.'
  case "$VERSION" in *+modif*) die 'archivage refusé : la copie locale contient des modifications non validées.' ;; esac
  num=$(sed -n 's/.*v\([0-9]*\.[0-9]*\.[0-9]*\).*/\1/p' <<<"$VERSION")
  [ -n "$num" ] || die "version illisible : $VERSION"
  dest="$VERSIONS/v$num-macos"
  step "Archivage dans $dest"
  mkdir -p "$dest"
  for f in storm-app storm-editor storm storm-tools LICENSE.txt CREDITS.md THIRD-PARTY-NOTICES.txt; do [ -f "$BIN/$f" ] && cp "$BIN/$f" "$dest/" && echo "  $f"; done
  [ -n "$DMG" ] && cp "$DMG" "$dest/" && echo "  $(basename "$DMG")"
  [ -n "$SUITE" ] && cp "$SUITE" "$dest/" && echo "  $(basename "$SUITE")"
fi

min=$(( ($(date +%s) - START + 30) / 60 ))
echo
if [ "$OK" = 1 ]; then printf '%sTERMINÉ en %s min — %s%s\n' "$c_green" "$min" "$VERSION" "$c_off"
else printf '%sTERMINÉ en %s min avec des écarts d'"'"'empreinte — envoie la sortie à Claude%s\n' "$c_red" "$min" "$c_off"; exit 1; fi
