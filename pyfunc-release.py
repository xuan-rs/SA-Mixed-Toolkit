import subprocess
import sys
from pathlib import Path


# Execute a command and return its exit code
# 执行命令并返回退出码
def _run(args: list[str], banner: str | None = None) -> int:
    print(f"Running: {' '.join(args)}", flush=True)
    if banner:
        print(banner, flush=True)
    return subprocess.run(args=args, cwd=Path(__file__).resolve().parent, check=False).returncode


# Build release bundles for supported desktop platforms
# 构建受支持桌面平台的发布包
def main() -> int:
    commands = [
        # macOS
        ["npm", "run", "tauri", "build", "--", "--target", "universal-apple-darwin", "--bundles", "app,dmg"],
        ["npm", "run", "tauri", "build", "--", "--target", "aarch64-apple-darwin", "--bundles", "app,dmg"],
        ["npm", "run", "tauri", "build", "--", "--target", "x86_64-apple-darwin", "--bundles", "app,dmg"],
        # Windows
        ["npm", "run", "tauri", "build", "--", "--target", "x86_64-pc-windows-msvc", "--bundles", "nsis"],
        ["npm", "run", "tauri", "build", "--", "--target", "i686-pc-windows-msvc", "--bundles", "nsis"],
        ["npm", "run", "tauri", "build", "--", "--target", "aarch64-pc-windows-msvc", "--bundles", "nsis"],
    ]

    for args in commands:
        exit_code = _run(args)
        if exit_code != 0:
            print(f"Command failed with exit code {exit_code}: {' '.join(args)}", flush=True)
            return exit_code

    return 0


if __name__ == "__main__":
    raise SystemExit(main())
