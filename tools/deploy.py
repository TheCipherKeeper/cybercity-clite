"""Проверка готовности и быстрый тест поставленного бинарника clite."""

from __future__ import annotations

import socket
import subprocess
import sys
import tempfile
import time
from pathlib import Path


def reserve_port() -> int:
    with socket.socket() as probe:
        probe.bind(("127.0.0.1", 0))
        return int(probe.getsockname()[1])


def main() -> int:
    if len(sys.argv) != 3:
        raise SystemExit("usage: deploy.py ARTIFACT_DIR COMMIT")

    artifact_dir = Path(sys.argv[1]).resolve()
    commit = sys.argv[2].strip()
    if not commit:
        raise SystemExit("commit must not be empty")

    executable = artifact_dir / "target" / "release" / "clite"
    if sys.platform == "win32":
        executable = executable.with_suffix(".exe")
    if not executable.is_file():
        raise SystemExit(f"artifact executable not found: {executable}")

    port = reserve_port()
    config = f'''target_id = "pipeline-smoke"
bind_ip = "127.0.0.1"

[descriptor]
id = "pipeline-smoke"
org_id = "pipeline"
name = "Pipeline smoke target"
host = "localhost"
kind = "web"
ports = ["tcp/{port}"]

[descriptor.honeypot]
kind = "http"
fingerprint = "realistic"
'''

    with tempfile.TemporaryDirectory(prefix="clite-deploy-") as directory:
        config_path = Path(directory) / "smoke.toml"
        config_path.write_text(config, encoding="utf-8")
        process = subprocess.Popen([str(executable), str(config_path)])
        try:
            deadline = time.monotonic() + 10
            response = b""
            while time.monotonic() < deadline:
                try:
                    with socket.create_connection(("127.0.0.1", port), timeout=1) as stream:
                        response = stream.recv(4096)
                    break
                except OSError:
                    if process.poll() is not None:
                        raise SystemExit(f"clite exited early with code {process.returncode}")
                    time.sleep(0.2)
            if not response.startswith(b"HTTP/1.1 200 OK\r\n"):
                raise SystemExit("readiness/smoke check did not receive the HTTP banner")
        finally:
            process.terminate()
            try:
                process.wait(timeout=5)
            except subprocess.TimeoutExpired:
                process.kill()
                process.wait(timeout=5)

    print(f"clite artifact for {commit} passed readiness and smoke checks")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
