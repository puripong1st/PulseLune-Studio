"""Phase 3.13 local integration checks; isolated settings, no audio capture or installation.

Preview pixels stay in RAM. Reports contain measurements only, never desktop images/settings.
Port conflict uses a local socket fixture; it does not prove full two-PC or PulseLink compatibility.
"""
import argparse
import copy
import ctypes
import http.client
import io
import json
import os
from pathlib import Path
import socket
import subprocess
import sys
import tempfile
import time

ROOT = Path(__file__).resolve().parents[1]
DEFAULT_PORT, LEGACY_PORT = 48380, 48280


def fixture_window():
    import tkinter as tk
    window = tk.Tk()
    window.title("PulseLune Synthetic Preview Test")
    window.geometry("640x360+40+40")
    window.attributes("-topmost", True)
    canvas = tk.Canvas(window, width=640, height=360, highlightthickness=0)
    canvas.pack(fill="both", expand=True)
    for i, color in enumerate(["#e63636", "#36d66b", "#3687e6", "#f2d745"]):
        canvas.create_rectangle(i * 160, 0, (i + 1) * 160, 360, fill=color, outline=color)
    window.mainloop()


def request(port, path, payload=None):
    client = http.client.HTTPConnection("127.0.0.1", port, timeout=6)
    try:
        body = None if payload is None else json.dumps(payload)
        client.request("GET" if payload is None else "POST", path, body,
                       {"Content-Type": "application/json", "Connection": "close"})
        response = client.getresponse()
        return response.status, dict(response.getheaders()), response.read()
    finally:
        client.close()


def state(port):
    status, _, body = request(port, "/api/state")
    assert status == 200
    return json.loads(body)


def start(exe, directory, port, config=None):
    if config is not None:
        path = Path(directory) / "PulseLune Studio" / "settings.json"
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(json.dumps(config), encoding="utf-8")
    env = {**os.environ, "LOCALAPPDATA": str(directory)}
    env.pop("PULSELUNE_GITHUB_TOKEN", None)
    process = subprocess.Popen([str(exe), "--tray"], env=env,
                               creationflags=subprocess.CREATE_NO_WINDOW)
    try:
        for _ in range(80):
            if process.poll() is not None:
                raise AssertionError(f"Sender exited before ready: {process.returncode}")
            try:
                status, _, raw = request(port, "/api/identity")
                if status == 200 and json.loads(raw)["product"] == "pulselune-studio":
                    return process
            except OSError:
                pass
            time.sleep(0.1)
        raise AssertionError("Sender startup timeout")
    except BaseException:
        if process.poll() is None:
            process.terminate()
            process.wait(timeout=5)
        raise


