#!/usr/bin/env bash
# Compiles what `quizmd export --to typst` and `--to latex` write, with and
# without --solutions, for every example quiz: the valid conformance
# examples, those of examples/, and the 1.x fixtures after `quizmd migrate`.
#
#   nix develop path:. -c scripts/compile-papers.sh [out-dir]
#
# The flake provides typst (with the mitex package) and pdflatex. The PDFs
# and the logs are left in out-dir (default: target/papers). Exits non-zero
# when anything fails to compile.
set -u
root=$(cd "$(dirname "$0")/.." && pwd)
out=${1:-$root/target/papers}
bin=$root/target/debug/quizmd
(cd "$root" && cargo build --quiet) || exit 2
rm -rf "$out"; mkdir -p "$out/migrated"

# The 1.x fixtures, migrated; their includes are question files beside them.
cp -r "$root/tests/fixtures/." "$out/migrated/"
for f in $(cd "$out/migrated" && find . -name '*.quiz.md' -o -name '*.question.md'); do
    "$bin" migrate --write "$out/migrated/$f" 2>"$out/migrate.err" || { echo "MIGRATE FAILED $f"; cat "$out/migrate.err"; }
done

# markdown.quiz.md names an image the fixtures do not hold: one pixel.
mkdir -p "$out/migrated/img"
base64 -d >"$out/migrated/img/x.png" <<<'iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNkYPhfDwAChwGA60e6kgAAAABJRU5ErkJggg=='

status=0
compile() { # quiz, name
    local quiz=$1 name=$2 dir
    dir=$(dirname "$quiz")
    for key in "" "--solutions"; do
        local base=$name${key:+-key}
        for format in typst latex; do
            local ext=tex; [ $format = typst ] && ext=typ
            # Beside the quiz, so that the images it names are found.
            local src=$dir/.paper-$base.$ext
            # shellcheck disable=SC2086
            if ! "$bin" export "$quiz" --to $format $key ${extra:-} --var due=2026-12-10T23:59:00-07:00 --file diagram=img/x.png -o "$src" 2>"$out/$base.$format.err"; then
                echo "EXPORT FAILED $base $format"; cat "$out/$base.$format.err"; status=1; continue
            fi
            if [ $format = typst ]; then
                typst compile "$src" "$out/$base.typst.pdf" >"$out/$base.typst.log" 2>&1
            else
                (cd "$dir" && pdflatex -interaction=nonstopmode -halt-on-error -output-directory "$out" -jobname "$base.latex" "$(basename "$src")" >"$out/$base.latex.stdout" 2>&1)
            fi
            if [ $? -eq 0 ] && [ -s "$out/$base.$format.pdf" ]; then
                echo "compiled  $base  $format"
            else
                echo "FAILED    $base  $format"; status=1
                if [ $format = typst ]; then head -30 "$out/$base.typst.log"; else grep -A6 '^!' "$out/$base.latex.stdout" | head -30; fi
            fi
            mv "$src" "$out/$base.$ext"
        done
    done
}
for quiz in "$root"/tests/conformance/valid/*.quiz.md; do compile "$quiz" "$(basename "$quiz" .quiz.md)"; done
for quiz in "$root"/examples/*/*.quiz.md; do compile "$quiz" "example-$(basename "$quiz" .quiz.md)"; done
# Every built-in style, with a heading's fields and a shuffle.
for style in exam compact; do
    look="--style $style --seed 7 --field course=CS_101&{} --field term=Fall --field date=2026-12-10 --field instructor=A.B."
    for quiz in "$root"/examples/*/*.quiz.md "$root"/tests/conformance/valid/types.quiz.md; do
        extra=$look compile "$quiz" "$style-$(basename "$quiz" .quiz.md)"
    done
done
for quiz in "$out"/migrated/*.quiz.md; do compile "$quiz" "migrated-$(basename "$quiz" .quiz.md)"; done
rm -f "$out"/*.aux "$out"/*.out
exit $status
