"""Adds bloom to the world rendered by scene.py: python brand/glow.py world.png ui/lobby-night.webp"""
import sys
import numpy as np
from PIL import Image, ImageFilter

a = np.asarray(Image.open(sys.argv[1]).convert('RGB')).astype(float) / 255
a = a ** .86
bright = Image.fromarray((np.clip((a - .55) * 1.6, 0, 1) * 255).astype('uint8'))
glow = sum(np.asarray(bright.filter(ImageFilter.GaussianBlur(r))).astype(float) / 255 * k for r, k in ((8, .4), (28, .45), (80, .5)))
Image.fromarray(((1 - (1 - a) * (1 - np.clip(glow, 0, 1))) * 255).astype('uint8')).save(sys.argv[2], quality=86, method=6)
