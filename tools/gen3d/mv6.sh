#!/bin/bash
# mv6.sh NAME SEED : as mv5, the open neck closed (fill 2)
T=$(cd "$(dirname "$0")" && pwd); M=$(dirname "$(git -C "$T" rev-parse --path-format=absolute --git-common-dir)"); cd "$M/build/gen3d"; PY=ComfyUI/.venv/bin/python; N=$1; s=$2
$PY gen.py $N-$s mv/v/$N-{front,left,back,right}.png --seed $s --res 1024 --fov 20 --fill ${3:-2} | grep -v default; blender -b --factory-startup -P view.py -- $PWD/out/$N-$s.glb $PWD/out/$N-$s.png 2>&1 | grep Error
