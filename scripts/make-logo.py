"""Render the PulseLune mark as PNG and Windows icon assets (requires Pillow)."""
from pathlib import Path
from PIL import Image, ImageDraw

root = Path(__file__).resolve().parents[1] / "assets"
size = 1024
image = Image.new("RGBA", (size, size))
draw = ImageDraw.Draw(image)
draw.rounded_rectangle((32, 32, 992, 992), radius=208, fill="#091321")
mask = Image.new("L", image.size)
shape = ImageDraw.Draw(mask)
shape.ellipse((160, 152, 864, 856), fill=255)
shape.ellipse((400, 108, 1000, 728), fill=0)
image.paste("#38bdf8", (0, 0, size, size), mask)
draw = ImageDraw.Draw(image)
points = [(152, 556), (348, 556), (404, 468), (484, 664), (584, 392), (660, 556), (872, 556)]
draw.line(points, fill="#091321", width=68, joint="curve")
draw.line(points, fill="#4ade80", width=32, joint="curve")
image.resize((256, 256), Image.LANCZOS).save(root / "pulselune-mark.png")
image.save(root / "pulselune.ico", sizes=[(16, 16), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)])
