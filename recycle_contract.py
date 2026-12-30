"""Synthetic recycle contract. Run after build.cmd from the x64 VS prompt.
No Explorer, real recycle call, real settings or user archive is involved.
Only the result predicate and managed interpretation are under test.
"""
from pathlib import Path
import json
import os
import shutil
import subprocess
import tempfile
import zipfile

src = Path(__file__).resolve().parent


def main(work):
    def build(*args):
        subprocess.run(args, cwd=work, check=True, timeout=60)

    for n in ("HirakuCore.dll", "7z.dll"):
        shutil.copyfile(src / "bin" / n, work / n)
    # Compile the exact expression used after ITransferSource::RecycleItem.
    bridge = (src / "bridge.cpp").read_text(encoding="utf-8-sig")
    start = bridge.index(" ok=", bridge.index("HRESULT hr=ok?transfer->RecycleItem"))
    stmt = bridge[start:bridge.index(";", start) + 1]
    assert "hr==" in stmt and "moved" in stmt
    native = """#include <windows.h>
#include <sherrors.h>
extern "C" __declspec(dllexport) int verdict(HRESULT hr,int hasItem) {
 void* moved=hasItem?&hr:nullptr;
 bool ok=false;
""" + stmt + "\n return ok?1:0;\n}\n"
    (work / "verdict.cpp").write_text(native, encoding="ascii")
    build("cl", "/nologo", "/LD", "/MT", "verdict.cpp")

    def read(name):
        return (src / name).read_text(encoding="utf-8-sig")

    # Intercept the only CLI handoff. Replace OS observations with test inputs.
    cli = read("Cli.cs")
    a, b = cli.index(' [DllImport("HirakuCore.dll"'), cli.index(" sealed class Item")
    cli = cli[:a] + ''' [DllImport("verdict.dll")]
 static extern int verdict(int hr,int hasItem);
''' + cli[b:]
    a, b = cli.index(" static int Move("), cli.index(" static string Display(")
    cli = cli[:a] + ''' static int Move(string src,int n,uint[] id){
  return verdict(int.Parse(Environment.GetEnvironmentVariable("TEST_HR")),
                 int.Parse(Environment.GetEnvironmentVariable("TEST_ITEM")));
 }
''' + cli[b:]
    assert "recycle_quiet" not in cli and "verdict(int.Parse" in cli
    gui = read("Ui.cs")
    a, b = gui.index(" static bool BinReceipt("), gui.index(" public static bool Local(")
    gui = gui[:a] + ''' static bool BinReceipt(FileStream lease,string src,uint[] id){
  return Environment.GetEnvironmentVariable("TEST_RECEIPT")=="1";
 }
 static bool SourceGone(string src){return Environment.GetEnvironmentVariable("TEST_GONE")=="1";}
''' + gui[b:]
    (work / "Ui.cs").write_text(gui, encoding="utf-8-sig")
    (work / "Cli.cs").write_text(cli, encoding="utf-8-sig")
    csc = Path(os.environ["WINDIR"]) / "Microsoft.NET/Framework64/v4.0.30319/csc.exe"
    build(csc, "/nologo", "/platform:x64", "/target:winexe", "/out:Dadbazip.exe",
          "/r:System.Security.dll", "Ui.cs",
          *(src / n for n in ("Design.cs", "Preferences.cs", "Meter.cs", "Shell.cs")))
    build(csc, "/nologo", "/platform:x64", "/out:Contract.exe",
          "/r:Dadbazip.exe", "/r:System.Web.Extensions.dll", "Cli.cs")
    fixture = work / "fixture.zip"
    with zipfile.ZipFile(fixture, "x") as z:
        z.writestr("ok.txt", b"fixture")
    original = fixture.read_bytes()
    (work / "Hiraku.settings").write_text("Open=0\nRecycle=1\n", encoding="utf-8")
    # 0x00270008 is COPYENGINE_S_DONT_PROCESS_CHILDREN, observed on single files.
    cases = [(0, 1, 1, 1, 0), (0x270008, 1, 1, 1, 0),
             (0x270008, 0, 1, 1, 7), (0x270008, 1, 0, 1, 7),
             (0x270008, 1, 1, 0, 7), (1, 1, 1, 1, 7), (-2147467259, 0, 0, 0, 7)]
    for i, (hr, item, receipt, gone, code) in enumerate(cases):
        env = dict(os.environ, TEST_HR=str(hr), TEST_ITEM=str(item),
                   TEST_RECEIPT=str(receipt), TEST_GONE=str(gone))
        out = work / str(i)
        out.mkdir()
        p = subprocess.run([work / "Contract.exe", "extract", "--to", out, "--recycle", fixture],
                           cwd=work, env=env, check=False, stdin=subprocess.DEVNULL,
                           capture_output=True, timeout=20, creationflags=subprocess.CREATE_NO_WINDOW)
        result = json.loads(p.stdout)
        row, = result["items"]
        assert p.returncode == result["exitCode"] == code and result["schema"] == 1
        assert result["status"] == row["status"] == ("ok" if not code else "warning")
        assert result["error"] == row["error"] == (None if not code else "recycle_failed_retained")
        assert row["recycled"] is (code == 0) and row["staging"] is None
        assert row["output"] == "fixture" and (out / "fixture/ok.txt").read_bytes() == b"fixture"
        assert fixture.read_bytes() == original
        print("PASS mocked Shell", hex(hr & 0xffffffff), item, receipt, gone, code, row["status"], row["recycled"])


if __name__ == "__main__":
    if os.name != "nt" or not __debug__:
        raise SystemExit("Use Python 3 on Windows with assertions enabled.")
    with tempfile.TemporaryDirectory(prefix="dbz-test-") as folder:
        main(Path(folder).resolve())
