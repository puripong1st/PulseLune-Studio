"""Live E2E verification for PulseLune Studio 1.0.0-rc.1 (single PC, isolated temp LOCALAPPDATA).
Tests Phase 0.5 (sources, privacy, stage/cancel), 0.6 (hardware encoder probe, perf config),
0.7 (native Deck pairing, single-use PIN, permissions, replay protection, export hygiene, revoke),
and 1.0 (selective reset preserving privacy & Panic). Does NOT touch user settings or OBS scenes.
"""
import argparse
import ctypes
from ctypes import CDLL, byref, c_bool, c_char_p, c_int, c_void_p
import json
import os
from pathlib import Path
import socket
import subprocess
import tempfile
import time
import urllib.error
import urllib.request

ROOT = Path(__file__).resolve().parents[1]


def free_port() -> int:
    with socket.socket(socket.AF_INET, socket.SOCK_STREAM) as s:
        s.bind(("127.0.0.1", 0))
        return s.getsockname()[1]


def http(base: str, path: str, body=None, token: str | None = None):
    headers = {"Content-Type": "application/json"}
    if token:
        headers["Authorization"] = f"Bearer {token}"
    data = json.dumps(body).encode("utf-8") if body is not None else None
    req = urllib.request.Request(f"{base}{path}", data=data, headers=headers, method="POST" if data is not None else "GET")
    try:
        with urllib.request.urlopen(req, timeout=6) as r:
            raw = r.read()
            ct = r.headers.get("Content-Type", "")
            return r.status, json.loads(raw.decode("utf-8")) if "json" in ct else raw.decode("utf-8", "replace")
    except urllib.error.HTTPError as e:
        raw = e.read()
        try:
            return e.code, json.loads(raw.decode("utf-8"))
        except Exception:
            return e.code, raw.decode("utf-8", "replace")


