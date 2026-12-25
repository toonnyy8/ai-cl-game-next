#!/bin/bash
# batch.sh PREFIX front.png left.png "seed rot" ... : generate, picture, one sheet out/PREFIX-seeds.png
T=$(cd "$(dirname "$0")" && pwd); M=$(dirname "$(git -C "$T" rev-parse --path-format=absolute --git-common-dir)"); cd "$M/build/gen3d"; p=$1; f=$2; l=$3; shift 3; PY=ComfyUI/.venv/bin/python; r=()
for a in "$@"; do set -- $a; n=$p-$1-$2; if [ "$l" = - ]; then $PY gen.py $n $f --seed $1; else $PY gen.py $n $f $l --rot $2 --seed $1; fi | grep -v default
blender -b --factory-startup -P view.py -- $PWD/out/$n.glb $PWD/out/$n.png 2>&1 | grep -E "Error"; r+=(out/$n.png); done
montage "${r[@]}" -tile 1x -geometry 1500x+0+2 out/$p-seeds.png
