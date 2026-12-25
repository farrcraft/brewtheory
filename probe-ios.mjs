// Throwaway probe for PLAN-0004/T3: node probe-ios.mjs <udid> <app> <out> <tag>
import {execFileSync} from 'node:child_process'; import {writeFileSync,mkdirSync,readFileSync,existsSync,renameSync} from 'node:fs'; import http from 'node:http';
// fetch gives up after 5 minutes without headers; starting WebDriverAgent can take longer.
const req=(method,url,b)=>new Promise((ok,no)=>{const d=b?JSON.stringify(b):undefined;const r=http.request(url,{method,agent:false,headers:{'content-type':'application/json',...(d?{'content-length':Buffer.byteLength(d)}:{})}},(res)=>{let t='';res.on('data',c=>t+=c);res.on('end',()=>ok({status:res.statusCode,text:t}))});r.on('error',no);r.end(d)});
const [udid,app,out,tag]=process.argv.slice(2); mkdirSync(out,{recursive:true});
const B='http://127.0.0.1:4723'; const R={}; const save=()=>writeFileSync(out+'/'+tag+'.json',JSON.stringify(R,null,1));
const sleep=ms=>new Promise(r=>setTimeout(r,ms));
let S; const w=async(m,p,b)=>{const r=await req(m,B+p,b);const j=JSON.parse(r.text);if(r.status>=400)throw new Error(p+': '+JSON.stringify(j.value).slice(0,600));return j.value};
const s=(m,p,b)=>w(m,'/session/'+S+p,b);
const start=async()=>{const v=await w('POST','/session',{capabilities:{alwaysMatch:{platformName:'iOS','appium:automationName':'XCUITest','appium:udid':udid,'appium:app':app,'appium:noReset':true,'appium:connectHardwareKeyboard':false,'appium:forceSimulatorSoftwareKeyboardPresence':true,'appium:webviewConnectTimeout':90000,'appium:wdaLaunchTimeout':600000,'appium:wdaStartupRetries':3,'appium:wdaLocalPort':tag==='main'?8100:8101,'appium:mjpegServerPort':tag==='main'?9100:9101,'appium:newCommandTimeout':600}}});S=v.sessionId};
const ctx=async(name)=>{for(let i=0;i<30;i++){const c=await s('GET','/contexts');const f=c.find(x=>x.startsWith(name));if(f){await s('POST','/context',{name:f});return f}await sleep(2000)}throw new Error('no context '+name)};
let dir,n=0; const chan=async(text)=>{n++;const o=dir+'/'+n+'.out';writeFileSync(dir+'/.tmp',text);renameSync(dir+'/.tmp',dir+'/'+n+'.js');for(let i=0;i<300;i++){if(existsSync(o)){const t=readFileSync(o,'utf8');if(t)return t}await sleep(100)}throw new Error('no answer to '+text.slice(0,80))};
export const web=async(js)=>{const t=JSON.parse(await chan("(function(){try{var v=("+js+");return JSON.stringify(v===undefined?null:v)}catch(e){return JSON.stringify('JSERR '+e)}})()"));return typeof t==='string'?JSON.parse(t):t};
const nat=async()=>{};
const EL='element-6066-11e4-a52e-4f735466cecf';
const tap=async(xp)=>{await nat();const e=await s('POST','/element',{using:'xpath',value:xp});await s('POST','/element/'+e[EL]+'/click',{});await sleep(1500)};
const btn=n=>tap('//XCUIElementTypeButton[@name="'+n+'"]');
const swipes={drag:()=>s('POST','/execute/sync',{script:'mobile: dragFromToForDuration',args:[{duration:0.5,fromX:0,fromY:420,toX:350,toY:420}]}),
 velocity:()=>s('POST','/execute/sync',{script:'mobile: dragFromToWithVelocity',args:[{pressDuration:0,holdDuration:0,velocity:800,fromX:0,fromY:420,toX:350,toY:420}]}),
 w3c:()=>s('POST','/actions',{actions:[{type:'pointer',id:'f',parameters:{pointerType:'touch'},actions:[{type:'pointerMove',duration:0,x:1,y:420},{type:'pointerDown',button:0},{type:'pointerMove',duration:250,x:350,y:420},{type:'pointerUp',button:0}]}]})};
