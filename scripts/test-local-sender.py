"""Windows integration check. Use --frame for a transient, localhost-only desktop frame test."""
import http.client, json, os, socket, struct, subprocess, sys, tempfile, time
from pathlib import Path
root = Path(__file__).resolve().parents[1]
exe = root / "dist/stage/sender/PulseLune-Sender.exe"
address=("127.0.0.1",48280)
def request(path, payload=None, expected=200):
    client=http.client.HTTPConnection(*address,timeout=5)
    try:
        data=None if payload is None else json.dumps(payload)
        client.request("GET" if payload is None else "POST",path,data,{"Content-Type":"application/json"})
        response=client.getresponse()
        raw=response.read()
        assert response.status==expected,(path,response.status,raw[:120])
        if path.startswith("/api/"): return json.loads(raw)
        return raw
    finally:
        client.close()

def receive(connection):
    frame=connection.read(20)
    assert len(frame)==20 and frame[:4]==b"PLKC"
    flags,w,h,fps,n=struct.unpack_from("<BxHHH4xI",frame,4)
    assert n<=32*1024*1024
    if n:
        data=connection.read(n)
        assert data.startswith(b"\xff\xd8") and data.endswith(b"\xff\xd9")
    return flags,w,h,n

with tempfile.TemporaryDirectory(dir=root/"dist") as tmp:
    for attempt in range(2):
        if attempt:
            settings=Path(tmp)/"PulseLune Studio"/"settings.json"
            previous=json.loads(settings.read_text(encoding="utf-8"))
            previous.pop("private_new_apps",None)
            previous.pop("private_audio_apps",None)
            settings.write_text(json.dumps(previous),encoding="utf-8")
        with socket.socket() as test:
            test.bind(address)
        proc=subprocess.Popen([str(exe),"--tray"],env={**os.environ,"LOCALAPPDATA":tmp},
                              creationflags=subprocess.CREATE_NO_WINDOW)
        try:
            for _ in range(60):
                time.sleep(.1)
                assert proc.poll() is None,"Sender failed to start"
                try:
                    state=request("/api/state")
                    break
                except OSError: pass
            else: raise RuntimeError("Sender did not start")
            assert state["version"]=="0.3.1" and not state["screen"]["active"]
            assert not state["streaming"] and not state["config"]["camera"]["enabled"]
            if attempt:
                assert state["config"]["screen"]["quality"]==77
                assert state["config"]["private_new_apps"]
                assert state["config"]["app_routes"]["sample.exe"]=="chat"
                assert state["config"]["app_volumes_pct"]["sample.exe"]==30
                print("Upgraded pre-privacy settings. App routing, volume and screen settings preserved. Sharing stayed off.")
                break
            assert b"PulseLune" in request("/") and b"backdrop-filter" in request("/glass.css")
            for path in ["/lune.svg","/mark.svg","/fonts/sarabun.css"]: assert len(request(path))>100
            displays=request("/api/screen/displays")["displays"]
            print("Displays:",len(displays))
            assert displays
            display=displays[0]["id"]
            cfg=dict(display=display,quality=77,max_width=1280,fps=30,adaptive=True,target_ip=address[0])
            request("/api/app_route",dict(exe_name="sample.exe",route="chat"))
            request("/api/app_vol",dict(exe_name="sample.exe",volume_pct=30))
            request("/api/screen/config",cfg)
            start=dict(display=display,target_ip=address[0])
            request("/api/screen/start",{**start,"display":"missing"},400)
            assert not request("/api/state")["screen"]["active"]
            print("Validated UI, settings, invalid selection and privacy defaults.")
            if "--frame" in sys.argv:
                c=http.client.HTTPConnection(*address, timeout=6)
                c.request("GET","/stream/screen")
                stream=c.getresponse()
                assert stream.status==200
                assert receive(stream)[0]&1
                request("/api/screen/start",start)
                try:
                    for _ in range(5):
                        flags,w,h,n=receive(stream)
                        if n: break
                    assert n and 0<w<=1280 and h>0, request("/api/state")["screen"]
                    print("Transient JPEG received on loopback",w,h,n,"bytes")
                finally:
                    request("/api/screen/stop",{})
                for _ in range(20):
                    if receive(stream)[0]&1: break
                else: raise RuntimeError("No privacy blank")
                stream.close()
                c.close()
                print("Stop cleared the receiver")
        finally:
            if proc.poll() is None:
                proc.terminate()
            proc.wait(timeout=6)
