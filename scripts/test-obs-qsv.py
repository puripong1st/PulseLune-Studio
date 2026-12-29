"""Offline OBS QSV test. Isolated portable OBS, moving pattern, no accounts or desktop capture."""
import ctypes as c, json, os, shutil, subprocess, sys, time, tempfile
from pathlib import Path
src = Path(r'C:\Program Files\obs-studio')
dest = Path(__file__).resolve().parents[1]/'dist'/'validation'
dest.mkdir(parents=True,exist_ok=True)
root = Path(tempfile.mkdtemp(prefix='obs-qa-',dir=dest))
print(root,flush=True)
ignore = shutil.ignore_patterns('*.pdb')
for part in ['bin','data','core']:
    shutil.copytree(src/part,root/part,ignore=ignore)
cfg=root/'config/obs-studio'
profile=cfg/'basic/profiles/Test'
profile.mkdir(parents=True)
scenes=cfg/'basic/scenes'
scenes.mkdir()
clip=root/'motion.mkv'
with subprocess.Popen(['ffmpeg','-loglevel','error','-f','rawvideo','-pix_fmt','yuv420p','-s','1920x1080','-r','60','-i','pipe:0','-c:v','mpeg4','-q:v','5',str(clip)],stdin=subprocess.PIPE) as enc:
    uv=bytes([128])*(1920*1080//2)
    pattern=bytes(range(16,236))*20
    for frame in range(120):
        line=pattern[frame*16:frame*16+1920]
        enc.stdin.write((line*54+line[::-1]*54)*10+uv)
    enc.stdin.close()
    assert enc.wait()==0
lua=root/'stop.lua'
lua.write_text("""obs=obslua
function stop()
 if obs.obs_frontend_recording_active() then
  obs.obs_frontend_recording_stop()
  obs.timer_remove(stop)
 end
end
function script_load(settings)
 obs.timer_add(stop,25000)
end
""")
def save(p,data):
    p.write_text(json.dumps(data),encoding='utf8')
def close_window(proc):
    user=c.windll.user32
    @c.WINFUNCTYPE(c.c_bool,c.c_void_p,c.c_void_p)
    def each(hwnd,_):
        pid=c.c_ulong()
        user.GetWindowThreadProcessId(c.c_void_p(hwnd),c.byref(pid))
        if pid.value==proc.pid and user.IsWindowVisible(c.c_void_p(hwnd)):
            user.PostMessageW(c.c_void_p(hwnd),16,0,0)
        return True
    user.EnumWindows(each,0)
for name in sys.argv[1:] or ['baseline','fast']:
    w,h,tu,scale={'baseline':(1706,960,'TU4',4),'fast':(1920,1080,'TU7',0),'720':(1280,720,'TU7',0),
                  'cpu':(1920,1080,'veryfast',0),'cpu720':(1280,720,'veryfast',0)}[name]
    for file in ['global.ini','user.ini']:
        (cfg/file).write_text('[General]\nFirstRun=true\nLastVersion=553648131\nEnableAutoUpdates=false\n[Basic]\nProfile=Test\nProfileDir=Test\nSceneCollection=Test\nSceneCollectionFile=Test\n[BasicWindow]\nPreviewEnabled=true\n')
    out=root/name
    out.mkdir()
    (profile/'basic.ini').write_text(f"""[General]
Name=Test
[Video]
BaseCX=1920
BaseCY=1080
OutputCX={w}
OutputCY={h}
FPSCommon=60
FPSType=0
ScaleType=lanczos
ColorFormat=NV12
[Output]
Mode=Advanced
[AdvOut]
Encoder={'obs_x264' if name.startswith('cpu') else 'obs_qsv11_v2'}
ApplyServiceSettings=false
RescaleFilter={scale}
RescaleRes={w}x{h}
RecEncoder=none
RecType=Standard
RecFilePath={out.as_posix()}
RecFormat2=mkv
RecTracks=1
""")
    save(profile/'streamEncoder.json',dict(bitrate=6000,target_usage=tu,rate_control='CBR',profile='main',bframes=0,keyint_sec=2,latency='normal'))
    if name.startswith('cpu'):
        save(profile/'streamEncoder.json',dict(bitrate=6000,rate_control='CBR',preset=tu,profile='high',keyint_sec=2))
    save(scenes/'Test.json',dict(name='Test',current_scene='Scene',current_program_scene='Scene',sources=[
        dict(name='Pattern',id='ffmpeg_source',settings=dict(is_local_file=True,local_file=clip.as_posix(),looping=True,hw_decode=True)),
        dict(name='Scene',id='scene',settings=dict(items=[dict(name='Pattern',visible=True,id=1)]))],
        modules={'scripts-tool':[dict(path=lua.as_posix(),settings={})]}))
    previous=set((cfg/"logs").glob("*.txt"))
    folder=root/'bin/64bit'
    proc=subprocess.Popen([str(folder/'obs64.exe'),'--portable','--multi','--disable-updater','--startrecording'],cwd=folder)
    for i in range(65):
        time.sleep(1)
        logs=sorted(set((cfg/'logs').glob('*.txt')) - previous)
        if proc.poll() is not None or (logs and 'Recording Stop' in logs[-1].read_text(errors='ignore')):
            break
    if proc.poll() is None:
        close_window(proc)
        proc.wait(timeout=15)
    log=logs[-1].read_text(errors='ignore')
    for line in log.splitlines():
        if any(t in line for t in ['skipped frames','lagged frames','Total drawn','Total frames output','target_usage','preset:','width:','height:','Recording Start','Recording Stop','Pattern','failed to start']):
            print(name,line,flush=True)
    assert 'Recording Start' in log and 'Recording Stop' in log and tu in log and 'Pattern' in log and list(out.glob('*.mkv'))
