// Local headless integration check. Uses a dedicated browser profile and closes only that browser.
import assert from 'node:assert/strict';
import {existsSync, mkdtempSync, readFileSync, rmSync} from 'node:fs';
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
    const timer = setTimeout(() => {pending.delete(id); reject(new Error(`${method} timeout`));}, 10000);
    pending.set(id, {resolve, reject, timer});
    socket.send(JSON.stringify({id, method, params}));
  });
}
async function evaluate(expression) {
  const result = await cdp('Runtime.evaluate', {expression, awaitPromise:true, returnByValue:true});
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
  await evaluate('showWizard(2); $("wizPreviewScreenBtn").click();');
  await waitFor('!$("wizScreenPreview").hidden && $("wizScreenPreview").naturalWidth>0', 'wizard preview');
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
  await waitFor('typeof initialized !== "undefined" && initialized && state?.config?.screen?.bitrate_kbps===12000', 'saved bitrate reload');
  assert.equal(await evaluate('$("adaptive").checked'),false);
  await evaluate('(async()=>{$("adaptive").checked=true;await saveScreen();await refresh(true)})()');
  previousOrigin = await evaluate('performance.timeOrigin');
  await cdp('Page.reload');
  await waitFor(`performance.timeOrigin>${previousOrigin}`, 'new document after second reload');
  await waitFor('typeof initialized !== "undefined" && initialized && state?.config?.screen?.adaptive===true', 'adaptive reload');
  assert.equal(await evaluate('state.config.screen.bitrate_kbps'),12000);
  assert.deepEqual(errors,[]);
  console.log(JSON.stringify({ui:'PASS',wizard_preview:true,preview,adaptive_persistence:true,js_errors:errors}));
} finally {
  if(socket?.readyState===WebSocket.OPEN) {try{await cdp('Browser.close');}catch{} socket.close();}
  for(let i=0;child.exitCode===null&&i<30;i++) await pause(100);
  if(child.exitCode===null) child.kill();
  for(let i=0;i<15;i++){try{rmSync(profile,{recursive:true,force:true});break;}catch{await pause(100);}}
}
