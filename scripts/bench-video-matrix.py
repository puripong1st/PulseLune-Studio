"""Repeatable video smoothness matrix runner (720p/1080p/1440p/4K x 30/60/90/120 fps).

Modes:
  --mode synth   Runs release Rust ignored benchmarks (UDP+FEC, HW Encode, HW Decode)
                 with a temporary bitstream dump dir that is deleted automatically.
  --mode filter  Optional substring filter forwarded via PL_BENCH_FILTER (e.g. 1080, hevc_3840).

Output:
  Prints JSON summary rows and a compact Markdown table to stdout.
  Never touches user settings, OBS scenes, or %LOCALAPPDATA%\\PulseLune Studio.
"""
from __future__ import annotations

import argparse
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]
WS = ROOT / "components" / "pulselink"


def run_step(cmd: list[str], env: dict[str, str]) -> list[dict]:
    print(f">> {' '.join(cmd)}", flush=True)
    proc = subprocess.run(cmd, cwd=WS, env=env, text=True, capture_output=True)
    rows: list[dict] = []
    for line in (proc.stdout + "\n" + proc.stderr).splitlines():
        for prefix in ("BENCH_ENC ", "BENCH_DEC ", "BENCH_FEC "):
            if line.startswith(prefix):
                try:
                    data = json.loads(line[len(prefix):].strip())
                    data["_kind"] = prefix.strip().replace("BENCH_", "").lower()
                    rows.append(data)
                except json.JSONDecodeError:
                    pass
    if proc.returncode != 0:
        print(proc.stdout[-2000:], flush=True)
        print(proc.stderr[-2000:], flush=True)
        raise SystemExit(proc.returncode)
    return rows


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--filter", default="", help="Substring filter (e.g. h264_1920x1080)")
    parser.add_argument("--json-out", type=Path, default=None, help="Optional JSONL output file")
    args = parser.parse_args()

    tmp = Path(tempfile.mkdtemp(prefix="pl_bench_"))
    env = {**os.environ, "PL_BENCH_DUMP": str(tmp)}
    if args.filter:
        env["PL_BENCH_FILTER"] = args.filter
    all_rows: list[dict] = []
    try:
        all_rows += run_step(
            ["cargo", "test", "--release", "--offline", "-p", "pulselink-proto", "bench_udp_fec_burst", "--", "--ignored", "--nocapture"],
            env,
        )
        all_rows += run_step(
            ["cargo", "test", "--release", "--offline", "-p", "pulselink-studio", "bench_encode_matrix", "--", "--ignored", "--nocapture"],
            env,
        )
        all_rows += run_step(
            ["cargo", "test", "--release", "--offline", "-p", "pulselink-obs", "bench_decode_matrix", "--", "--ignored", "--nocapture"],
            env,
        )
    finally:
        shutil.rmtree(tmp, ignore_errors=True)

    if args.json_out:
        args.json_out.write_text("\n".join(json.dumps(r) for r in all_rows) + "\n", encoding="utf-8")

    enc = {r["tag"]: r for r in all_rows if r.get("_kind") == "enc" and "tag" in r}
    dec = {r["tag"]: r for r in all_rows if r.get("_kind") == "dec" and "tag" in r}
    print("\n| Mode | Enc FPS (Emitted) | Enc p50/p95/max ms | Mbps | Dec HW | Dec FPS | Dec p50/p95/max ms | Drain | Status |")
    print("|---|---:|---:|---:|:---:|---:|---:|---:|:---:|")
    for tag in sorted(set(enc) | set(dec)):
        e = enc.get(tag, {})
        d = dec.get(tag, {})
        st = e.get("status", "?")
        if d.get("status") and d["status"] != "PASS":
            st = f"{st}/{d['status']}"
        print(
            f"| `{tag}` | {e.get('achieved_fps', '-')} ({e.get('emitted', '-')}/{e.get('submitted', '-')}) "
            f"| {e.get('enc_p50_ms', '-')}/{e.get('enc_p95_ms', '-')}/{e.get('enc_max_ms', '-')} "
            f"| {round(e.get('avg_kbps', 0)/1000, 1) if 'avg_kbps' in e else '-'} "
            f"| {d.get('is_hw', '-')} | {d.get('dec_fps', '-')} "
            f"| {d.get('dec_p50_ms', '-')}/{d.get('dec_p95_ms', '-')}/{d.get('dec_max_ms', '-')} "
            f"| {d.get('drain_dropped', '-')} | **{st}** |"
        )


if __name__ == "__main__":
    main()
