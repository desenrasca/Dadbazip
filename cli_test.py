"""Synthetic CLI tests. On Windows run py -3 cli_test.py bin with a trusted build."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import zipfile


def main(bin_dir, root):
    app, out, other = (root / n for n in ("app", "out", "other"))
    for folder in (app, out, other):
        folder.mkdir()
    for name in ("Dadbazip.Cli.exe", "Dadbazip.exe", "HirakuCore.dll", "7z.dll"):
        shutil.copyfile(bin_dir / name, app / name)
    exe = app / "Dadbazip.Cli.exe"
    config = app / "Hiraku.settings"

    def run(code, *args):
        before = config.read_bytes()
        proc = subprocess.run(
            [str(exe), *map(str, args)], cwd=app, timeout=30,
            stdin=subprocess.DEVNULL, capture_output=True,
            creationflags=subprocess.CREATE_NO_WINDOW,
        )
        assert config.read_bytes() == before and not proc.stderr
        assert proc.returncode == code, (args[0], proc.returncode, code)
        raw = proc.stdout.decode("utf-8")
        data = json.loads(raw)
        assert data["schema"] == 1 and data["exitCode"] == code
        assert all(not item["recycled"] for item in data.get("items") or [])
        if "--full-path" not in args:
            assert str(root).casefold() not in json.dumps(data, ensure_ascii=False).replace("\\\\", "\\").casefold()
        print("PASS", args[0], code, data["error"] or "ok")
        return data

    def archive(name, *entries):
        path = root / (name + ".zip")
        with zipfile.ZipFile(path, "w") as z:
            for entry in entries:
                z.writestr(entry, b"fixture")
        return path

    good = archive("sample", "item.txt")
    escape = archive("escape", "../outside.txt")
    duplicate = archive("duplicate", "file.txt", "FILE.TXT")
    last = archive("last", "item.txt")
    originals = {p: p.read_bytes() for p in (good, escape, duplicate, last)}
    settings = f"Open=1\nRecycle=0\nPath={out}|資料\nPath={other}\n"
    config.write_text(settings, encoding="utf-8")
    dest = run(0, "destinations")["destinations"]
    assert len(dest) == 2 and len({d["id"] for d in dest}) == 2
    assert all(set(d) == {"id", "name"} for d in dest)
    unnamed = next(d for d in dest if not d["name"])
    assert any(d["name"] == "資料" for d in dest)

    run(2, "extract", "--unknown", good)
    run(3, "extract", "--to", root / "missing", good)
    run(3, "extract", "--name", "missing", good)
    for bad in (escape, duplicate):
        run(4, "extract", "--to", out, bad)
        assert not list(out.iterdir()) and not list(root.rglob("outside.txt"))

    occupied = out / "sample"
    occupied.mkdir()
    marker = occupied / "item.txt"
    marker.write_bytes(b"original")
    item = run(0, "extract", "--name", "資料", good)["items"][0]
    assert item["status"] == "ok" and item["output"] == "sample (1)"
    assert (out / item["output"] / "item.txt").read_bytes() == b"fixture"
    item = run(0, "extract", "--id", unnamed["id"], "--full-path", good)["items"][0]
    assert Path(item["output"]) == other / "sample"
    assert (other / "sample" / "item.txt").read_bytes() == b"fixture"

    batch = run(4, "extract", "--to", out, good, escape, last)
    assert batch["status"] == "partial"
    assert [i["status"] for i in batch["items"]] == ["ok", "error", "skipped"]
    assert not (out / "last").exists() and not list(root.rglob("outside.txt"))
    config.write_text(settings.replace(f"Path={other}\n", f"Path={other}|資料\n"),
                      encoding="utf-8")
    run(3, "extract", "--name", "資料", last)
    assert not list(root.rglob("last"))
    assert marker.read_bytes() == b"original"
    assert all(p.read_bytes() == original for p, original in originals.items())


if __name__ == "__main__":
    if os.name != "nt" or len(sys.argv) != 2 or not __debug__:
        raise SystemExit("Windows required. Run py -3 cli_test.py PATH_TO_TRUSTED_BIN")
    with tempfile.TemporaryDirectory(prefix="dbz-") as temp:
        main(Path(sys.argv[1]).resolve(strict=True), Path(temp).resolve())
