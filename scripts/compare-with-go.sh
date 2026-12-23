#!/usr/bin/env bash
# Compares quizmd's output for 1.x files (--syntax 1) with the Go
# reference, canvas-sync, for every fixture: the structured quiz (as JSON, since the two YAML writers quote
# differently) and every file of the QTI 1.2 and 2.1 packages, byte for byte.
#
#   scripts/compare-with-go.sh /path/to/canvas-sync-binary [fixture...]
#
# Build the reference with `go build ./cmd/canvas-sync` in its repository.
# Needs python3 with PyYAML for the YAML comparison. Exits non-zero when
# anything differs; differences are printed as unified diffs. A quiz the
# reference refuses to export is reported as REFUSED and is not a failure.
set -u
go_bin=${1:?usage: compare-with-go.sh <canvas-sync binary> [fixture...]}
shift
root=$(cd "$(dirname "$0")/.." && pwd)
fixtures=$root/tests/fixtures
rust_bin=$root/target/debug/quizmd
(cd "$root" && cargo build --quiet) || exit 2
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
flags=(--syntax 1 -C "$fixtures" --course-id 1 --file diagram=/courses/1/files/9/preview --var due=2026-12-10T23:59:00-07:00)
to_json='import json, sys, yaml; json.dump(yaml.safe_load(sys.stdin), sys.stdout, indent=1, sort_keys=True, ensure_ascii=False, default=lambda o: o.isoformat())'

if [ $# -eq 0 ]; then
    set -- "$fixtures"/*.quiz.md "$fixtures"/*.quiz.yml
fi
status=0
for quiz in "$@"; do
    name=$(basename "$quiz")
    if [[ $name == *.md ]]; then
        "$go_bin" -C "$fixtures" quiz build "$quiz" 2>"$work/go.err" | python3 -c "$to_json" >"$work/go.json"
        "$rust_bin" export "$quiz" --to canvas-yaml "${flags[@]}" 2>"$work/rust.err" | python3 -c "$to_json" >"$work/rust.json"
        if diff -u "$work/go.json" "$work/rust.json" >"$work/diff"; then
            echo "same      $name  structured quiz"
        else
            echo "DIFFERENT $name  structured quiz"; cat "$work/go.err" "$work/rust.err" "$work/diff"; status=1
        fi
    fi
    for version in 1.2 2.1; do
        rm -rf "$work/go" "$work/rust" "$work"/*.zip; mkdir "$work/go" "$work/rust"
        if ! "$go_bin" -C "$fixtures" quiz qti --version "$version" "$quiz" -o "$work/go.zip" 2>"$work/go/warnings.txt"; then
            # The reference refuses some quizzes that quizmd writes with a
            # warning (see docs/differences.md); show both sides.
            echo "REFUSED   $name  QTI $version by the reference: $(sed "s|.*$name: ||" "$work/go/warnings.txt")"
            "$rust_bin" export "$quiz" --to "qti-$version" "${flags[@]}" -o "$work/rust.zip" 2>&1 | sed "s|.*$name: |          quizmd: |"
            continue
        fi
        # The reference prints a warning as "warning: FILE: ..."; quizmd adds its code.
        "$rust_bin" export "$quiz" --to "qti-$version" "${flags[@]}" --base-url https://canvas.example.edu -o "$work/rust.zip" 2>&1 >/dev/null |
            sed -E 's/^(.*): warning\[[a-z-]+\]: /warning: \1: /' >"$work/rust/warnings.txt"
        (cd "$work/go" && unzip -qo ../go.zip 2>/dev/null)
        (cd "$work/rust" && unzip -qo ../rust.zip 2>/dev/null)
        if diff -ru "$work/go" "$work/rust" >"$work/diff"; then
            echo "same      $name  QTI $version ($(find "$work/rust" -name '*.xml' | wc -l) files, $(wc -l <"$work/rust/warnings.txt") warnings)"
        else
            echo "DIFFERENT $name  QTI $version"; cat "$work/diff"; status=1
        fi
    done
done
exit $status
