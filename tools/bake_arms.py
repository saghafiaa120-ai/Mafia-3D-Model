"""Bake the credited Quaternius CC0 Poly Pizza GLBs (Sword, Claymore, Scope).

Run with a directory containing the unmodified source downloads named
`<public ID>.glb` (see `assets` below). Only vertices, normals, palettes and
indices are kept; source nodes, lighting and UVs are stripped.
"""
import sys
import struct
import json
import numpy as np
from pathlib import Path
def primitives(path):
    data=Path(path).read_bytes()
    size=struct.unpack_from('<I',data,12)[0]
    doc=json.loads(data[20:20+size])
    def values(i):
        a=doc['accessors'][i]
        buf=doc['bufferViews'][a['bufferView']]
        n={'SCALAR':1,'VEC3':3}[a['type']]
        return np.frombuffer(data,{5123:'<u2',5125:'<u4',5126:'<f4'}[a['componentType']],offset=28+size+buf.get('byteOffset',0)+a.get('byteOffset',0),count=a['count']*n).reshape(-1,n)
    for p in doc['meshes'][0]['primitives']:
        yield doc['materials'][p['material']]['name'],values(p['attributes']['POSITION']),values(p['attributes']['NORMAL']),values(p['indices']).reshape(-1,3)

# Calibration in bone space. Strip source nodes, lighting, UVs and unused components.
assets = {
    # Poly Pizza "Sword" and "Claymore": blades sit at the sabre guard and
    # reach z = -0.826, matching SWORD_TIP in src/actors.rs.
    'rapier': ('ajOJ2NLz5m', (16,32,-37.8), (0,.006,.151),
               dict(Steel=0x3c5061,LightSteel=0xaac7d2)),
    'claymore': ('BBhN1O6TOL', (15,23,-16.55), (0,.006,.212),
                 dict(LightRed=0xb3cad5,Red=0x435361)),
    # Poly Pizza "Scope": authored around (0, 0.121, -0.1825) in weapon-bone
    # space, recentred on each optic mount by `append_baked_scope`.
    'scope': ('Y9DSevnvGq', (21,21,-19), (0,.086,-.175),
              dict(Black=0x29343e,DarkMetal=0x566873,Glass=0x277674)),
}

def bake(name, source, scale, offset, palette):
    vertices, indices = {}, []
    for material,p,n,triangles in primitives(Path(sys.argv[1])/(source+'.glb')):
        if material not in palette:
            continue
        if name not in ('rapier','claymore'):
            p,n=p[:,[1,2,0]],n[:,[1,2,0]]
        p=p*scale+offset
        n=n/scale
        n/=np.maximum(np.linalg.norm(n,axis=1,keepdims=True),1e-8)
        # Quantise to 1/30000 m and weld identical vertices.
        precision = 30000
        packed = np.rint(p*precision).astype(int)
        normal = np.rint(n*127).astype(int)
        keys=[]
        for point,axis in zip(packed,normal):
            key=(*point,palette[material],*axis)
            if key not in vertices:
                vertices[key]=(len(vertices),axis.copy())
            keys.append(vertices[key][0])
        for tri in triangles:
            ids=[keys[i] for i in reversed(tri)]
            if len(set(ids))==3:
                indices.extend(ids)
    data=bytearray(struct.pack('<HH',len(vertices),len(indices)))
    for (x,y,z,c,*_),(_,axis) in vertices.items():
        axis=np.rint(axis*127/max(np.linalg.norm(axis),1)).astype(int)
        if not axis.any():
            axis[1]=127
        data.extend(struct.pack('<3h3b3B',*(round(v*30000/precision) for v in (x,y,z)),*axis,c>>16,(c>>8)&255,c&255))
    data.extend(np.asarray(indices,dtype='<u2').tobytes())
    (Path(__file__).resolve().parents[1]/'assets'/(name+'.bin')).write_bytes(data)
    print(name,len(vertices),len(indices)//3,len(data))

for name,spec in assets.items():
    bake(name,*spec)

