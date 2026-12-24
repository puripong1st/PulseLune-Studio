"""Smoke test using local libobs, without modifying any existing scenes or profiles."""
from ctypes import CDLL, byref, c_bool, c_char_p, c_int, c_void_p
from pathlib import Path
import os, sys, tempfile
import argparse

root = Path(__file__).resolve().parents[1]
parser = argparse.ArgumentParser()
parser.add_argument("obsdir", nargs="?", type=Path, default=Path(r"C:\Program Files\obs-studio\bin\64bit"))
parser.add_argument("--plugin", type=Path, default=root/"dist/stage/obs/pulselune-obs.dll")
args = parser.parse_args()
obsdir, plugin = args.obsdir.resolve(), args.plugin.resolve()
assert plugin.is_file()
with tempfile.TemporaryDirectory(dir=root/"dist") as tmp, os.add_dll_directory(str(obsdir)):
    lib = CDLL(str(obsdir/'obs.dll'))
    def bind(name, result, *params):
        f = getattr(lib, name)
        f.restype = result
        f.argtypes = params
        return f
    ptr, string = c_void_p, c_char_p
    startup = bind("obs_startup", c_bool, string, string, ptr)
    shutdown = bind("obs_shutdown", None)
    load = bind("obs_open_module", c_int, ptr, string, string)
    init = bind("obs_init_module", c_bool, ptr)
    name = bind("obs_source_get_display_name",string,string)
    props = bind("obs_get_source_properties",ptr,string)
    find = bind("obs_properties_get",ptr,ptr,string)
    destroy = bind("obs_properties_destroy",None,ptr)
    print("Testing OBS",bind("obs_get_version_string",string)(),flush=True)
    assert startup(b"en-US",tmp.encode(),None)
    try:
        module = ptr()
        status = load(byref(module),plugin.as_posix().encode(),tmp.encode())
        assert status==0, status
        assert init(module)
        for kind, keys in {
            b"pulselune_screen_receiver":[b"sender_ip",b"web_port"],
            b"pulselune_camera_receiver":[b"sender_ip",b"web_port"],
            b"pulselune_audio_receiver":[b"sender_ip",b"bus_preset",b"jitter_ms"],
            b"pulselune_audio_return_filter":[]
        }.items():
            label=name(kind)
            assert label and label.startswith(b'PulseLune'),(kind,label)
            properties = props(kind)
            assert properties,kind
            for key in keys:
                assert find(properties,key),(kind,key)
            destroy(properties)
            print("OK",label.decode(),flush=True)
    finally:
        shutdown()
print("Clean shutdown")
