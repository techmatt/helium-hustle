"""514: cuts the Retirement page's banner from draw banner-1 (round retire_banner_r1, prompts.json
here): the band holding the base and its ground, whole width. Run from the repo root.

The draw's reference, refs/a1_retire.webp.png, is web/src/assets/scenes/a1_retire.webp saved as PNG
(not committed)."""

from PIL import Image

TOP, BOTTOM = 200, 620  # of the draw's 724 px

im = Image.open('art/retire_banner_r1/raw/banner-1.png').convert('RGB')
im = im.crop((0, TOP, im.width, BOTTOM))
im.save('web/src/assets/story/retire_banner.webp', quality=84, method=6)
print(im.size, im.getpixel((20, 20)))
