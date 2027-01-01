"""Launch the desktop game from the checkout, sharing its classroom by default."""

import os
from pathlib import Path
import subprocess
import sys


def main() -> int:
    desktop = Path(__file__).resolve().parents[2] / "desktop"
    args = [arg for arg in sys.argv[1:] if arg != "--preview"]
    env = os.environ.copy()
    command = ["cargo", "run", "--locked", "--release"]
    # main.rs handles these two window options itself. All other arguments
    # go to Rune's preview tools, whose scripted input must stay off real saves.
    tooling = any(arg not in {"--cpu", "--windowed"} for arg in args)
    if tooling:
        command.extend(["--features", "rune/tooling"])
    if tooling or "--preview" in sys.argv[1:]:
        env.setdefault("WORD_ARMY_TEST", "1")
    command.extend(["--", "--windowed", *args])
    try:
        return subprocess.call(command, cwd=desktop, env=env)
    except FileNotFoundError:
        print("请在项目源码目录运行，并确保已安装 Rust 和 Cargo。", file=sys.stderr)
        return 1