let kind='w3c'; const swipe=async(k)=>{await swipes[k||kind]();await sleep(2000)};
const shot=n=>execFileSync('xcrun',['simctl','io',udid,'screenshot',out+'/'+tag+'-'+n+'.png']);
const st=()=>web("{log:__p.log.slice(),path:location.pathname,dlg:__p.dlg()&&__p.dlg().open,h:document.querySelector('#probe h1')&&document.querySelector('#probe h1').textContent}");
const step=async(n,f)=>{try{R[n]=await f()}catch(e){R[n]='FAILED '+e.message;try{shot('fail-'+n.replace(/\W/g,'_'))}catch{}}console.log(n,JSON.stringify(R[n]));save()};
const size=v=>execFileSync('xcrun',['simctl','ui',udid,'content_size',v]);
if(udid==='desktop'){dir=app;console.log(JSON.stringify([await web('__p.text()'),await web('({l:location.href})'),await web('nope()')]));process.exit(0)}
size('large'); const T0=Date.now(); await start(); console.log('session after',(Date.now()-T0)/1000,'s'); await sleep(4000);
dir=execFileSync('xcrun',['simctl','get_app_container',udid,'com.farrcraft.brewtheory','data'],{encoding:'utf8'}).trim()+'/tmp/bt-probe'; console.log(dir, existsSync(dir));
await step('env',()=>web("{ua:navigator.userAgent,inner:[innerWidth,innerHeight],vv:[visualViewport.width,visualViewport.height],probe:!!window.__p}"));
if(tag==='main'){
 const depth=()=>web('(history.state&&history.state.d)||0');
 for(const on of ['off','on']){ await step('gesture '+on,async()=>JSON.parse(await chan('//swipe '+on)));
  for(const k of Object.keys(swipes)) await step('swipe '+on+' '+k,async()=>{while(await depth()>0){await web('(history.back(),1)');await sleep(700)}await btn('Open calc');const a=await depth();await swipe(k);const b=await depth();if(b<a)kind=k;return [a,b]});}
 await step('sheet',async()=>{while(await depth()>0){await web('(history.back(),1)');await sleep(700)}await web('(__p.log.length=0,1)');await btn('Open calc');await btn('Sheet (history)');const a=await st();await swipe();shot('swipe-sheet');const b=await st();await swipe();const c=await st();await swipe();return [a,b,c,await st()]});
 await step('noGesture',async()=>{await web("(document.querySelector('#open').click(),1)");await sleep(800);const a=await depth();await swipe();return [a,await depth()]});
 await step('sheet no history',async()=>{while(await depth()>0){await web('(history.back(),1)');await sleep(700)}await btn('Open calc');await btn('Dialog (no history)');await swipe();return st()});
 const M="(function(){var a=__p.text();var s=document.createElement('span');s.style.cssText='position:absolute;font:-apple-system-body';s.textContent='H';document.body.append(s);a.sysBody=getComputedStyle(s).fontSize;s.remove();return a})()";
 const root=v=>web("(document.documentElement.style.font='"+v+"',1)");
 for(const z of ['large','extra-large','extra-extra-extra-large','accessibility-medium','accessibility-large','accessibility-extra-large','accessibility-extra-extra-large','accessibility-extra-extra-extra-large']){
  await step('text '+z,async()=>{size(z);await sleep(2500);await root('');const plain=await web(M);await root('-apple-system-body');await sleep(300);const sys=await web(M);await root('');return {plain,sys,alive:await web('!!window.__p&&__p.log.length')}});}
 await step('liveRoot',async()=>{size('large');await sleep(2000);await root('-apple-system-body');const a=await web(M);size('accessibility-medium');await sleep(3000);const b=await web(M);shot('live');return [a.root,b.root]});
 size('large'); await root('');
}
const field=async(i)=>{await nat();const es=await s('POST','/elements',{using:'class name',value:'XCUIElementTypeTextField'});await s('POST','/element/'+es[i][EL]+'/click',{});await sleep(2500)};
const setups={static:'',sticky:'',container:"var e=document.getElementById('probe');document.body.style.overflow='hidden';e.style.cssText='position:fixed;left:0;right:0;overflow-y:auto;scroll-padding-top:262px';var u=function(){e.style.top=visualViewport.offsetTop+'px';e.style.height=visualViewport.height+'px';var a=document.activeElement;a&&a.matches('input')&&a.scrollIntoView({block:'nearest'})};u();visualViewport.addEventListener('scroll',u);visualViewport.addEventListener('resize',u);"};
for(const [n,set] of Object.entries(setups)){
 await step('kb '+n,async()=>{await web("(location.reload(),1)");await sleep(4000);await web("(function(){__p.layout("+(n!=='static')+");scrollTo(0,0);"+set+"return 1})()");await sleep(500);const o={closed:await web('__p.measure()')};
  for(const i of [0,1,3]){try{if(i===3){await web("(document.getElementById('i3').focus(),1)");await sleep(1500)}else await field(i)}catch(e){o['tap'+i]='FAILED '+e.message.slice(0,200);continue}o['tap'+i]=await web('__p.measure()');shot('kb-'+n+'-'+i)}
  await nat();try{const k=await s('POST','/element',{using:'class name',value:'XCUIElementTypeKeyboard'});o.keyboard=await s('GET','/element/'+k[EL]+'/rect')}catch(e){o.keyboard=e.message.slice(0,200)}
  const keys=await s('POST','/elements',{using:'class name',value:'XCUIElementTypeKey'}).catch(()=>[]);o.keys=[];for(const k of keys.slice(0,14))o.keys.push(await s('GET','/element/'+k[EL]+'/attribute/name'));return o});
}
await step('safe',()=>web("(function(){var d=document.createElement('div');d.style.cssText='position:fixed;padding:env(safe-area-inset-top) 0 env(safe-area-inset-bottom)';document.body.append(d);var c=getComputedStyle(d);return [c.paddingTop,c.paddingBottom]})()"));
await w('DELETE','/session/'+S).catch(()=>{});
