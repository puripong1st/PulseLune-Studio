"""Phase 0.4 development checks; synthetic settings, localhost, no live broadcast.

Run with --ui for Edge layout checks. Does not test real audio or two PCs.
"""
import argparse
import copy
import ctypes as ctypes
from ctypes import wintypes
import http.client
import json
import os
from pathlib import Path
import socket
import shutil
import subprocess
import tempfile
import time
import uuid
import sys
sys.stdout.reconfigure(encoding="utf-8")
sys.stderr.reconfigure(encoding="utf-8")

ROOT = Path(__file__).resolve().parents[1]
ADDRESS = ("127.0.0.1", 48280)
SAMPLE_EXE = f"pulselune-audio-fixture-{os.getpid()}-{uuid.uuid4().hex[:10]}.exe"


def request(path, payload=None, expected=200):
    client = http.client.HTTPConnection(*ADDRESS, timeout=6)
    try:
        client.request("GET" if payload is None else "POST", path,
                       None if payload is None else json.dumps(payload),
                       {"Content-Type": "application/json"})
        response = client.getresponse()
        data = response.read()
        assert response.status == expected, (path, response.status, (json.loads(data).get("error", "") if path.startswith("/api/") else "").replace(str(ROOT), "<workspace>"))
        return json.loads(data) if path.startswith("/api/") else data
    finally:
        client.close()


def start(exe, directory):
    with socket.socket() as probe:
        probe.bind(ADDRESS)
    process = subprocess.Popen([str(exe), "--tray"],
                               env={**os.environ, "LOCALAPPDATA": str(directory)},
                               creationflags=subprocess.CREATE_NO_WINDOW)
    try:
        for _ in range(80):
            assert process.poll() is None, "Sender exited"
            try:
                request("/api/state")
                return process
            except OSError:
                time.sleep(.1)
        raise RuntimeError("Sender did not start")
    except BaseException:
        stop(process)
        raise


def stop(process):
    if process.poll() is None:
        try:
            native_command(process, 1299)
            process.wait(timeout=4)
        except Exception:
            if process.poll() is None:
                process.terminate()
    process.wait(timeout=8)


def native_command(process, command):
    user32 = ctypes.WinDLL("user32", use_last_error=True)
    callback_type = ctypes.WINFUNCTYPE(wintypes.BOOL, wintypes.HWND, wintypes.LPARAM)
    user32.EnumWindows.argtypes = [callback_type, wintypes.LPARAM]
    user32.GetWindowThreadProcessId.argtypes = [wintypes.HWND, ctypes.POINTER(wintypes.DWORD)]
    user32.GetClassNameW.argtypes = [wintypes.HWND, wintypes.LPWSTR, ctypes.c_int]
    user32.SendMessageTimeoutW.argtypes = [wintypes.HWND, wintypes.UINT, wintypes.WPARAM, wintypes.LPARAM, wintypes.UINT, wintypes.UINT, ctypes.POINTER(ctypes.c_size_t)]
    user32.SendMessageTimeoutW.restype = ctypes.c_size_t
    found = []
    @callback_type
    def visit(window, unused):
        owner = wintypes.DWORD()
        user32.GetWindowThreadProcessId(window, ctypes.byref(owner))
        if owner.value == process.pid:
            name = ctypes.create_unicode_buffer(128)
            user32.GetClassNameW(window, name, 128)
            if name.value == "PulseLuneStudioTrayHost":
                found.append(window)
                return False
        return True
    for _ in range(40):
        user32.EnumWindows(visit, 0)
        if found:
            break
        time.sleep(.05)
    assert found, "Native tray host missing for test PID"
    result = ctypes.c_size_t()
    assert user32.SendMessageTimeoutW(found[0], 0x0111, command, 0, 2, 3000, ctypes.byref(result)), "Native command timed out"


