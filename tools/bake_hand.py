"""Bake the Amazon MIT WebXR generic-hand right.glb. Requires numpy.

Usage: python tools/bake_hand.py path/to/right.glb
See assets/CREDITS.txt for source, license and exact revision.
"""
import hashlib
import json
from pathlib import Path
import struct
import sys

import numpy as np

source = Path(sys.argv[1]).read_bytes()
if hashlib.sha256(source).hexdigest() != "291790c14f7f88a7f9bd35330c47392ed8e8d395ae6728f4bb7089f1bc1f2b96":
    raise ValueError("Expected the credited WebXR generic-hand right.glb")
end = 20 + struct.unpack_from("<I", source, 12)[0]
doc = json.loads(source[20:end])


def accessor(index):
    item = doc["accessors"][index]
    view = doc["bufferViews"][item["bufferView"]]
    offset = end + 8 + view.get("byteOffset", 0) + item.get("byteOffset", 0)
    dtype = {5126: "<f4", 5121: "B", 5123: "<u2"}[item["componentType"]]
    return np.frombuffer(source[offset:offset+view["byteLength"]], dtype).reshape(item["count"], -1)


p, normal, _, joints, weights, indices, inverse = map(accessor, range(7))
bind = np.linalg.inv(inverse.reshape(-1, 4, 4).transpose(0, 2, 1))[:, :3, 3]
# X is dorsal, Y points to the index side, -Z follows the middle finger.
axes = np.array([[1, 0, 0], [0, 0, -1], [0, 1, 0]])
origin = [.031, .0558, .009]
p = (p - origin) @ axes.T
normal = normal @ axes.T
bind = (bind - origin) @ axes.T
# Keep the full thumb and three moving segments on each finger. The four
# stationary metacarpals share the palm. Tip markers have no children.
moving = [0, 1, 2, 3, 6, 7, 8, 11, 12, 13, 16, 17, 18, 21, 22, 23]
remap = np.zeros(25, dtype=int)
remap[moving] = np.arange(16)
remap[[4, 9, 14, 19, 24]] = [3, 6, 9, 12, 15]
skin = np.zeros((len(p), 16))
np.add.at(skin, (np.arange(len(p))[:, None], remap[joints]), weights)
ids = np.argsort(-skin, axis=1)[:, :4]
blend = np.take_along_axis(skin, ids, axis=1)
assert np.allclose(blend.sum(axis=1), 1)
blend = np.rint(blend * 255).astype(int)
blend[:, 0] += 255 - blend.sum(axis=1)
# UV seams disappear under the leather projection. Weld only identical
# position, normal and skin data and keep the original triangle order.
records = {}
lookup = []
for pos, n, bones, w in zip(p, normal, ids, blend):
    record = struct.pack("<3h3b8B", *np.rint(pos*10000).astype(int),
                         *np.rint(n*127).astype(int), *bones, *w)
    lookup.append(records.setdefault(record, len(records)))
data = struct.pack("<HH", len(records), indices.size)
data += np.rint(bind[moving]*10000).astype("<i2").tobytes()
data += b"".join(records) + np.array(lookup, dtype="<u2")[indices].tobytes()
(Path(__file__).resolve().parents[1] / "assets/hand.bin").write_bytes(data)
print(len(records), "vertices", indices.size // 3, "triangles", len(data), "bytes")
