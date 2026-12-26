"""Fit the project's credited head scan to the guard rig and bake a shared fabric atlas."""
import struct
import sys
from pathlib import Path
import numpy as np
from PIL import Image, ImageDraw

# Supply MakeHuman's CC0 base.obj and the two diffuse maps from its system pack.
source=Path(sys.argv[1])
root=Path(__file__).resolve().parents[1]
xyz=[]; tex=[]; vertices=[]; triangles=[]; lookup={}; group=""
for line in (source/"base.obj").read_text().splitlines():
    t=line.split()
    if not t: continue
    if t[0]=="v": xyz.append([float(a) for a in t[1:4]])
    elif t[0]=="vt": tex.append([float(a) for a in t[1:3]])
    elif t[0]=="g": group=t[1]
    elif t[0]=="f" and group=="body":
        corners=[tuple(int(s)-1 for s in a.split("/")[:2]) for a in t[1:]]
        if min(xyz[k][1] for k,_ in corners)<6.16: continue
        face=[]
        for key in corners:
            if key not in lookup: lookup[key]=len(vertices);vertices.append(key)
            face.append(lookup[key])
        triangles.extend((face[0],face[i],face[i+1]) for i in range(1,len(face)-1))
v=np.array([xyz[k] for k,_ in vertices]);v=(v-[0,7.284,0.50])*[-0.113,0.113,-0.113]+[0.,0.167,0.]
tc=np.array([tex[t] for _,t in vertices]);tc[:,1]=1.-tc[:,1]
tri=np.array(triangles);n=np.zeros_like(v)
norm=np.cross(v[tri[:,1]]-v[tri[:,0]],v[tri[:,2]]-v[tri[:,0]])
for i in range(3):np.add.at(n,tri[:,i],norm)
n/=np.maximum(np.linalg.norm(n,axis=1)[:,None],1e-8)
lo=np.maximum(0,tc.min(0)-0.002);hi=np.minimum(1,tc.max(0)+0.002)
atlas=Image.new("RGB",(1024,1024),"white")
for index,name in enumerate(["A.png","B.png"]):
    skin=Image.open(source/name).convert("RGB")
    bounds=(*tuple(lo*skin.size),*tuple(hi*skin.size))
    atlas.paste(skin.transform((512,512),Image.Transform.EXTENT,bounds,Image.Resampling.BICUBIC),(0,index*512))
tc=(tc-lo)/(hi-lo)*0.5
(root/"assets/watch-face.bin").write_bytes(struct.pack("<II",len(v),tri.size)+np.hstack([v,n,tc]).astype("<f4").tobytes()+tri.astype("<u2").tobytes())
rng=np.random.default_rng(945)
def noise(n):
    low=Image.fromarray(rng.integers(0,256,(n,n),dtype=np.uint8))
    return np.asarray(low.resize((512,512),Image.Resampling.BICUBIC)).astype(float)/255.
pattern=noise(12)*0.45+noise(32)*0.37+noise(89)*0.18
y,x=np.indices((512,512))
tones=np.array([[69,78,68],[102,111,91],[143,143,112],[173,161,124],[96,98,80]])
weave=(np.sin(x*2.7)*np.sin(y*2.1)*2.8+rng.normal(0,2.1,(512,512)))[:,:,None]
cloth=tones[np.digitize(pattern,[0.36,0.46,0.54,0.65])]+weave
for row in [0,512]:atlas.paste(Image.fromarray(np.uint8(np.clip(cloth,0,255))),(512,row))
ImageDraw.Draw(atlas).rectangle((1014,1014,1023,1023),fill="white")
atlas.save(root/"assets/watch-atlas.png",optimize=True)
print(len(v),"face vertices,",len(tri),"triangles")