def check_backend(exe, directory):
    settings = directory / "PulseLune Studio" / "settings.json"
    process = start(exe, directory)
    try:
        request("/api/config", {"cues": {"enabled": False, "volume_pct": 0, "mute_beeps": False, "ptt_clicks": False}})
        native_command(process, 1005)
        native_command(process, 1005)
        assert request("/api/state")["config"]["mic_muted"]
        for command in [1003, 1004, 1007]:
            native_command(process, command)
        assert all(request("/api/state")["config"][key+"_muted"] for key in ["game", "chat", "music", "mic"])
        native_command(process, 1100)
        assert request("/api/state")["config"]["active_profile"] == "competitive"
        assert request("/api/state")["config"]["mic_muted"]
        assert all(request("/api/state")["config"][key+"_muted"] for key in ["game", "chat", "music", "mic"])
        native_command(process, 1101)
        for command in [1003, 1004, 1007]:
            native_command(process, command)
        native_command(process, 1011)
        assert not request("/api/state")["config"]["mic_muted"]
        fixture = request("/api/state")
        fixture["profile_preview_fixture"] = request("/api/profile/preview", {"id": "competitive"})
        assert "mic_backup_device_id" not in fixture["config"]
        assert fixture["audio_capabilities"]["microphone_backup"] is False
        assert fixture["audio_capabilities"]["app_audio_held_for_privacy"] is True
        ui, css, l10n = request("/"), request("/glass.css"), request("/l10n.js")
        model = dict(apps=[dict(obs_pct=30, control={}, route="chat"), dict(obs_pct=100, control={}, route="game"), dict(obs_pct=100, control={}, route=None)])
        before_model = copy.deepcopy(fixture["config"])
        disk_before_model = settings.read_bytes() if settings.exists() else None
        result = request("/api/audio/simulate", model)
        assert result["simulated"] and abs(result["peaks"][0]["headphone"] - .2) < .00001
        assert result["peaks"][0]["obs"] < result["peaks"][1]["obs"]
        assert result["peaks"][2]["obs"] == 0
        fixture["model_fixture"] = copy.deepcopy(result)
        linked = request("/api/audio/simulate", dict(apps=result["apps"], change=dict(index=0, kind="link", value=True)))
        linked = request("/api/audio/simulate", dict(apps=linked["apps"], change=dict(index=0, kind="obs_level", value=50)))
        assert linked["apps"][0]["obs_pct"] == linked["apps"][0]["control"]["headphone_pct"] == 50
        request("/api/audio/simulate", dict(apps=result["apps"], change=dict(index=8, kind="obs_muted", value=True)), 500)
        result = request("/api/audio/simulate", dict(apps=result["apps"], change=dict(index=0, kind="headphone_muted", value=True)))
        assert result["peaks"][0]["headphone"] == 0 and result["peaks"][0]["obs"] > 0
        result = request("/api/audio/simulate", dict(apps=result["apps"], panic=True))
        assert all(p["obs"] == 0 for p in result["peaks"])
        assert result["peaks"][1]["headphone"] > 0
        request("/api/audio/simulate", dict(apps=[], panic=False), 500)
        assert request("/api/state")["config"] == before_model
        assert (settings.read_bytes() if settings.exists() else None) == disk_before_model
        request("/api/config", {"mic_muted": True})
        request("/api/config", {"lang": "invalid"}, 500)
        request("/api/config", {"lang": "en"})
        request("/api/app_route", {"exe_name": SAMPLE_EXE, "route": "chat", "global_private": True})
        request("/api/app_vol", {"exe_name": SAMPLE_EXE, "volume_pct": 30})
        request("/api/app_mix", {"exe_name": SAMPLE_EXE, "kind": "headphone_level", "value": 80})
        request("/api/app_mix", {"exe_name": SAMPLE_EXE, "kind": "link", "value": True})
        request("/api/app_mix", {"exe_name": SAMPLE_EXE, "kind": "obs_level", "value": 40})
        cfg = request("/api/state")["config"]
        assert cfg["app_volumes_pct"][SAMPLE_EXE] == cfg["app_controls"][SAMPLE_EXE]["headphone_pct"] == 40
        request("/api/app_mix", {"exe_name": SAMPLE_EXE, "kind": "obs_level", "value": 150}, 500)
        request("/api/app_mix", {"exe_name": SAMPLE_EXE, "kind": "headphone_level", "value": 101}, 500)
        request("/api/app_mix", {"exe_name": SAMPLE_EXE, "kind": "obs_muted", "value": True})
        request("/api/app_mix", {"exe_name": SAMPLE_EXE, "kind": "headphone_muted", "value": True})
        request("/api/app_mix", {"exe_name": SAMPLE_EXE, "kind": "reset"})
        controls = request("/api/state")["config"]["app_controls"][SAMPLE_EXE]
        assert controls["obs_muted"] and controls["headphone_muted"]
        assert controls["headphone_pct"] == 100
        request("/api/app_mix", {"exe_name": SAMPLE_EXE, "kind": "link", "value": False})
        request("/api/app_vol", {"exe_name": SAMPLE_EXE, "volume_pct": 30})
        preview = request("/api/profile/preview", {"id": "competitive"})
        assert request("/api/state")["config"]["active_profile"] == "chatting"
        request("/api/config", {"chat_muted": True})
        request("/api/profile", {"id": "competitive", "expected_version": preview["version"]}, 500)
        preview = request("/api/profile/preview", {"id": "competitive"})
        request("/api/profile", {"id": "competitive", "expected_version": preview["version"]})
        state = request("/api/state")
        assert state["config"]["mic_muted"] and state["config"]["chat_muted"]
        assert state["config"]["private_audio_apps"] == [SAMPLE_EXE]
        assert state["config"]["app_controls"][SAMPLE_EXE] == controls | {"linked": False}
        assert not state["streaming"] and not state["config"]["camera"]["enabled"]
        request("/api/config", {"mic_muted": False})
        request("/api/profile/undo", {})
        state = request("/api/state")
        assert state["config"]["active_profile"] == "chatting" and not state["config"]["mic_muted"]
        assert state["config"]["app_volumes_pct"][SAMPLE_EXE] == 30
        request("/api/profile/undo", {})
        assert request("/api/state")["config"]["active_profile"] == "competitive"
        native_command(process, 1005)
        native_command(process, 1010)
        native_command(process, 1011)
        native_command(process, 1002)
        assert request("/api/state")["config"]["mic_muted"]
        assert not request("/api/state")["streaming"]
        request("/api/panic", {"active": True})
        request("/api/panic", {"active": True})
        request("/api/config", {"auto_start": True})
        request("/api/stream", {"streaming": True}, 500)
        request("/api/mic_test", {"enabled": True}, 500)
        request("/api/config", {"mic_muted": False}, 500)
        camera = copy.deepcopy(request("/api/state")["config"]["camera"])
        camera.update(enabled=True, privacy_muted=False)
        request("/api/config", {"camera": camera}, 500)
        request("/api/profile", {"id": "music"})
        assert request("/api/state")["config"]["panic_active"]
    finally:
        stop(process)
    process = start(exe, directory)
    try:
        state = request("/api/state")
        assert state["config"]["panic_active"] and not state["streaming"]
        assert state["config"]["lang"] == "en"
        assert not state["screen"]["active"] and not state["config"]["camera"]["enabled"]
        request("/api/panic", {"active": False}, 500)
        request("/api/panic", {"active": False, "confirmed": True})
        assert not request("/api/state")["streaming"]
        request("/api/config", {"auto_start": False, "mic_muted": True})
        request("/api/config", {"mic_muted": True})
        before = request("/api/state")["config"]
        original = settings.read_bytes()
        settings.write_bytes(b"{incomplete")
        try:
            request("/api/profile", {"id": "chatting"}, 500)
            for path, payload in [
                ("/api/profile/create", {"name": "Synthetic"}),
                ("/api/profile/rename", {"id": "music", "name": "Synthetic"}),
                ("/api/profile/delete", {"id": "music"}),
                ("/api/game_rule/add", {"exe_name": "test.exe", "profile_id": "competitive"}),
                ("/api/voice_preset", {"preset": "raw"}),
                ("/api/app_mix", {"exe_name": SAMPLE_EXE, "kind": "reset"}),
            ]:
                request(path, payload, 500)
                assert request("/api/state")["config"] == before, path
            assert request("/api/state")["config"] == before
            assert settings.read_bytes() == b"{incomplete"
        finally:
            settings.write_bytes(original)
    finally:
        stop(process)
    legacy = json.loads(settings.read_bytes())
    for key in ["settings_schema", "panic_active", "mic_backup_device_id"]:
        legacy.pop(key, None)
    legacy_bytes = json.dumps(legacy).encode()
    settings.write_bytes(legacy_bytes)
    process = start(exe, directory)
    try:
        request("/api/config", {"mic_muted": True})
        assert settings.with_suffix(".pre-0.4.json").read_bytes() == legacy_bytes
        assert json.loads(settings.read_bytes())["settings_schema"] == 3
    finally:
        stop(process)
    # Remove host/device/process identifiers before using a fixture on disk.
    fixture.update(apps=[], mics=[], cameras=[], running_exes=[])
    fixture["companion"].update(hostname="Test PC", lan_ip="192.0.2.1", discovered_obs=[])
    fixture.update(obs_peer="", effective_target_ip="", auto_profile_game="", last_error="")
    print("PASS API/native: WM_COMMAND Mute/profile/Panic, locale restart, isolated-source simulator without settings changes; dual controls/link/mutes/reset, single mic, profile/undo/privacy, Panic restart, failed save, schema 2 backup", flush=True)
    return fixture, ui.decode(), css, l10n


