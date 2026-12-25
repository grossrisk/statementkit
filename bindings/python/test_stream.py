"""Session vector test: shared vectors from tests/vectors/."""
import json
import pathlib
import sys
from decimal import Decimal

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from statementkit import Session  # noqa: E402

ROOT = pathlib.Path(__file__).resolve().parents[2]
VECTORS = ROOT / "tests" / "vectors"

manifest = json.loads((VECTORS / "manifest.json").read_text(encoding="utf-8"))
for name in manifest["session"]:
    vec = json.loads((VECTORS / name).read_text(encoding="utf-8"))
    files = [(VECTORS / f).resolve() for f in vec["files"]]
    with Session(vec["targets"]) as s:
        for f in files:
            s.feed(f.read_bytes())
            s.end_file()
        text = s.report()
        for frag in vec["expect"]:
            assert frag in text, f"{name}: missing fragment {frag[:60]!r}"
        parsed = s.report_json()
        assert parsed["files"] == len(files)

# numeric literals must survive as exact decimals
vec = json.loads((VECTORS / "stream.json").read_text(encoding="utf-8"))
with Session(vec["targets"]) as s:
    for f in vec["files"]:
        s.feed((VECTORS / f).resolve().read_bytes())
        s.end_file()
    rr = next(v for k, v in s.report_json()["targets"].items()
              if k.startswith("risk-ratios"))
    rec = rr["series"][0]
    assert isinstance(rec["sharpe_annualized"], Decimal), rec
    assert rec["sharpe_annualized"] == Decimal("5.802721"), rec

# unknown target carries the ABI message
try:
    Session(["nope"])
    raise AssertionError("unknown target accepted")
except Exception as e:
    assert "unknown targets: nope" in str(e), e

print("python session vectors ok")
