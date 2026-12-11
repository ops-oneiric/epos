"""Draw the Epos app icon: one droplet dividing in two (PLAN §4.2).

python3 design/icon/make_icon.py apps/ios/Epos/Assets.xcassets/AppIcon.appiconset/icon-1024.png
"""
import sys

import numpy as np
from PIL import Image

N = 1024
S = 4  # supersampling
n = N * S
y, x = np.mgrid[0:n, 0:n].astype(np.float32) / n

# Metaball field: two droplets with a liquid neck between them.
balls = [(0.40, 0.44, 0.205), (0.64, 0.60, 0.150)]
f = sum(r * r / ((x - cx) ** 2 + (y - cy) ** 2 + 1e-6) for cx, cy, r in balls)
inside = np.clip((f - 1.0) * 60.0, 0, 1)

# Aether gradient #7FA7FF → #B8A2FF along the diagonal, brighter toward the
# centre of each droplet (a lens-like surface).
t = np.clip((x + y) / 2, 0, 1)[..., None]
a = np.array([0x7F, 0xA7, 0xFF], np.float32)
b = np.array([0xB8, 0xA2, 0xFF], np.float32)
col = a * (1 - t) + b * t
depth = (1 - np.exp(-(np.maximum(f - 1.0, 0)) / 2.5))[..., None]
col = col * (1 - 0.35 * depth) + 255 * 0.35 * depth

# Specular highlight on the large droplet.
hl = np.exp(-(((x - 0.34) ** 2) / 0.003 + ((y - 0.36) ** 2) / 0.0015))[..., None]
col = col * (1 - 0.55 * hl) + 255 * 0.55 * hl

# Soft shadow under the droplets.
fs = sum(r * r / ((x - cx) ** 2 + (y - cy - 0.025) ** 2 + 1e-6) for cx, cy, r in balls)
shadow = np.clip((fs - 0.7) * 1.2, 0, 1)[..., None] * 0.10

bg = np.full((n, n, 3), 255, np.float32) * (1 - shadow)
m = inside[..., None]
img = bg * (1 - m) + col * m
out = Image.fromarray(np.clip(img, 0, 255).astype(np.uint8)).resize((N, N), Image.LANCZOS)
out.save(sys.argv[1])