UI_CHECK = r"""
(async()=>{
 try{
  await new Promise(r=>setTimeout(r,200));
  if(!initialized)throw Error('initialization');
  if(document.documentElement.lang!==LANG)throw Error('locale');
  function checkEnglish(root){if(LANG!=='en')return;const found=[],walk=document.createTreeWalker(root,NodeFilter.SHOW_TEXT);while(walk.nextNode()){const n=walk.currentNode;if(!n.parentElement.closest('script,style,svg,[data-no-i18n]')&&/[ก-๙]/.test(n.nodeValue))found.push(n.nodeValue.trim())}for(const el of root.querySelectorAll('[aria-label],[placeholder],[title],[alt]'))if(!el.closest('[data-no-i18n]'))for(const key of ['aria-label','placeholder','title','alt'])if(/[ก-๙]/.test(el.getAttribute(key)||''))found.push(el.getAttribute(key));if(found.length)throw Error('untranslated '+JSON.stringify([...new Set(found)].slice(0,5)))}
  if(innerHeight!==CASE_HEIGHT)throw Error('actual height '+innerHeight);
  if(innerWidth!==CASE_WIDTH)throw Error('actual viewport '+innerWidth+' expected CASE_WIDTH');
  for(const n of Object.keys(names)){
   setPage(n);for(const detail of $('page-'+n).querySelectorAll('details'))detail.open=true;
   await new Promise(r=>setTimeout(r,0));checkEnglish($('page-'+n));
   for(const el of $('page-'+n).querySelectorAll('button,input,select,summary,[tabindex]')){if(el.disabled||el.tabIndex<0||!el.getClientRects().length)continue;el.focus();if(document.activeElement!==el)throw Error('cannot focus '+(el.id||el.tagName))}
   if(document.documentElement.scrollWidth>innerWidth+1||document.documentElement.scrollHeight>innerHeight+1)throw Error(n+' document overflow');
   const d=$('panic').getBoundingClientRect();if(d.bottom>innerHeight||d.top<0)throw Error('Panic offscreen');
  }
  const statusBackup=structuredClone(sTest);for(const active of [false,true]){const variant=structuredClone(sTest);variant.screen={...variant.screen,connected:true,active,frames:active?10:0,width:1920,height:1080,fps:60,kbps:5000};variant.camera_status={...variant.camera_status,active:true,obs_viewers:2};variant.config.panic_active=active;variant.companion.discovered_obs=[{ip:'192.0.2.2',hostname:'Fixture PC'}];renderStatus(variant);await new Promise(r=>setTimeout(r,0));checkEnglish($('page-screen'));checkEnglish($('page-camera'));checkEnglish(document.querySelector('footer'))}renderStatus(statusBackup);
  setPage('audio');
  for(const name of ['mixer','mic','apps']){
   selectAudioPanel(name);
   const panel=$('panel-'+name);if(!panel||panel.getBoundingClientRect().height<50)throw Error('panel '+name);
  }
  for(const key of ['game','chat','music','mic']){sTest.config[key+'_muted']=true;sTest.config[key+'_volume_pct']=42}document.activeElement?.blur();syncAudioPanel(sTest);for(const row of $('audioRows').querySelectorAll('.audio-row'))if(!row.querySelector('.mute').checked||+row.querySelector('.gain').value!==42)throw Error('external mixer state sync');
  if($('appRows').children.length!==APP_COUNT)throw Error('app count');
  if(APP_COUNT>=20){const panel=$('panel-apps');panel.scrollTop=panel.scrollHeight;if(panel.scrollTop<=0)throw Error('panel scrolling');panel.scrollTop=0}
  $('tab-mic').dispatchEvent(new KeyboardEvent('keydown',{key:'ArrowRight',bubbles:true}));
  if(audioPanel!=='apps')throw Error('keyboard tabs');
  $('settingsSearch').value=LANG==='th'?'ไมค์':'microphone';
  $('settingsSearch').oninput();
  if(!$('searchResults').querySelector('button'))throw Error('cross-page search');
  $('searchResults').querySelector('button').click();
  if(page!=='audio')throw Error('search navigation');
  $('profile').value='competitive';await $('profile').onchange();await new Promise(r=>setTimeout(r,0));if(!$('profileConfirm').open)throw Error('profile preview');checkEnglish($('profileConfirm'));$('cancelProfile').click();
  const beforeModel=JSON.stringify(sTest.config);await $('openAudioModel').onclick();
  if(!$('audioModelDialog').open||$('modelRows').children.length!==3)throw Error('audio simulator');
  sTest.streaming=true;state=structuredClone(sTest);renderStatus(state);
  if($('audioModelDialog').open||!$('openAudioModel').disabled)throw Error('simulator blocked real controls');
  sTest.streaming=false;state=structuredClone(sTest);renderStatus(state);
  await new Promise(r=>setTimeout(r,0));checkEnglish($('audioModelDialog'));checkEnglish($('guide'));checkEnglish($('profileConfirm'));
  $('closeAudioModel').click();if($('audioModelDialog').open||JSON.stringify(sTest.config)!==beforeModel)throw Error('simulator changed live settings');
  if(LANG==='en'){sTest.config.profiles.push({id:'custom_fixture',name_th:'เกม',name_en:'เกม'});$('language').value='th';await $('language').onchange();if(document.documentElement.lang!=='th')throw Error('locale restore');$('language').value='en';await $('language').onchange();await new Promise(r=>setTimeout(r,0));if($('profile').querySelector('[value=custom_fixture]').textContent!=='เกม')throw Error('translated user name');checkEnglish($('page-audio'))}
  await $('deckMute').onclick();await $('deckMute').onclick();
  if(!sTest.config.mic_muted)throw Error('repeat mute');
  if(KEEP_MODEL)await $('openAudioModel').onclick();
  $('toast').hidden=true;
  document.title='PASS';
 }catch(e){document.title='FAIL '+e.message}
 parent.postMessage({testTitle:document.title},'*');
})();
"""


