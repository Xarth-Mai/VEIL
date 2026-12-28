"""Build and inspect a local x64 MSI using msitools on Linux."""

from pathlib import Path
from shutil import copyfile
from subprocess import check_output, run
from tempfile import TemporaryDirectory
import hashlib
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
    require(all(int(row[3]) & 256 for row in rows("Component")), "Non-x64 component")
    expected = {f"VEIL/{name}" for name in names}
    entries = check_output(["msiextract", "-l", package], text=True).splitlines()
    require(sorted(entries) == sorted(expected), "Unexpected package payload")
    out = stage / "extracted"
    run(["msiextract", "-C", out, package], check=True)
    for name in names:
        require((out / "VEIL" / name).read_bytes() == (stage / name).read_bytes(),
                f"Payload mismatch: {name}")


def build(source, destination):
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
        digest = hashlib.sha256(package.read_bytes()).hexdigest()
        package.replace(destination / package.name)
        print(f"{digest}  {package.name}")


if __name__ == "__main__":
    require(len(sys.argv) == 3, "Usage: python3 packaging/build.py INPUT_DIR OUTPUT_DIR")
    build(Path(sys.argv[1]), Path(sys.argv[2]))
