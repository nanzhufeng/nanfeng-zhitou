"""Independent ReportLab producer: CJK CID/CMap text, ASCII, mixed empty page, and fully empty PDF."""
import json
import sys
import zlib
from pathlib import Path
from reportlab.pdfgen import canvas
from reportlab.pdfbase import pdfmetrics
from reportlab.pdfbase.cidfonts import UnicodeCIDFont
from reportlab.lib.utils import ImageReader
from PIL import Image

output = Path(sys.argv[1]).resolve()
output.mkdir(parents=True, exist_ok=True)
pdfmetrics.registerFont(UnicodeCIDFont("STSong-Light"))
pages = ["中文研究报告\n利润与风险：仅作隔离测试。", "第二页原文\n独立生成器代表样本。"]
document = canvas.Canvas(str(output / "reportlab-cjk.pdf"), pageCompression=1, invariant=1)
for text in pages:
    document.setFont("STSong-Light", 12)
    for number, line in enumerate(text.split("\n")):
        document.drawString(72, 720 - number * 24, line)
    document.showPage()
document.save()
mixed = canvas.Canvas(str(output / "reportlab-mixed-image.pdf"), pageCompression=1, invariant=1)
mixed.setFont("STSong-Light", 12)
mixed.drawString(72, 720, "文字层与图片页分开")
mixed.showPage()
mixed.drawImage(ImageReader(Image.new("RGB", (8, 8), (190, 190, 190))), 72, 620, width=80, height=80)
mixed.showPage()
mixed.save()
for name, empty in [("reportlab-ascii.pdf", False), ("reportlab-no-text.pdf", True)]:
    document = canvas.Canvas(str(output / name), pageCompression=1, invariant=1)
    for line in ["Independent ReportLab page one", "Independent ReportLab page two"]:
        if not empty:
            document.setFont("Helvetica", 12)
            document.drawString(72, 720, line)
        document.showPage()
    document.save()
(output / "expected.json").write_text(json.dumps({"producer": "ReportLab 4.4.9", "cjk_pages": pages, "ascii_pages": ["Independent ReportLab page one", "Independent ReportLab page two"], "mixed_pages": ["文字层与图片页分开", ""]}, ensure_ascii=False), encoding="utf-8")
# Independent valid classic PDF with a tiny Flate input expanding to 256MiB.
# Generate incrementally; the fixture producer itself never allocates the expanded stream.
encoder = zlib.compressobj()
compressed = encoder.compress(b"BT /F1 12 Tf (Do not return partial text) Tj ET\n")
block = b" " * 1_048_576
for _ in range(256):
    compressed += encoder.compress(block)
compressed += encoder.flush()
objects = [b"<< /Type /Catalog /Pages 2 0 R >>", b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>", b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Resources << /Font << /F1 4 0 R >> >> /Contents 5 0 R >>", b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>", f"<< /Length {len(compressed)} /Filter /FlateDecode >>\nstream\n".encode() + compressed + b"\nendstream"]
raw = b"%PDF-1.4\n"
offsets = []
for index, obj in enumerate(objects, 1):
    offsets.append(len(raw))
    raw += f"{index} 0 obj\n".encode() + obj + b"\nendobj\n"
cross_reference = len(raw)
raw += b"xref\n0 6\n0000000000 65535 f \n" + b"".join(f"{at:010d} 00000 n \n".encode() for at in offsets)
raw += f"trailer\n<< /Size 6 /Root 1 0 R >>\nstartxref\n{cross_reference}\n%%EOF\n".encode()
(output / "expansion-bomb.pdf").write_bytes(raw)
print(json.dumps({"producer": "ReportLab 4.4.9", "files": {p.name: p.stat().st_size for p in output.iterdir() if p.is_file()}}))
