// Local headless integration check. Uses a dedicated browser profile and closes only that browser.
import assert from 'node:assert/strict';
import {createSocket} from "node:dgram";
import {readdirSync, existsSync, mkdtempSync, readFileSync, rmSync} from 'node:fs';
import {basename, dirname, join} from 'node:path';
import {fileURLToPath} from 'node:url';
import {spawn} from 'node:child_process';
const root = dirname(dirname(fileURLToPath(import.meta.url)));
const base = process.argv[2] || 'http://127.0.0.1:48380';
const browser = ['C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe',
  'C:/Program Files/Microsoft/Edge/Application/msedge.exe'].find(existsSync);
assert(browser, 'Microsoft Edge is required');
const profile = mkdtempSync(join(root, 'dist/ui313-'));
assert.equal(dirname(profile), join(root,'dist'));
assert(basename(profile).startsWith('ui313-'));
const child = spawn(browser, ['--headless=new', '--remote-debugging-port=0',
  `--user-data-dir=${profile}`, '--no-first-run', '--disable-extensions',
  '--disable-background-networking', '--window-size=1180,800', 'about:blank'],
  {windowsHide:true, stdio:'ignore'});
const pause = ms => new Promise(resolve => setTimeout(resolve, ms));
let socket, serial = 0;
const pending = new Map(), errors = [];
function cdp(method, params={}) {
  return new Promise((resolve, reject) => {
    const id = ++serial;
    const timer = setTimeout(() => {pending.delete(id); reject(new Error(`${method} timeout`));}, 25000);
    pending.set(id, {resolve, reject, timer});
    socket.send(JSON.stringify({id, method, params}));
  });
}
async function evaluate(expression) {
  const result = await cdp('Runtime.evaluate', {expression, awaitPromise:true, returnByValue:true})
    .catch(e=>{throw new Error(e.message+' at '+expression.slice(0,55));});
  if (result.exceptionDetails) throw new Error(result.exceptionDetails.text);
  return result.result.value;
}
async function waitFor(expression, label) {
  for (let i=0;i<100;i++) {
    if (await evaluate(expression)) return;
    await pause(100);
  }
  throw new Error(`UI timeout: ${label}`);
}
try {
  const active = join(profile, 'DevToolsActivePort');
  for (let i=0;!existsSync(active)&&i<100;i++) await pause(100);
  assert(existsSync(active), 'Edge debugging did not start');
  const port = Number(readFileSync(active,'utf8').split('\n')[0]);
  const pages = await (await fetch(`http://127.0.0.1:${port}/json/list`)).json();
  socket = new WebSocket(pages.find(page=>page.type==='page').webSocketDebuggerUrl);
  socket.addEventListener('message', event => {
    const message = JSON.parse(event.data);
    if (message.method === 'Runtime.exceptionThrown') errors.push(message.params.exceptionDetails.text);
    const call = pending.get(message.id);
    if (call) {clearTimeout(call.timer); pending.delete(message.id);
      message.error ? call.reject(new Error(message.error.message)) : call.resolve(message.result);}
  });
  await new Promise((resolve,reject)=>{socket.addEventListener('open',resolve,{once:true}); socket.addEventListener('error',reject,{once:true});});
  await cdp('Runtime.enable');
  await cdp('Page.enable');
  await cdp('Page.navigate',{url:base});
  await waitFor('typeof initialized !== "undefined" && initialized && displayReady', 'initialization and display enumeration');
  assert.equal(await evaluate('state?.config?.setup_completed'), false, 'fresh profile starts with wizard open');
  assert.equal(await evaluate('wizStep'), 1);
  await evaluate('$("wizNextBtn").click();');
  await waitFor('wizStep===2', 'wizard step 1 -> 2');
  await evaluate('$("wizPreviewScreenBtn").click();');
  await waitFor('!$("wizScreenPreview").hidden && $("wizScreenPreview").naturalWidth>0', 'wizard preview');
  await evaluate('$("wizNextBtn").click();');
  await waitFor('wizStep===3', 'wizard step 2 -> 3');
  await evaluate('refresh(true)');
  assert.equal(await evaluate('wizStep'), 3, 'refresh(true) must not reset wizard step 3 -> 1');
  await evaluate('$("wizVoice").value="crisp"; $("wizNextBtn").click();');
  await waitFor('wizStep===4', 'wizard step 3 -> 4');
  await evaluate('refresh(true)');
  await pause(250);
  assert.equal(await evaluate('wizStep'), 4, 'wizard step 3 -> 4 must not bounce back to step 1');
  assert.equal(await evaluate('!$("firstRunWizard").hidden'), true);
  await evaluate('$("wizNextBtn").click();');
  await waitFor('wizStep===5', 'wizard step 4 -> 5');
  await evaluate('refresh(true)');
  await pause(250);
  assert.equal(await evaluate('wizStep'), 5, 'wizard step 4 -> 5 must not bounce back to step 1');
  await evaluate('$("wizSkipAllBtn").click();');
  await waitFor('state?.config?.setup_completed===true', 'wizard completion');
  await evaluate('setPage("screen"); $("reqScreenPreviewBtn").click();');
  await waitFor('!$("sourceDrawCanvas").hidden && typeof previewBaseImg!=="undefined" && previewBaseImg?.naturalWidth>0', 'screen preview');
  const preview = await evaluate('({w:$("sourceDrawCanvas").width,h:$("sourceDrawCanvas").height,startDisabled:$("start").disabled})');
  assert(preview.w>0 && preview.h>0 && !preview.startDisabled);
  await evaluate('(async()=>{$("target").value="127.0.0.1";$("bitrateMbps").value="12";$("adaptive").checked=false;await saveScreen();await refresh(true)})()');
  let previousOrigin = await evaluate('performance.timeOrigin');
  await cdp('Page.reload');
  await waitFor(`performance.timeOrigin>${previousOrigin}`, 'new document after first reload');
  await waitFor('typeof initialized !== "undefined" && initialized && displayReady && state?.config?.screen?.bitrate_kbps===12000', 'saved bitrate reload');
  assert.equal(await evaluate('$("adaptive").checked'),false);
  await evaluate('(async()=>{$("adaptive").checked=true;await saveScreen();await refresh(true)})()');
  previousOrigin = await evaluate('performance.timeOrigin');
  await cdp('Page.reload');
  await waitFor(`performance.timeOrigin>${previousOrigin}`, 'new document after second reload');
  await waitFor('typeof initialized !== "undefined" && initialized && displayReady && state?.config?.screen?.adaptive===true', 'adaptive reload');
  assert.equal(await evaluate('state.config.screen.bitrate_kbps'),12000);
  const notices = await evaluate(`(()=>{
    const result = [null, {moonlight_needs_stop:true}, {moonlight_needs_stop:true,streaming:true},
      {moonlight_needs_stop:true,recording:true}, {moonlight_needs_stop:false}].map(st=>{
      showMoonlightNotice(st);
      return [$("obsMoonlight").hidden,$("stopObsMoonlight").disabled];
    });
    return result;
  })()`);
  assert.deepEqual(notices,[[true,false],[false,false],[false,true],[false,true],[true,false]]);
  for(const action of ["close_local_moonlight","stop_moonlight"]){
    const denied = await fetch(base+"/api/obs/command",{method:"POST",headers:{"Content-Type":"application/json"},body:JSON.stringify({action,confirmed:false})});
    assert.equal(denied.status,400);
  }
  console.log("Moonlight prompt and unconfirmed-command guards PASS");
  if (process.argv.includes('--logs')) {
    assert.equal(new URL(base).hostname,'127.0.0.1');
    assert.equal(await evaluate('state.config.target_ip'),'127.0.0.1');
    assert.equal((await fetch(base+'/api/logs/sender-video')).status,204);
    const sink=createSocket('udp4');
    await new Promise(resolve=>sink.bind(0,'127.0.0.1',resolve));
    let packets=0;
    sink.on('message',()=>{packets++});
    const post=(path,data)=>fetch(base+path,{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(data)});
    const controller=new AbortController();
    try {
      assert.equal((await post('/api/screen/start',{target_ip:'127.0.0.1',display:''})).status,200);
      const stream=await fetch(base+'/stream/screen',{signal:controller.signal,
        headers:{'X-PulseLune-H264':'1','X-PulseLune-UDP-Video':String(sink.address().port)}});
      assert(stream.ok);
      await pause(4200);
    } finally {
      await post('/api/screen/stop',{});
      controller.abort();
      sink.close();
    }
    await cdp('Browser.setDownloadBehavior',{behavior:'allow',downloadPath:profile});
    await evaluate('setPage("system"); $("exportVideoLogs").click()');
    const file=()=>readdirSync(profile).find(f=>/^PulseLune-Sender-.*[.]jsonl$/.test(f));
    for(let i=0;i<100&&!file();i++)await pause(100);
    assert(file(),'expected downloaded log');
    const text=readFileSync(join(profile,file()),'utf8');
    assert(!/127[.]0[.]0[.]1|target_ip|hwnd|pairing|token|window_title/i.test(text));
    const samples=text.trim().split('\n').map(line=>JSON.parse(line)).filter(r=>r.event==='sample');
    assert(samples.length>=2 && packets>0);
    assert(samples.some(s=>s.timing.dxgi_wait.count>0 && s.counts.udp_sent>0));
    console.log(JSON.stringify({download:'PASS',packets,samples:samples.length,first:samples[0]}));
  }
  assert.deepEqual(errors,[]);
  console.log(JSON.stringify({ui:'PASS',wizard_preview:true,preview,adaptive_persistence:true,js_errors:errors}));
} finally {
  if(socket?.readyState===WebSocket.OPEN) {try{await cdp('Browser.close');}catch{} socket.close();}
  for(let i=0;child.exitCode===null&&i<30;i++) await pause(100);
  if(child.exitCode===null) child.kill();
  for(let i=0;i<15;i++){try{rmSync(profile,{recursive:true,force:true});break;}catch{await pause(100);}}
}
