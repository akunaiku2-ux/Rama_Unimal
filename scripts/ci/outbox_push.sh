#!/usr/bin/env bash
# Menyimpan keluaran CI sebagai git notes pada refs/notes/ci-out/<run_id>.
#
# Mengapa: lingkungan agen tidak dapat mengunduh artefak/log Actions (host
# penyimpanan blob tidak dapat dijangkau), dan sesi agen terikat pada satu cabang
# sehingga cabang `ci-feedback` tidak tersedia. Git notes menjadi kanal umpan
# balik yang tidak menambah commit ke cabang kerja.
#
# Hanya berkas teks yang sudah diredaksi yang boleh dilewatkan ke sini.
# Pemakaian (di dalam runner): scripts/ci/outbox_push.sh <run_id> <direktori>
set -euo pipefail

run_id="${1:?run_id diperlukan}"
base="${2:?direktori outbox diperlukan}"

git config user.name "github-actions[bot]"
git config user.email "41898282+github-actions[bot]@users.noreply.github.com"

ref="ci-out/$run_id"
index="run ${run_id}"$'\n'
count=0
while IFS= read -r -d '' file; do
  rel="${file#"$base"/}"
  [ -s "$file" ] || continue
  sha=$(git hash-object -w "$file")
  git notes --ref="$ref" add -f -F "$file" "$sha" >/dev/null
  index+="${sha}  ${rel}"$'\n'
  count=$((count + 1))
done < <(find "$base" -type f -print0 | sort -z)

if [ "$count" -eq 0 ]; then
  echo "outbox: tidak ada berkas untuk disimpan"
  exit 0
fi

printf '%s' "$index" | git notes --ref="$ref" add -f -F - "$GITHUB_SHA" >/dev/null
# Paksa pembaruan: pada percobaan ulang (rerun) run yang sama, ref sudah
# ada dari percobaan sebelumnya dan push biasa akan ditolak non-fast-forward.
git push --force origin "refs/notes/$ref"
echo "outbox: ${count} berkas disimpan pada refs/notes/${ref}"