def check_obs_source_id(plugin: Path):
    obsdir = Path(r"C:\Program Files\obs-studio\bin\64bit")
    with tempfile.TemporaryDirectory(dir=ROOT / "dist") as tmp, os.add_dll_directory(str(obsdir)):
        lib = CDLL(str(obsdir / "obs.dll"))
        def bind(name, res, *args):
            fn = getattr(lib, name); fn.restype = res; fn.argtypes = args; return fn
        startup = bind("obs_startup", c_bool, c_char_p, c_char_p, c_void_p)
        shutdown = bind("obs_shutdown", None)
        load = bind("obs_open_module", c_int, c_void_p, c_char_p, c_char_p)
        init = bind("obs_init_module", c_bool, c_void_p)
        props = bind("obs_get_source_properties", c_void_p, c_char_p)
        find = bind("obs_properties_get", c_void_p, c_void_p, c_char_p)
        destroy = bind("obs_properties_destroy", None, c_void_p)
        assert startup(b"en-US", tmp.encode(), None)
        try:
            mod = c_void_p()
            assert load(byref(mod), plugin.resolve().as_posix().encode(), tmp.encode()) == 0
            assert init(mod)
            p = props(b"pulselune_screen_receiver")
            assert p and find(p, b"source_id"), "Missing source_id property on screen receiver"
            destroy(p)
        finally:
            shutdown()
    print("PASS OBS source_id property verified on libobs")


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--exe", type=Path, default=ROOT / "dist/stage/sender/PulseLune-Sender.exe")
    parser.add_argument("--plugin", type=Path, default=ROOT / "dist/stage/obs/pulselune-obs.dll")
    args = parser.parse_args()

    check_obs_source_id(args.plugin)

    port = 48280
    base = f"http://127.0.0.1:{port}"
    with tempfile.TemporaryDirectory(dir=ROOT / "dist") as tmp:
        with socket.socket() as probe:
            probe.bind(("127.0.0.1", port))
        proc = subprocess.Popen([str(args.exe.resolve()), "--tray"],
                                env={**os.environ, "LOCALAPPDATA": tmp},
                                creationflags=subprocess.CREATE_NO_WINDOW)
        try:
            for _ in range(40):
                try:
                    st, state = http(base, "/api/state")
                    if st == 200:
                        break
                except Exception:
                    time.sleep(0.15)
            else:
                raise RuntimeError("Sender did not start")
            assert state["version"] == "1.0.0-rc.1", state["version"]

            # Phase 0.5: sources, global video privacy, stage/cancel
            st, src = http(base, "/api/screen/sources")
            assert st == 200 and src["capabilities"]["privacy_mask"] and not src["capabilities"]["multi_source_enabled"]
            st, _ = http(base, "/api/screen/privacy", {"exe_name": "secret-chat.exe", "private": True})
            assert st == 200
            st, err = http(base, "/api/screen/stage", {
                "screen": {
                    "display": "DISPLAY1", "fps": 30, "max_width": 1920, "quality": 85,
                    "source_kind": "window", "target_hwnd": 12345, "target_exe": "Secret-Chat.exe"
                }
            })
            assert st == 500 and "private" in err["error"].lower(), (st, err)
            st, diff = http(base, "/api/screen/stage", {
                "screen": {"display": "DISPLAY1", "fps": 30, "max_width": 1280, "quality": 75, "source_kind": "display"}
            })
            assert st == 200 and "transition_id" in diff
            st, can = http(base, "/api/screen/cancel", {"transition_id": diff["transition_id"]})
            assert st == 200 and can["cancelled"]
            print("PASS Phase 0.5 live API (sources, video privacy block, stage/cancel)")

            # Phase 0.6: real DXGI + Media Foundation encoder probe & perf config
            st, enc = http(base, "/api/hardware/encoders")
            assert st == 200 and len(enc["adapters"]) >= 1 and enc["active_transport"] == "cpu_jpeg"
            assert all(not c["benchmarked"] for c in enc["codecs"])
            st, _ = http(base, "/api/perf/config", {"perf_mode": "smart_auto", "game_intent": "competitive", "max_queue_mb": 32})
            assert st == 200
            print(f"PASS Phase 0.6 live API (adapters={len(enc['adapters'])}, vendor={enc['recommended_vendor_api']})")

            # Phase 0.7: native Deck page, pairing, scopes, replay protection, export hygiene, revoke
            st, html = http(base, "/deck")
            assert st == 200 and "PulseLune Deck" in html
            st, ch = http(base, "/api/deck/challenge", {})
            assert st == 200 and len(ch["pin"]) == 6 and not ch["permissions"]["broadcast"]
            wrong_pin = "000000" if ch["pin"] != "000000" else "999999"
            st, _ = http(base, "/api/deck/pair", {"pin": wrong_pin, "device_name": "Evil"})
            assert st == 403
            st, pair = http(base, "/api/deck/pair", {"pin": ch["pin"], "device_name": "TestPhone"})
            assert st == 200 and pair["token"]
            tok = pair["token"]
            st, _ = http(base, "/api/deck/pair", {"pin": ch["pin"], "device_name": "ReplayPhone"})
            assert st == 403  # single-use PIN
            st, dstate = http(base, "/api/deck/state", token=tok)
            assert st == 200 and "layout" in dstate
            now_ms = int(time.time() * 1000)
            st, cmd_ok = http(base, "/api/deck/command", {"request_id": "e2e-1", "issued_at_ms": now_ms, "action": "set_mic_muted:true"}, token=tok)
            assert st == 200 and cmd_ok["sender"]["ok"]
            st, _ = http(base, "/api/deck/command", {"request_id": "e2e-1", "issued_at_ms": now_ms, "action": "set_mic_muted:true"}, token=tok)
            assert st == 403  # duplicate request_id blocked
            st, _ = http(base, "/api/deck/command", {"request_id": "e2e-2", "issued_at_ms": now_ms, "action": "camera_on"}, token=tok)
            assert st == 403  # camera perm off by default
            st, _ = http(base, "/api/deck/command", {"request_id": "e2e-3", "issued_at_ms": now_ms, "action": "live_start", "confirmed": True}, token=tok)
            assert st == 403  # broadcast perm off by default
            st, exported = http(base, "/api/deck/layout/export")
            assert st == 200 and tok not in json.dumps(exported) and ch["pin"] not in json.dumps(exported)
            st, _ = http(base, "/api/deck/command", {"request_id": "e2e-4", "issued_at_ms": now_ms, "action": "panic_on", "confirmed": True}, token=tok)
            assert st == 200
            st, _ = http(base, "/api/deck/command", {"request_id": "e2e-5", "issued_at_ms": now_ms, "action": "panic_off", "confirmed": True}, token=tok)
            assert st == 403  # guest cannot exit Panic
            st, rev = http(base, "/api/deck/revoke", {"device_id": pair["device_id"]})
            assert st == 200 and rev["revoked"]
            st, _ = http(base, "/api/deck/state", token=tok)
            assert st == 401  # revoked immediately
            print("PASS Phase 0.7 live Deck API (pair, single-use, perms, replay, Panic, secret-free export, revoke)")

            # Phase 1.0: selective reset preserves private_video_apps & panic_active
            st, _ = http(base, "/api/reset_category", {"category": "audio"})
            assert st == 200
            st, after = http(base, "/api/state")
            assert st == 200 and after["config"]["panic_active"] and "secret-chat.exe" in after["config"]["private_video_apps"]
            print("PASS Phase 1.0 selective reset preserves Panic & global privacy lists")
            print(f"ENCODER_SUMMARY={json.dumps(enc)}")
        finally:
            if proc.poll() is None:
                proc.terminate()
            proc.wait(timeout=8)


if __name__ == "__main__":
    main()
