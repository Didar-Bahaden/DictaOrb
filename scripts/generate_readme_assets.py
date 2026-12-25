"""Generate crisp dark-obsidian GitHub README visuals for DictaOrb from 3D animation frames."""

from pathlib import Path
from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parent.parent
ANIM_DIR = ROOT / "assets" / "animations"
OUT_DIR = ROOT / "assets" / "docs"
OUT_DIR.mkdir(parents=True, exist_ok=True)

BG_CANVAS = (11, 15, 23, 255)
BG_SURFACE = (18, 24, 36, 255)
BORDER_SUBTLE = (35, 46, 66, 255)
TEXT_PRIMARY = (241, 245, 249, 255)
TEXT_SECONDARY = (148, 163, 184, 255)

ACCENT_CYAN = (0, 229, 255)
ACCENT_EMERALD = (16, 185, 129)
ACCENT_AMBER = (245, 158, 11)

STATES = [
    ("idle", "Idle", "Press F8", ACCENT_CYAN),
    ("listening", "Listening", "Live audio", ACCENT_EMERALD),
    ("processing", "Thinking", "Whisper STT", ACCENT_AMBER),
    ("typing", "Typing", "Auto-input", ACCENT_EMERALD),
]


def load_font(size: int, bold: bool = False) -> ImageFont.FreeTypeFont | ImageFont.ImageFont:
    candidates = [
        r"C:\Windows\Fonts\segoeuib.ttf" if bold else r"C:\Windows\Fonts\segoeui.ttf",
        r"C:\Windows\Fonts\arialbd.ttf" if bold else r"C:\Windows\Fonts\arial.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf"
        if bold
        else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
    ]
    for path in candidates:
        if Path(path).exists():
            return ImageFont.truetype(path, size)
    return ImageFont.load_default()


def alpha_layer(base: Image.Image, draw_fn) -> Image.Image:
    """Draws RGBA primitives onto a transparent layer and properly alpha-composites onto base."""
    overlay = Image.new("RGBA", base.size, (0, 0, 0, 0))
    draw_fn(ImageDraw.Draw(overlay))
    return Image.alpha_composite(base, overlay)


def draw_pill(
    base: Image.Image,
    x: int,
    y: int,
    text: str,
    font: ImageFont.FreeTypeFont | ImageFont.ImageFont,
    color: tuple[int, int, int],
    pad_x: int = 14,
    height: int = 32,
) -> tuple[Image.Image, int]:
    probe = ImageDraw.Draw(base)
    bbox = probe.textbbox((0, 0), text, font=font)
    tw = bbox[2] - bbox[0]
    th = bbox[3] - bbox[1]
    pw = tw + pad_x * 2

    def _draw(d: ImageDraw.ImageDraw) -> None:
        d.rounded_rectangle(
            (x, y, x + pw, y + height),
            radius=height // 2,
            fill=(*color, 30),
            outline=(*color, 130),
            width=1,
        )
        tx = x + pad_x - bbox[0]
        ty = y + (height - th) // 2 - bbox[1]
        d.text((tx, ty), text, font=font, fill=(*color, 255))

    return alpha_layer(base, _draw), pw


