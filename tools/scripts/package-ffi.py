"""Verify the host's dynamic library and bundle both link modes with headers."""
import ctypes
import hashlib
from pathlib import Path
import re
import subprocess
import sys
import zipfile

root = Path(__file__).resolve().parents[2]
target = sys.argv[1]
version = re.search(r'^version = "([^"]+)"', (root / "Cargo.toml").read_text(), re.M)[1]
build = root / "target" / target / "ffi"
crate = root / "crates/ox_content_ffi"
if target.endswith("msvc"):
    names = ["ox_content_ffi.dll", "ox_content_ffi.dll.lib", "ox_content_ffi.lib"]
else:
    shared = "dylib" if target.endswith("darwin") else "so"
    names = [f"libox_content_ffi.{shared}", "libox_content_ffi.a"]

library = build / names[0]
if target.endswith("darwin"):
    # Loading by full path alone would miss a non-relocatable install name.
    install_name = subprocess.check_output(["otool", "-D", library], text=True).splitlines()[-1].strip()
    if install_name != f"@rpath/{library.name}":
        raise RuntimeError(f"Unexpected macOS install name: {install_name}")

lib = ctypes.CDLL(str(library))
assert lib.ox_content_abi_version() == 1
archive = root / "dist/native" / f"ox-content-ffi-v{version}-{target}.zip"
archive.parent.mkdir(parents=True, exist_ok=True)
with zipfile.ZipFile(archive, "w", compression=zipfile.ZIP_DEFLATED) as package:
    for name in names:
        package.write(build / name, f"lib/{name}")
    for path in [*sorted((crate / "include").glob("*")), *sorted((crate / "examples").glob("reader.*"))]:
        package.write(path, path.relative_to(crate))
    package.write(root / "LICENSE", "LICENSE")
    package.write(crate / "README.md", "README.md")
digest = hashlib.sha256(archive.read_bytes()).hexdigest()
archive.with_suffix(".zip.sha256").write_text(f"{digest}  {archive.name}\n")
