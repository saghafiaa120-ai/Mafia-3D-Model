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
            rgb = np.clip(color*light*255,0,255).astype("u1")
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
    packed = np.zeros(len(pos), dtype=[("p","<f4",3),("uv","<f4",2),("color","u1",3)])
    packed["p"] = (pos-origin)*1.88/(hi[1]-lo[1])
    packed["uv"], packed["color"] = uv,rgb
    out.write(packed.tobytes())
    out.write(idx.astype("<u2").tobytes())
(root/"assets/midnight.mesh").write_bytes(out.getvalue())
(root/"assets/CREDITS.txt").write_text("Midnight, supplied noir.glb. Static geometry transformed and lighting baked for Night Frequency.\n"+doc["asset"]["copyright"]+"\n"+"\n".join(doc["asset"]["extras"]["sources"])+"\nhttps://creativecommons.org/licenses/by/3.0/\n"+'Guard faces: MakeHuman CC0 base mesh, fitted and cropped to the head; young_lightskinned_male_diffuse and middleage_darkskinned_male_diffuse. Sources: https://github.com/makehumancommunity/makehuman/blob/master/makehuman/data/3dobjs/base.obj and https://static.makehumancommunity.org/assets/assetpacks/makehuman_system_assets.html .\nWeapon finishes: ambientCG Metal 011 and Metal 028 (CC0), packed from color, normal and roughness maps. https://ambientcg.com/view?id=Metal011 and https://ambientcg.com/view?id=Metal028\nOrdnance materials: Green Metal Rust and Hessian 230, Poly Haven (CC0), cropped and packed into armory.png. https://polyhaven.com/a/green_metal_rust and https://polyhaven.com/a/hessian_230\n')
print(len(parts),len(out.getvalue()),lo,hi)

