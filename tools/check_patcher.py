"""Windows smoke check. Only the just-built artifact and synthetic local project are used."""
import json
import subprocess
import sys
import tempfile
import zipfile
from pathlib import Path

portable = sys.argv[1:] == ["--portable"]
assert portable or len(sys.argv) == 1
exe = Path("target/verified" if portable else "target/debug", "kenrori-localize-patcher.exe").resolve()
fixture = Path("target/release" if portable else "target/debug", "examples/package_fixture.exe").resolve()
assert sys.platform == "win32"
with tempfile.TemporaryDirectory() as directory:
    tmp = Path(directory)
    project = subprocess.check_output([fixture, tmp], encoding="utf8").strip()
    out = tmp / "test.zip"
    subprocess.run([exe, "pack", tmp / "library.sqlite", project, "P1", "Gói kiểm thử MZ", out, "--rights"], check=True)
    with zipfile.ZipFile(out) as z:
        assert len(z.namelist()) == 4 and set(z.namelist()) == {
            "kenrori-localize-patcher.exe", "patch.json", "HUONG-DAN.txt", "CHANGELOG.txt"}
        assert z.read(exe.name) == exe.read_bytes()
        assert b"Sample" not in z.read("patch.json")
        assert "RPG Maker MZ" in z.read("HUONG-DAN.txt").decode()
        z.extractall(tmp / "package")
    game = tmp / "game"
    data = game / "data/System.json"
    original = data.read_bytes()
    for operation in ["install", "repair", "remove", "remove"]:
        subprocess.run([tmp / "package" / exe.name, operation, game], check=True)
        if operation == "remove":
            assert data.read_bytes() == original
        else:
            assert json.loads(data.read_bytes())["gameTitle"] == "Bản thử"
    Path("target/kenrori-localize-patcher-synthetic.zip").write_bytes(out.read_bytes())
    print("ZIP -> EXE -> install, repair, remove twice OK")
