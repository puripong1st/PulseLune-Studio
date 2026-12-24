"""Measure one isolated Sender, without sharing, using synthetic temporary settings."""
import argparse
import ctypes as c
from ctypes import wintypes as w
import json
import os
from pathlib import Path
import subprocess
import tempfile
import time


class Memory(c.Structure):
    _fields_ = [("cb", w.DWORD), ("faults", w.DWORD)] + [
        (name, c.c_size_t) for name in ["peak_ws", "ws", "peak_paged", "paged", "peak_nonpaged", "nonpaged", "private", "peak_private"]]


class Io(c.Structure):
    _fields_ = [(name, c.c_ulonglong) for name in ["read_ops", "write_ops", "other_ops", "read_bytes", "write_bytes", "other_bytes"]]


def measure(exe, seconds):
    root = Path(__file__).resolve().parents[1]
    kernel, psapi = c.WinDLL("kernel32", use_last_error=True), c.WinDLL("psapi", use_last_error=True)
    kernel.GetProcessTimes.argtypes = [w.HANDLE] + [c.POINTER(w.FILETIME)] * 4
    kernel.GetProcessIoCounters.argtypes = [w.HANDLE, c.POINTER(Io)]
    psapi.GetProcessMemoryInfo.argtypes = [w.HANDLE, c.POINTER(Memory), w.DWORD]
    with tempfile.TemporaryDirectory(dir=root / "dist") as directory:
        process = subprocess.Popen([str(exe), "--tray"],
                                   env={**os.environ, "LOCALAPPDATA": directory},
                                   creationflags=subprocess.CREATE_NO_WINDOW)
        try:
            time.sleep(3)
            handle = w.HANDLE(int(process._handle))

            def sample():
                assert process.poll() is None, "Sender exited"
                times = [w.FILETIME() for _ in range(4)]
                assert kernel.GetProcessTimes(handle, *[c.byref(t) for t in times])
                cpu = sum((t.dwHighDateTime << 32) | t.dwLowDateTime for t in times[2:]) / 10_000_000
                memory, io = Memory(), Io()
                memory.cb = c.sizeof(memory)
                assert psapi.GetProcessMemoryInfo(handle, c.byref(memory), memory.cb)
                assert kernel.GetProcessIoCounters(handle, c.byref(io))
                return cpu, memory.ws / 1048576, memory.private / 1048576, io.write_bytes

            before = sample()
            begin = time.perf_counter()
            samples = []
            for _ in range(seconds):
                time.sleep(1)
                samples.append(sample())
            elapsed = time.perf_counter() - begin
            return dict(executable=str(exe.relative_to(root)), seconds=round(elapsed, 2), logical_cpus=os.cpu_count(),
                        cpu_percent_of_machine=round(100 * (samples[-1][0] - before[0]) / elapsed / os.cpu_count(), 4),
                        peak_working_set_mib=round(max(s[1] for s in samples), 2),
                        peak_private_mib=round(max(s[2] for s in samples), 2),
                        process_write_bytes=samples[-1][3] - before[3],
                        limitations="idle on streaming PC; process IO is not disk-only; GPU/game frame times/OBS frames/network quality not measured")
        finally:
            if process.poll() is None:
                process.terminate()
            process.wait(timeout=8)


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("exe", type=Path)
    parser.add_argument("--seconds", type=int, default=20, choices=range(2, 61))
    args = parser.parse_args()
    print(json.dumps(measure(args.exe.resolve(), args.seconds), indent=2))
