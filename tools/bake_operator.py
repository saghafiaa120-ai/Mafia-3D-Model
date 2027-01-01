"""Bake the supplied GLB into static, lit batches. Requires numpy and Pillow."""
import io
import json
import struct
from pathlib import Path
import numpy as np
from PIL import Image

root = Path(__file__).resolve().parents[1]
src = (root / "noir.glb").read_bytes()
length = struct.unpack_from("<I", src, 12)[0]
doc = json.loads(src[20:20+length])
data = src[28+length:]
out = io.BytesIO()
def u32(n):
    out.write(struct.pack("<I", n))
def view(i):
    v = doc["bufferViews"][i]
    start = v.get("byteOffset", 0)
    return data[start:start+v["byteLength"]]
def values(i):
    a = doc["accessors"][i]
    return np.frombuffer(view(a["bufferView"]), {5126:"<f4",5125:"<u4",5123:"<u2",5121:"u1"}[a["componentType"]], count=a["count"]*{"SCALAR":1,"VEC3":3,"VEC2":2}[a["type"]], offset=a.get("byteOffset",0)).reshape(a["count"], -1)
images = sorted({m["pbrMetallicRoughness"]["baseColorTexture"]["index"] for m in doc["materials"] if "baseColorTexture" in m["pbrMetallicRoughness"]})
u32(len(images))
for i in images:
    im = Image.open(io.BytesIO(view(doc["images"][i]["bufferView"]))).convert("RGBA")
    im.thumbnail((512,512))
    blob = io.BytesIO()
    im.save(blob, format="PNG")
    u32(len(blob.getvalue()))
    out.write(blob.getvalue())
parts = []
def visit(i, parent):
    node = doc["nodes"][i]
    assert not any(k in node for k in ("rotation","scale","translation"))
    matrix = parent @ np.array(node.get("matrix",np.eye(4).flatten())).reshape(4,4).T
    if "mesh" in node:
        for p in doc["meshes"][node["mesh"]]["primitives"]:
            at = p["attributes"]
            pos = values(at["POSITION"]) @ matrix[:3,:3].T + matrix[:3,3]
            normal = values(at["NORMAL"]) @ np.linalg.inv(matrix[:3,:3])
            normal /= np.maximum(1e-8,np.linalg.norm(normal,axis=1)[:,None])
            m = doc["materials"][p["material"]]["pbrMetallicRoughness"]
            color = np.array(m.get("baseColorFactor",[1,1,1,1]))[:3] ** (1/2.2)
            light = (.66 + .43*np.maximum(0,normal @ np.array([-.45,.65,.61])))[:,None]
            if doc["materials"][p["material"]].get("name") == "Polarized smoke lenses":
                # Bake a tinted studio reflection for the low-cost unlit portrait renderer.
                sky = np.clip((normal[:,1]+0.20)*1.25,0,1)[:,None]
                reflection = np.exp(-((normal[:,1]-0.18)/0.07)**2)[:,None]
                color = (np.array([0.048,0.072,0.086])+sky*np.array([0.12,0.17,0.19])
                         + reflection*np.array([0.08,0.091,0.09]))
            # Cool fill on the hat, shoulders and lapels, warm edge from the studio practical.
            edge = (1 - np.minimum(1, np.abs(normal[:, 2]))) ** 3
            cool = np.maximum(0, normal @ np.array([-.81,.52,-.27]))
            warm = np.maximum(0, normal @ np.array([.86,.46,-.22]))
            rim = edge[:,None] * (cool[:,None]*[.12,.19,.24] + warm[:,None]*[.19,.12,.06])
            rgb = np.clip((color*light+rim)*255,0,255).astype("u1")
            uv = values(at["TEXCOORD_0"]) if "TEXCOORD_0" in at else np.zeros((len(pos),2))
            tex = images.index(m["baseColorTexture"]["index"])+1 if "baseColorTexture" in m else 0
            idx = values(p["indices"]).flatten() if "indices" in p else np.arange(len(pos))
            parts.append((pos,uv,rgb,tex,idx))
    for child in node.get("children",[]): visit(child,matrix)
visit(0,np.eye(4))
allpos = np.vstack([p[0] for p in parts])
lo,hi = allpos.min(axis=0),allpos.max(axis=0)
origin = (lo+hi)/2
origin[1] = lo[1]
u32(len(parts))
for pos,uv,rgb,tex,idx in parts:
    u32(tex)
    u32(len(pos))
    u32(len(idx))
    packed = np.zeros(len(pos), dtype=[("p","<i2",3),("uv","<u2",2),("color","u1",3)])
    xyz = (pos-origin)*1.88/(hi[1]-lo[1])
    assert abs(xyz).max() < 2 and idx.max() < len(pos)
    packed["p"] = np.rint(xyz*16384)
    # Preserve tiled UVs outside [0,1] using a local domain per primitive.
    low = uv.min(axis=0)
    span = np.maximum(uv.max(axis=0)-low, 1e-6)
    out.write(struct.pack("<4f", *low, *(span/65535)))
    packed["uv"] = np.rint((uv-low)/span*65535)
    packed["color"] = rgb
    assert np.max(abs(packed["p"]/16384.-xyz)) <= 1/32768.
    assert np.max(abs(packed["uv"]*span/65535+low-uv)) < 0.00011
    out.write(packed.tobytes())
    out.write(idx.astype("<u2").tobytes())
(root/"assets/midnight.mesh").write_bytes(out.getvalue())
# Credits are maintained separately to preserve the full third-party notices.
print(len(parts),len(out.getvalue()),lo,hi)