def check_ui(fixture, html, css, l10n, directory, single=False, height=780, single_width=1180):
    edge = Path(os.environ.get("PROGRAMFILES(X86)", r"C:\Program Files (x86)")) / "Microsoft/Edge/Application/msedge.exe"
    assert edge.is_file(), "Edge required for --ui"
    (directory / "glass.css").write_bytes(css.replace(b"url('/lune.svg')", b"url('lune.svg')"))
    (directory / "l10n.js").write_bytes(l10n)
    ui = ROOT / "components/pulselink/ui"
    shutil.copytree(ui / "fonts", directory / "fonts")
    for name in ["mark.svg", "lune.svg"]:
        shutil.copyfile(ui / name, directory / name)
    passed = 0
    for width in [1180, 390]:
        width_start = passed
        for scale in [1, 1.25, 1.5]:
            for count in [1, 20, 100]:
                for language in ["th", "en"]:
                    if single and (width,scale,count,language)!=(single_width,1,1,"en"):continue
                    state = copy.deepcopy(fixture)
                    state["config"]["lang"] = language
                    state["apps"] = [dict(exe_name=f"sample-{i}.exe", exe_path="", pids=[100+i], is_playing=True, has_icon=False, headphone_pct=75, headphone_muted=True) for i in range(count)]
                    state["config"]["app_routes"]["sample-0.exe"] = "chat"
                    mock = "const sTest=" + json.dumps(state) + ";window.fetch=async(path,opt={})=>{const b=JSON.parse(opt.body||'{}');if(path==='/api/config')Object.assign(sTest.config,b);return {ok:true,json:async()=>structuredClone(path==='/api/state'?sTest:path==='/api/audio/simulate'?sTest.model_fixture:path==='/api/profile/preview'?sTest.profile_preview_fixture:path==='/api/screen/displays'?{displays:[{id:'test',width:1920,height:1080}]}:{ok:true})}};"
                    keep_model = scale == 1 and count == 1 and language == "th"
                    check = UI_CHECK.replace("APP_COUNT", str(count)).replace("LANG", json.dumps(language)).replace("CASE_WIDTH", str(width)).replace("KEEP_MODEL", str(keep_model).lower()).replace("CASE_HEIGHT",str(height))
                    test_html = html.replace('<script>', '<script>'+mock)
                    test_html = (check+'</script>').join(test_html.rsplit('</script>',1))
                    for name in ["glass.css", "fonts/sarabun.css", "mark.svg", "l10n.js"]:
                        test_html = test_html.replace('"/'+name+'"', '"'+name+'"')
                    (directory / "ui.html").write_text(test_html, encoding="utf-8")
                    # Chromium may clamp a headless top-level window's layout
                    # width. A fixed iframe gives the app a verified CSS viewport.
                    host = f'<html><head><title>WAIT</title></head><body style="margin:0;background:#0b102b;overflow:hidden"><iframe src="ui.html" style="width:{width}px;height:{height}px;border:0;display:block"></iframe><script>addEventListener("message",e=>{{if(e.data?.testTitle)document.title=e.data.testTitle}})</script></body></html>'
                    (directory / "host.html").write_text(host, encoding="utf-8")
                    screenshot = [f"--screenshot={ROOT / 'dist' / ('04-audio-model-' + str(width) + '.png')}"] if keep_model else ([f"--screenshot={ROOT / 'dist' / ('04-ui-' + str(width) + '.png')}"] if scale == 1 and count == 20 and language == "th" else [])
                    result = subprocess.run([str(edge), "--headless=new", "--disable-gpu", "--no-first-run", "--disable-background-mode", *screenshot,
                                             f"--user-data-dir={directory / 'edge-profile'}", f"--force-device-scale-factor={scale}",
                                             "--dump-dom", "--virtual-time-budget=1800", f"--window-size={width},900", (directory / "host.html").as_uri()],
                                            capture_output=True, timeout=40, creationflags=subprocess.CREATE_NO_WINDOW)
                    title = result.stdout.decode("utf-8", errors="replace").split("<title>")[-1].split("</title>")[0]
                    assert title == "PASS", (width, scale, count, language, title[:100])
                    passed += 1
        if passed > width_start:
            print(f"PASS UI width {width}: {passed-width_start} cases; viewport, layout, locale and dialogs", flush=True)
    print(f"PASS UI {passed} cases; English product copy checked, user names preserved; not a Windows DPI or OS-message translation test", flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--exe", type=Path, default=ROOT / "dist/dev-0.4-audio/sender/PulseLune-Sender.exe")
    parser.add_argument("--ui", action="store_true")
    parser.add_argument("--ui-single", action="store_true")
    parser.add_argument("--ui-source", action="store_true")
    parser.add_argument("--ui-height", type=int, default=780)
    parser.add_argument("--ui-single-width", type=int, choices=[390,1180], default=1180)
    args = parser.parse_args()
    with tempfile.TemporaryDirectory(dir=ROOT / "dist") as temporary:
        directory = Path(temporary)
        fixture, html, css, l10n = check_backend(args.exe.resolve(), directory)
        if args.ui_source:
            html = (ROOT / "components/pulselink/ui/index.html").read_text(encoding="utf-8")
            css = (ROOT / "components/pulselink/ui/glass.css").read_bytes()
            l10n = (ROOT / "components/pulselink/ui/l10n.js").read_bytes()
            print("SOURCE UI preview: not an embedded-binary UI result", flush=True)
        if args.ui or args.ui_single:
            check_ui(fixture, html, css, l10n, directory, single=args.ui_single,height=args.ui_height,single_width=args.ui_single_width)
