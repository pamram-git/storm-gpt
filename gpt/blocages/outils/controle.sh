#!/bin/sh
# Contrôle de la copie de storm-dbs. À lancer depuis la racine du dépôt storm-gpt.
# --calcul : dérive d'abord les valeurs de classe C (dbs-compute).
set -e
D=gpt/blocages/storm-dbs
cargo build --release -p storm-tools
T="${CARGO_TARGET_DIR:-target}/release/storm-tools"
[ "$1" = "--calcul" ] && "$T" dbs-compute "$D"
R=$(mktemp)
"$T" dbs-check "$D" > "$R" 2>&1 || true
echo "== Traductions"
grep -E "^\| en |périmée|^- en " "$R" || true
echo "== Erreurs (hors images, volontairement absentes de cette copie)"
N=$(sed -n 's/^error: \([0-9][0-9]*\) error(s).*/\1/p' "$R" | head -1)
I=$(grep -c 'image file "images/.*not found' "$R" || true)
grep -E '^[^|#]*\.toml[^ ]*: ' "$R" | grep -v 'image file "images/' || true
if [ -z "$N" ]; then echo "Contrôle interrompu :"; tail -20 "$R"; exit 1; fi
if [ "$N" -ne "$I" ]; then echo "$((N - I)) erreur(s) à corriger"; exit 1; fi
echo "aucune"