def stop(process, port):
    if process.poll() is None:
        request(port, "/api/quit", {})
    assert process.wait(timeout=6) == 0, "Graceful exit failed"


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--exe", type=Path, default=ROOT / "dist/stage/sender/PulseLune-Sender.exe")
    parser.add_argument("--report", type=Path, default=ROOT / "dist/validation/phase-3.13-live.json")
    parser.add_argument("--ui", action="store_true")
    parser.add_argument("--preview", action="store_true")
    parser.add_argument("--check-update", action="store_true", help="Read-only GitHub release check; never downloads/applies updates")
    parser.add_argument("--logs",action="store_true",help="Test loopback stream and Edge log download with --ui")
    args = parser.parse_args()
    exe = args.exe.resolve()
    import re
    cargo_toml = (ROOT / "components/pulselink/crates/pulselink-studio/Cargo.toml").read_text(encoding="utf-8")
    m = re.search(r'(?m)^version = "([^"]+)"', cargo_toml)
    expected_version = m.group(1) if m else "4.0.2"
    report = {"version": expected_version, "two_pc": "not_tested", "checks": []}
    with tempfile.TemporaryDirectory(prefix="phase313-", dir=ROOT / "dist") as directory:
        base = Path(directory)
        # An old PulseLink listener must neither prevent startup nor receive PulseLune UI requests.
        with socket.socket() as legacy:
            legacy.bind(("0.0.0.0", LEGACY_PORT))
            legacy.listen()
            fresh = start(exe, base / "fresh", DEFAULT_PORT)
            try:
                current = state(DEFAULT_PORT)
                assert current["version"] == expected_version
                config = current["config"]
                assert config["web_port"] == DEFAULT_PORT and not current["streaming"]
                assert not config["camera"]["enabled"]
                report["checks"].append("legacy_port_occupied_new_default_and_identity_pass")
                if args.preview:
                    from PIL import Image
                    from ctypes import wintypes
                    ctypes.windll.user32.FindWindowW.argtypes = [wintypes.LPCWSTR, wintypes.LPCWSTR]
                    ctypes.windll.user32.FindWindowW.restype = wintypes.HWND
                    fixture = subprocess.Popen([sys.executable, str(Path(__file__).resolve()), "--fixture"],
                                               creationflags=subprocess.CREATE_NO_WINDOW)
                    try:
                        hwnd = 0
                        for _ in range(50):
                            hwnd = ctypes.windll.user32.FindWindowW(None, "PulseLune Synthetic Preview Test")
                            if hwnd:
                                break
                            time.sleep(.1)
                        assert hwnd, "Synthetic preview window did not open"
                        time.sleep(.3)
                        sources = json.loads(request(DEFAULT_PORT, "/api/screen/sources")[2])
                        windows = sources.get("windows", [])
                        chosen = next((w for w in windows if w.get("hwnd") == hwnd), None)
                        screen = copy.deepcopy(config["screen"])
                        # Display/region checks exercise desktop capture but never save captured pixels.
                        previews = [("display", screen)]
                        region = copy.deepcopy(screen)
                        region.update(source_kind="region", region={"x": 40, "y": 40, "w": 640, "h": 360})
                        previews.append(("region", region))
                        if chosen:
                            window = copy.deepcopy(screen)
                            window.update(source_kind="window", target_hwnd=hwnd,
                                          target_exe=chosen["exe_name"], display=chosen.get("display_id", ""))
                            previews.append(("window", window))
                        else:
                            raise AssertionError("Synthetic window absent from source enumeration")
                        for kind, proposed in previews:
                            began = time.perf_counter()
                            code, headers, raw = request(DEFAULT_PORT, "/api/screen/preview", proposed)
                            assert code == 200, (kind, code, raw[:100])
                            with Image.open(io.BytesIO(raw)) as image:
                                colors = len(set(image.convert("RGB").resize((64, 40)).getdata()))
                                assert colors > 4, (kind, colors)
                                report["checks"].append({"preview": kind, "size": image.size, "colors": colors,
                                    "backend": headers.get("X-PulseLune-Preview-Backend"),
                                    "ms": round((time.perf_counter() - began) * 1000, 2)})
                    finally:
                        fixture.terminate()
                        fixture.wait(timeout=5)
                if args.ui:
                    subprocess.run(["node", str(ROOT / "scripts/test-studio-ui.mjs"),
                                    f"http://127.0.0.1:{DEFAULT_PORT}", *(["--logs"] if args.logs else [])], check=True)
                    report["checks"].append("headless_ui_preview_and_adaptive_persistence")
                if args.check_update:
                    status, _, raw = request(DEFAULT_PORT, "/api/check_update", {})
                    assert status == 200
                    update = json.loads(raw)["update_info"]
                    for _ in range(120):
                        if update["state"] != "checking":
                            break
                        time.sleep(.25)
                        update = state(DEFAULT_PORT)["update_info"]
                    report["update_check"] = {key: update[key] for key in
                        ["state", "current_version", "latest_version", "message"]}
                # Let UI-active timeout and startup update check finish before idle measurement.
                time.sleep(7)
                import psutil
                measured = psutil.Process(fresh.pid)
                before = measured.cpu_times()
                began = time.perf_counter()
                time.sleep(3)
                after = measured.cpu_times()
                report["idle"] = {"seconds": round(time.perf_counter() - began, 3),
                    "cpu_percent_of_machine": round(100 * (after.user + after.system - before.user - before.system)
                        / (time.perf_counter() - began) / (os.cpu_count() or 1), 4),
                    "working_set_mib": round(measured.memory_info().rss / 1048576, 2)}
            finally:
                stop(fresh, DEFAULT_PORT)
            legacy.settimeout(.1)
            try:
                connection, _ = legacy.accept()
                connection.close()
                raise AssertionError("PulseLune contacted the legacy product port")
            except socket.timeout:
                pass
            migrated = copy.deepcopy(config)
            migrated.update(settings_schema=4, web_port=LEGACY_PORT, mic_muted=True, private_new_apps=True,
                            private_audio_apps=["fixture-private.exe"])
            migration_dir = base / "migration"
            process = start(exe, migration_dir, DEFAULT_PORT, migrated)
            try:
                updated = state(DEFAULT_PORT)["config"]
                assert updated["settings_schema"] == 5 and updated["web_port"] == DEFAULT_PORT
                assert updated["mic_muted"] and updated["private_new_apps"]
                assert updated["private_audio_apps"] == ["fixture-private.exe"]
                backup = migration_dir / "PulseLune Studio/settings.pre-4.0.1.json"
                assert json.loads(backup.read_text(encoding="utf-8")) == migrated
                report["checks"].append("schema4_default_migration_privacy_and_backup_pass")
            finally:
                stop(process, DEFAULT_PORT)
        with socket.socket() as occupied:
            occupied.bind(("0.0.0.0", DEFAULT_PORT))
            occupied.listen()
            env = {**os.environ, "LOCALAPPDATA": str(base / "conflict")}
            env.pop("PULSELUNE_GITHUB_TOKEN", None)
            refused = subprocess.Popen([str(exe), "--tray"], env=env,
                                       creationflags=subprocess.CREATE_NO_WINDOW)
            assert refused.wait(timeout=6) == 1
            report["checks"].append("occupied_port_refused_without_opening_other_ui")
        with socket.socket() as available:
            available.bind(("127.0.0.1", 0))
            custom_port = available.getsockname()[1]
        custom = copy.deepcopy(config)
        custom.update(settings_schema=4, web_port=custom_port)
        process = start(exe, base / "custom", custom_port, custom)
        try:
            assert state(custom_port)["config"]["web_port"] == custom_port
            report["checks"].append("custom_http_port_preserved")
        finally:
            stop(process, custom_port)
    args.report.parent.mkdir(parents=True, exist_ok=True)
    args.report.write_text(json.dumps(report, ensure_ascii=False, indent=2), encoding="utf-8")
    print(json.dumps(report, ensure_ascii=False))


if __name__ == "__main__":
    if "--fixture" in sys.argv:
        fixture_window()
    else:
        main()
