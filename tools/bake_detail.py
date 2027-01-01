"""Pack individual Poly Haven CC0 1K JPG maps (Pillow + numpy, offline).
Pass the directory containing <id>_{diff,nor_gl,arm}_1k.jpg files.
"""
from pathlib import Path
import sys
import numpy as np
from PIL import Image

def pack(name, side):
    def data(suffix):
        path = Path(sys.argv[1]) / f"{name}_{suffix}_1k.jpg"
        with Image.open(path) as source:
            assert source.size == (1024, 1024)
            return np.asarray(source.convert("RGB").resize((side, side), Image.Resampling.LANCZOS), dtype=float)
    diffuse = data("diff").mean(axis=2)
    normal, arm = data("nor_gl"), data("arm")
    # Keep XY slopes, relative albedo and roughness. Fold fine crevice AO into
    # albedo. Limit entropy for PNG without a runtime decompressor dependency.
    relief = (normal[:, :, :2] - 128) * 1.65 + 128
    value = 128 * diffuse / max(diffuse.mean(), 1) * (.65 + .35 * arm[:, :, 0] / 255)
    packed = np.dstack((relief, value, arm[:, :, 1]))
    quantized = (np.rint(packed / 8) * 8).clip(0, 255).astype("uint8")
    out = Path(__file__).resolve().parents[1] / "assets" / (name + ".png")
    Image.fromarray(quantized).save(out, optimize=True)
    print(name, out.stat().st_size, quantized.mean(axis=(0, 1)))

for material, size in [("asphalt_02", 256), ("concrete_wall_004", 256), ("leather_white", 128)]:
    pack(material, size)