def draw_orb_card(
    base: Image.Image,
    cx: int,
    cy: int,
    radius: int,
    frame_path: Path,
    accent: tuple[int, int, int],
    label: str,
    subtitle: str,
) -> Image.Image:
    def _halos(d: ImageDraw.ImageDraw) -> None:
        for pad, alpha in [(20, 14), (12, 24), (5, 42)]:
            r = radius + pad
            d.ellipse((cx - r, cy - r, cx + r, cy + r), fill=(*accent, alpha))
        d.ellipse((cx - radius, cy - radius, cx + radius, cy + radius), fill=(12, 16, 26, 250))

    out = alpha_layer(base, _halos)

    # 3D mascot frame clipped smoothly inside the disc
    frame = Image.open(frame_path).convert("RGBA")
    art_size = int(radius * 1.84)
    frame = frame.resize((art_size, art_size), Image.Resampling.LANCZOS)
    mask = Image.new("L", (art_size, art_size), 0)
    ImageDraw.Draw(mask).ellipse((0, 0, art_size, art_size), fill=255)
    out.paste(frame, (cx - art_size // 2, cy - art_size // 2), mask)

    def _ring_and_text(d: ImageDraw.ImageDraw) -> None:
        d.ellipse((cx - radius, cy - radius, cx + radius, cy + radius), outline=(*accent, 235), width=3)
        font_label = load_font(18, bold=True)
        font_sub = load_font(13, bold=False)
        lb = d.textbbox((0, 0), label, font=font_label)
        sb = d.textbbox((0, 0), subtitle, font=font_sub)
        d.text(
            (cx - (lb[2] - lb[0]) // 2, cy + radius + 18),
            label,
            font=font_label,
            fill=TEXT_PRIMARY,
        )
        d.text(
            (cx - (sb[2] - sb[0]) // 2, cy + radius + 44),
            subtitle,
            font=font_sub,
            fill=(*accent, 230),
        )

    return alpha_layer(out, _ring_and_text)


def build_banner() -> None:
    w, h = 1280, 420
    canvas = Image.new("RGBA", (w, h), BG_CANVAS)

    canvas = alpha_layer(
        canvas,
        lambda d: (
            d.ellipse((-120, -140, 560, 460), fill=(*ACCENT_CYAN, 20)),
            d.ellipse((760, -80, 1420, 500), fill=(*ACCENT_EMERALD, 16)),
        ),
    )
    canvas = alpha_layer(
        canvas,
        lambda d: d.rounded_rectangle(
            (16, 16, w - 16, h - 16),
            radius=24,
            fill=(14, 19, 30, 205),
            outline=BORDER_SUBTLE,
            width=2,
        ),
    )

    font_eyebrow = load_font(12, bold=True)
    font_title = load_font(62, bold=True)
    font_tag = load_font(20, bold=False)
    font_pill = load_font(13, bold=True)

    canvas, _ = draw_pill(canvas, 56, 58, "OPEN SOURCE  ·  WINDOWS", font_eyebrow, ACCENT_CYAN, pad_x=14, height=28)

    def _copy(d: ImageDraw.ImageDraw) -> None:
        d.text((54, 102), "DictaOrb", font=font_title, fill=TEXT_PRIMARY)
        d.text((56, 186), "Offline voice-to-text orb.", font=font_tag, fill=TEXT_SECONDARY)
        d.text((56, 218), "Speak anywhere. Types straight", font=font_tag, fill=TEXT_SECONDARY)
        d.text((56, 250), "into your cursor. Zero cloud.", font=font_tag, fill=TEXT_SECONDARY)

    canvas = alpha_layer(canvas, _copy)

    px = 56
    for text, color in [
        ("100% Local Whisper", ACCENT_CYAN),
        ("CUDA + CPU", ACCENT_EMERALD),
        ("Global F8", ACCENT_AMBER),
    ]:
        canvas, pw = draw_pill(canvas, px, 316, text, font_pill, color, pad_x=14, height=32)
        px += pw + 10

    start_x = 532
    spacing = 178
    cy = 186
    for idx, (folder, label, subtitle, accent) in enumerate(STATES):
        frame_path = ANIM_DIR / folder / "frame_04.png"
        canvas = draw_orb_card(canvas, start_x + idx * spacing, cy, 66, frame_path, accent, label, subtitle)

    out_path = OUT_DIR / "banner.png"
    canvas.convert("RGB").save(out_path, optimize=True)
    print(f"Saved {out_path} ({out_path.stat().st_size // 1024} KB)")


def build_states_gif() -> None:
    size = 340
    frames: list[Image.Image] = []
    radius = 108
    cx, cy = size // 2, 144

    for folder, label, subtitle, accent in STATES:
        for i in range(0, 12, 2):
            frame_path = ANIM_DIR / folder / f"frame_{i:02d}.png"
            canvas = Image.new("RGBA", (size, size), BG_CANVAS)
            canvas = alpha_layer(
                canvas,
                lambda d: d.rounded_rectangle(
                    (10, 10, size - 10, size - 10),
                    radius=24,
                    fill=BG_SURFACE,
                    outline=BORDER_SUBTLE,
                    width=2,
                ),
            )
            canvas = draw_orb_card(canvas, cx, cy, radius, frame_path, accent, label, subtitle)
            frames.append(canvas.convert("RGB").convert("P", palette=Image.Palette.ADAPTIVE, colors=128))

    out_path = OUT_DIR / "dictaorb-states.gif"
    frames[0].save(
        out_path,
        save_all=True,
        append_images=frames[1:],
        duration=110,
        loop=0,
        optimize=True,
    )
    print(f"Saved {out_path} ({out_path.stat().st_size // 1024} KB)")


def build_app_icon() -> None:
    size = 512
    cx = cy = size // 2
    radius = 224
    accent = ACCENT_CYAN

    canvas = Image.new("RGBA", (size, size), (0, 0, 0, 0))

    def _disc(d: ImageDraw.ImageDraw) -> None:
        d.ellipse((cx - radius - 14, cy - radius - 14, cx + radius + 14, cy + radius + 14), fill=(*accent, 52))
        d.ellipse((cx - radius, cy - radius, cx + radius, cy + radius), fill=(11, 16, 26, 255))

    canvas = alpha_layer(canvas, _disc)

    frame = Image.open(ANIM_DIR / "idle" / "frame_04.png").convert("RGBA")
    art_size = int(radius * 1.92)
    frame = frame.resize((art_size, art_size), Image.Resampling.LANCZOS)
    mask = Image.new("L", (art_size, art_size), 0)
    ImageDraw.Draw(mask).ellipse((0, 0, art_size, art_size), fill=255)
    clipped = Image.new("RGBA", (art_size, art_size), (0, 0, 0, 0))
    clipped.paste(frame, (0, 0), mask)
    art_layer = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    art_layer.paste(clipped, (cx - art_size // 2, cy - art_size // 2))
    canvas = Image.alpha_composite(canvas, art_layer)

    canvas = alpha_layer(
        canvas,
        lambda d: d.ellipse(
            (cx - radius, cy - radius, cx + radius, cy + radius),
            outline=(*accent, 245),
            width=16,
        ),
    )

    png_path = ROOT / "assets" / "icon.png"
    canvas.resize((256, 256), Image.Resampling.LANCZOS).save(png_path, optimize=True)

    ico_path = ROOT / "assets" / "icon.ico"
    canvas.save(
        ico_path,
        format="ICO",
        sizes=[(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)],
    )
    print(f"Saved {png_path} ({png_path.stat().st_size // 1024} KB)")
    print(f"Saved {ico_path} ({ico_path.stat().st_size // 1024} KB)")


if __name__ == "__main__":
    build_banner()
    build_states_gif()
    build_app_icon()
