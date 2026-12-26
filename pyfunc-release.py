import platform
import shutil
import subprocess
from pathlib import Path


def _resolve_command(args: list[str]) -> list[str]:
    """Resolve the executable path.

    On Windows, npm is a .cmd shim. subprocess.run with a list does not
    resolve .cmd extensions, so shutil.which is required to locate it.
    """
    exe = shutil.which(args[0])
    if exe is None:
        raise FileNotFoundError(f"Executable not found in PATH: {args[0]}")
    return [exe, *args[1:]]


def _run(args: list[str], banner: str | None = None) -> int:
    """Execute a command and return its exit code."""
    print(f"Running: {' '.join(args)}", flush=True)
    if banner:
        print(banner, flush=True)
    resolved = _resolve_command(args)
    return subprocess.run(
        args=resolved,
        cwd=Path(__file__).resolve().parent,
        check=False,
    ).returncode


def _build_commands() -> list[list[str]]:
    """Return the build commands for the current host platform.

    Tauri cannot meaningfully cross-compile between host OSes, so only
    targets for the current platform are included.
    """
    system = platform.system()
    if system == "Darwin":
        # macOS
        return [
            ["npm", "run", "tauri", "build", "--", "--target", "universal-apple-darwin", "--bundles", "app,dmg"],
            ["npm", "run", "tauri", "build", "--", "--target", "aarch64-apple-darwin", "--bundles", "app,dmg"],
            ["npm", "run", "tauri", "build", "--", "--target", "x86_64-apple-darwin", "--bundles", "app,dmg"],
        ]
    if system == "Windows":
        # Windows
        return [
            ["npm", "run", "tauri", "build", "--", "--target", "x86_64-pc-windows-msvc", "--bundles", "nsis"],
            ["npm", "run", "tauri", "build", "--", "--target", "i686-pc-windows-msvc", "--bundles", "nsis"],
            ["npm", "run", "tauri", "build", "--", "--target", "aarch64-pc-windows-msvc", "--bundles", "nsis"],
        ]
    # Linux and other hosts: build for the default host target
    return [
        ["npm", "run", "tauri", "build"],
    ]


def main() -> int:
    for args in _build_commands():
        exit_code = _run(args)
        if exit_code != 0:
            print(f"Command failed with exit code {exit_code}: {' '.join(args)}", flush=True)
            return exit_code
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
