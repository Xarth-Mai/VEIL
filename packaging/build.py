"""Build and inspect a local x64 MSI using msitools on Linux."""

from pathlib import Path
from shutil import copyfile
from subprocess import check_output, run
from tempfile import TemporaryDirectory
from zipfile import ZIP_DEFLATED, ZipFile
import hashlib
import json
import sys


def require(condition, message):
    if not condition:
        raise SystemExit(message)


def inspect_package(package, stage, names):
    def info(*args):
        return check_output(["msiinfo", *args], text=True)

    def rows(table):
        return [line.split("\t") for line in info("export", package, table).splitlines()[3:]]

    require("Template: x64;" in info("suminfo", package), "Expected an x64 package")
    props = dict(rows("Property"))
    require(props["ALLUSERS"] == "1" and props["ProductName"] == "VEIL", "Unexpected install scope")
    for table in ("CustomAction", "ServiceInstall", "ServiceControl", "Environment", "Registry", "RemoveFile"):
        require(not rows(table), f"Unexpected changes in {table}")
    sequence = {action: int(order) for action, _, order in rows("InstallExecuteSequence")}
    for action in ("InstallFiles", "RemoveFiles", "RegisterProduct", "RemoveExistingProducts"):
        if action in sequence or action != "RemoveExistingProducts":
            require(sequence["InstallInitialize"] < sequence[action] < sequence["InstallFinalize"],
                    f"Action outside the transaction: {action}")
    components = rows("Component")
    require(len(components) == len(names) and all(int(row[3]) & 256 for row in components),
            "Missing or non-x64 component")
    shortcuts = rows("Shortcut")
    require(len(shortcuts) == 1 and shortcuts[0][1:5] == ["ProgramMenuFolder", "VEIL", "Desktop", "Veil"],
            "Unexpected Start menu registration")
    expected = {f"VEIL/{name}" for name in names}
    entries = check_output(["msiextract", "-l", package], text=True).splitlines()
    require(sorted(entries) == sorted(expected), "Unexpected package payload")
    out = stage / "extracted"
    run(["msiextract", "-C", out, package], check=True)
    for name in names:
        require((out / "VEIL" / name).read_bytes() == (stage / name).read_bytes(),
                f"Payload mismatch: {name}")


def build(source, destination):
    repo = Path(__file__).resolve().parents[1]
    names = ["veil.exe", "Veil.Desktop.exe"]
    destination.mkdir(parents=True, exist_ok=True)
    with TemporaryDirectory(dir=destination) as temp:
        stage = Path(temp).resolve()
        for name in names:
            path = source / name
            with path.open("rb") as exe:
                require(exe.read(2) == b"MZ", f"Invalid executable: {name}")
                exe.seek(60)
                exe.seek(int.from_bytes(exe.read(4), "little"))
                require(exe.read(6) == b"PE\0\0d\x86", f"Expected AMD64: {name}")
            copyfile(path, stage / name)
        collector = hashlib.sha256((stage / "veil.exe").read_bytes()).hexdigest().upper()
        require(collector.encode("ascii") in (stage / "Veil.Desktop.exe").read_bytes(),
                "Desktop was published for a different collector")
        copyfile(Path(__file__).with_name("Veil.wxs"), stage / "Veil.wxs")
        package = stage / "Veil.msi"
        run(["wixl", "-a", "x64", "-o", package, "Veil.wxs"], cwd=stage, check=True)
        inspect_package(package, stage, names)
        portable = stage / "Veil-portable-x64.zip"
        with ZipFile(portable, "w", compression=ZIP_DEFLATED) as archive:
            for name in names:
                archive.write(stage / name, name)
            for doc in ("LICENSE", "README.md", "docs/RESPONSIBLE-USE.md"):
                archive.write(repo / doc, doc)
        with ZipFile(portable) as archive:
            require(not archive.testzip(), "Portable archive failed CRC validation")
            for name in names:
                require(archive.read(name) == (stage / name).read_bytes(), "Portable payload mismatch")
        files = [package, portable]
        hashes = {file.name: hashlib.sha256(file.read_bytes()).hexdigest()
                  for file in [*files, *(stage / name for name in names)]}
        manifest = stage / "SHA256SUMS"
        manifest.write_text("".join(f"{hashes[file.name]}  {file.name}\n" for file in files), encoding="ascii")
        evidence = stage / "acceptance.json"
        evidence.write_text(json.dumps({
            "architecture": "x86_64", "sha256": hashes,
            "os_build": None, "reviewer": None, "revision": None,
            "checks": {f"T{i:02}": {"result": "NotRun", "evidence": None} for i in range(1, 15)}
        }, indent=2) + "\n", encoding="utf-8")
        previous = destination / evidence.name
        if previous.exists():
            old = json.loads(previous.read_text(encoding="utf-8"))
            blank = json.loads(evidence.read_text(encoding="utf-8"))
            blank["sha256"] = old.get("sha256")
            require(old == blank, "Existing acceptance record has edits, choose another output directory")
        for file in [*files, manifest, evidence]:
            file.replace(destination / file.name)
        print((destination / manifest.name).read_text(), end="")


if __name__ == "__main__":
    require(len(sys.argv) == 3, "Usage: python3 packaging/build.py INPUT_DIR OUTPUT_DIR")
    build(Path(sys.argv[1]), Path(sys.argv[2]))
