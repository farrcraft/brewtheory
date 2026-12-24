(()=>{ if(window.__p) return 'already';
const css=new CSSStyleSheet(); css.replaceSync(`
 body{margin:0} #probe{padding:0 16px 16px} #probe header{height:3.5rem;display:flex;align-items:center}
 .plate{height:254px;background:#1d3f8a;color:#fff;border-radius:16px;padding:16px;margin-bottom:16px}
 .plate.sticky{position:sticky;top:0;z-index:1}
 .plate b{font-size:6rem;line-height:.9;display:block;font-family:"Barlow Condensed"}
 .f{margin-bottom:16px} .f label{display:block} .f input{height:3.5rem;width:100%;font-size:1.75rem}
 button{min-height:3rem;min-width:8rem;margin:8px 8px 8px 0} dialog{width:80vw}
`); document.adoptedStyleSheets=[...document.adoptedStyleSheets,css];
const log=[]; const L=(m)=>log.push(m+' | depth='+(history.state?.d??0)+' len='+history.length);
const root=document.getElementById('root'); root.hidden=true; const el=document.createElement('div'); el.id='probe'; document.body.append(el);
const dlg=()=>document.querySelector('dialog');
const render=()=>{const s=history.state?.s??'home'; el.innerHTML='<header id="scr"><h1>'+s+'</h1></header><button id="open">Open calc</button><button id="sheet">Sheet (history)</button><button id="raw">Dialog (no history)</button><dialog><p>Sheet</p><button id="x">Close</button></dialog>';
 document.getElementById('open').onclick=()=>{history.pushState({d:(history.state?.d??0)+1,s:'calc'},'','/calculators/a');L('push calc');render()};
 document.getElementById('sheet').onclick=()=>{history.pushState({...history.state,d:(history.state?.d??0)+1,s:history.state?.s,sheet:1},'');dlg().showModal();L('push sheet')};
 document.getElementById('raw').onclick=()=>{dlg().showModal();L('raw dialog')};
 dlg().addEventListener('cancel',()=>L('cancel event'));dlg().addEventListener('close',()=>L('close event'));};
addEventListener('popstate',()=>{L('popstate'); if(history.state?.sheet){if(!dlg().open)dlg().showModal()}else{ if(dlg()?.open)dlg().close(); const s=history.state?.s??'home'; if(el.querySelector('h1')?.textContent!==s)render()}});
const r=(e)=>{const b=e.getBoundingClientRect();return {x:b.x,y:Math.round(b.y*10)/10,w:Math.round(b.width*10)/10,h:Math.round(b.height*10)/10}};
const layout=(sticky)=>{el.innerHTML='<header><h1>Calculator</h1></header><div class="plate '+(sticky?'sticky':'')+'"><b>18.4</b><p>Result, scale below</p></div>'+['one','two','three','four'].map((n,i)=>'<div class="f"><label>Input '+n+'</label><input id="i'+i+'" type="text" inputmode="decimal"></div>').join('')};
const measure=()=>{const v=visualViewport,p=el.querySelector('.plate')&&r(el.querySelector('.plate'));const a=document.activeElement;const bottom=v.offsetTop+v.height;const o={inner:[innerWidth,innerHeight],client:document.documentElement.clientHeight,vv:[v.width,Math.round(v.height),Math.round(v.offsetTop),v.scale],scrollY:Math.round(scrollY),plate:p,active:a?.id,field:a&&a!==document.body?r(a):null};if(p)o.plateVisible=Math.round(Math.max(0,Math.min(p.y+p.h,bottom)-Math.max(p.y,v.offsetTop)));if(o.field)o.fieldVisible=o.field.y+o.field.h<=bottom&&o.field.y>=v.offsetTop&&!(p&&o.field.y<p.y+p.h&&o.field.y+o.field.h>p.y);return o};
const text=()=>{const mk=(st)=>{const s=document.createElement('span');s.style.cssText='position:absolute;white-space:nowrap;line-height:1;font-family:Arial,sans-serif;'+st;s.textContent='Hxg0123456789';el.append(s);const o={w:s.getBoundingClientRect().width,h:s.getBoundingClientRect().height,fs:getComputedStyle(s).fontSize};s.remove();return o};const box=document.createElement('div');box.style.cssText='width:10rem;height:1px';el.append(box);const bw=box.getBoundingClientRect().width;box.remove();return{root:getComputedStyle(document.documentElement).fontSize,rem1:mk('font-size:1rem'),px16:mk('font-size:16px'),rem6:mk('font-size:6rem'),rem10box:bw,dpr:devicePixelRatio,inner:[innerWidth,innerHeight]}};
window.__p={log,render,layout,measure,text,r,dlg};render();return 'ok';})()