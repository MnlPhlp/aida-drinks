"""Add the service worker with its precache list to a finished web build. Usage: finish_build.py <build dir>"""
import hashlib
import json
import pathlib
import sys

root = pathlib.Path(sys.argv[1])
files = sorted(p for p in root.rglob("*") if p.is_file() and p.name != "sw.js")
assert any(p.suffix == ".wasm" for p in files), f"no wasm in {root}"

template = (pathlib.Path(__file__).parent / "sw.js").read_text(encoding="utf8")
assert "__VERSION__" in template and "[/*FILES*/]" in template

digest = hashlib.sha256(template.encode())
for path in files:
    digest.update(path.relative_to(root).as_posix().encode() + b"\0" + path.read_bytes())
version = digest.hexdigest()[:12]

urls = ["./" if p == root / "index.html" else "./" + p.relative_to(root).as_posix() for p in files]
text = template.replace("__VERSION__", version).replace("[/*FILES*/]", json.dumps(urls))
(root / "sw.js").write_text(text, encoding="utf8")
print(f"sw.js: {len(urls)} files, {sum(p.stat().st_size for p in files) // 1024} KiB, version {version}")
