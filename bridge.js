(async()=>{const $=(s,r=document)=>r.querySelector(s),$$=(s,r=document)=>[...r.querySelectorAll(s)];
const post=(k,v)=>window.ipc.postMessage(JSON.stringify({k,v}));
const on=(e,f)=>e.addEventListener('click',ev=>{ev.preventDefault();f(ev)});
const h=$('header'),logo=h.firstElementChild.firstElementChild;
const li=$('img',logo);if(li)li.src='data:image/svg+xml;base64,'+btoa(atob(li.src.split(',')[1]).replace(/#CEEB62/gi,S.accent));
on($('[aria-label=Minimize]'),()=>post('min'));on($('[aria-label=Close]'),()=>post('close'));
const accent=S.accent,thumb=S.dark?'rgba(255,255,255,.22)':'rgba(0,0,0,.25)',band=`linear-gradient(${accent},color-mix(in srgb,${accent} 25%,transparent) 50%,${accent})`;
document.head.appendChild(document.createElement('style')).textContent=`html,body{height:100%;overflow:hidden}
body>div{position:relative;height:100vh;min-height:0!important;padding:4px;border:0}
body>div::after{content:'';position:absolute;inset:0;z-index:50;padding:4px;border-radius:10px;background:${band};pointer-events:none;
-webkit-mask:linear-gradient(#000 0 0) content-box,linear-gradient(#000 0 0);-webkit-mask-composite:xor;mask-composite:exclude}
main{min-height:0;overflow-y:auto;scrollbar-gutter:stable}main>*{flex-shrink:0}
#rec{overflow:hidden;scrollbar-gutter:auto}
#rec>section:last-child{flex:1 1 0;min-height:0}
#rec>section:last-child .grid{flex:1;min-height:0;grid-template-rows:repeat(2,minmax(0,130px));align-content:start}
#rec article{min-height:0;overflow:hidden}
#rec article>div:first-child{flex:1 1 0;min-height:0;aspect-ratio:auto}
#rec article>div:first-child>img{position:absolute;inset:0}
#rec article>div:last-child{flex-shrink:0}
*{cursor:default!important;user-select:none}textarea,input[type=text],input:not([type]){cursor:text!important;user-select:text}
::-webkit-scrollbar{width:5px;height:5px}::-webkit-scrollbar-thumb{background:${thumb};border-radius:3px}::-webkit-scrollbar-track{background:transparent}`;
h.onmousedown=e=>{if(e.button===0&&!e.target.closest('button'))post('drag')};
const [rec,lib,stg]=$$('main');rec.id='rec';const navs=$$('nav a'),NA=navs[0].className,NO=navs[1].className;
[rec,lib,stg].forEach(m=>m.style.paddingRight=parseFloat(getComputedStyle(m).paddingLeft)-5+'px');
const tab=i=>{[rec,lib,stg].forEach((m,j)=>m.hidden=i!==j);navs.forEach((a,j)=>a.className=j===i?NA:NO);$('#footer')?.remove();[rec,lib,stg][i].scrollTop=0;if(i===2)build();sessionStorage.tab=i};
navs.forEach((a,i)=>on(a,()=>tab(i)));
const save=async v=>{post('set',v);setTimeout(refresh,250)};
// templates taken from the stitch markup
const rt=$('#replay-toggle'),audio=$$('.audio-switch',rec),len=$$('.length-btn',rec),mic=$('#mic-slider');
const st=$$('section',stg),T={card:st[0].className,h2:st[0].children[0].className,row:st[0].children[2].className,label:st[0].children[2].children[0].className,
key:st[0].children[2].children[1].className,sel:$('#res-select').className,sw:$('[role=switch]',stg).className,bar:stg.lastElementChild.cloneNode(true)};
const paintSw=(b,v)=>{b.setAttribute('aria-checked',v);b.classList.toggle('bg-primary',v);b.classList.toggle('justify-end',v);b.classList.toggle('justify-start',!v);
b.classList.toggle(S.dark?'bg-surface-well':'bg-light-surface-well',!v);const k=b.firstElementChild;k.classList.toggle('bg-on-primary',v);k.classList.toggle(S.dark?'bg-on-surface-muted':'bg-light-on-surface-muted',!v)};
const bind=(b,key)=>on(b,()=>{S.cfg[key]=!S.cfg[key];paintSw(b,S.cfg[key]);save({[key]:S.cfg[key]})});
on(rt,()=>{S.running=!S.running;paintSw(rt,S.running);post('running',S.running)});
bind(audio[0],'system_audio');bind(audio[1],'microphone');
const LA=len[0].className,LO=len[1].className,L=[30,60,120];
len.forEach((b,i)=>on(b,()=>{S.cfg.replay_seconds=L[i];paint();save({replay_seconds:L[i]})}));
mic.oninput=()=>{$('#mic-fill').style.width=Math.min(mic.value,100)+'%';$('#mic-value').textContent=mic.value+'%'};
mic.onchange=()=>save({microphone_volume:+mic.value});
const clip=$('#clip-that-btn'),prof=clip.previousElementSibling;on(clip,()=>{post('save');setTimeout(refresh,1500)});on(prof,()=>tab(2));
const secs=$$(':scope>section',lib),recent=$(':scope>section:last-child .grid',rec),grid=secs[2];
const tpl=recent.firstElementChild.cloneNode(true),chips=$$('button',secs[1]),CA=chips[0].className,CO=chips[1].className,chip=chips[0].cloneNode(true);
const time=s=>s?String(s/60|0).padStart(2,'0')+':'+String(s%60).padStart(2,'0'):'--:--';
const I={r5:'M480-80q-75 0-140.5-28T225-185q-49-49-77-114.5T120-440h60q0 125 87.5 212.5T480-140q125 0 212.5-87.5T780-440q0-125-85-212.5T485-740h-22l73 73-42 42-147-147 147-147 41 41-78 78h23q75 0 140.5 28T735-695q49 49 77 114.5T840-440q0 75-28 140.5T735-185q-49 49-114.5 77T480-80ZM380-310v-50h127v-56H380v-155h176v49H430v57h92q14 0 24 10t10 24v87q0 14-10 24t-24 10H380Z',f5:'M480-80q-75 0-140.5-28T225-185q-49-49-77-114.5T120-440q0-75 28-140.5T225-695q49-49 114.5-77T480-800h21l-78-78 41-41 147 147-147 147-41-41 74-74h-17q-125.36 0-212.68 87.32Q180-565.36 180-440q0 125.36 87.32 212.68Q354.64-140 480-140q125.36 0 212.68-87.32Q780-314.64 780-440h60q0 75-28 140.5T735-185q-49 49-114.5 77T480-80ZM380-310v-50h127v-56H380v-155h176v49H430v57h92q14.45 0 24.22 9.77Q556-445.45 556-431v87q0 14.45-9.78 24.23Q536.45-310 522-310H380Z',vol:'M560-131v-62q97-28 158.5-107.5T780-481q0-101-61-181T560-769v-62q124 28 202 125.5T840-481q0 127-78 224.5T560-131ZM120-360v-240h160l200-200v640L280-360H120Zm420 48v-337q55 17 87.5 64T660-480q0 57-33 104t-87 64ZM420-648 307-540H180v120h127l113 109v-337Zm-94 168Z',mute:'M813-56 681-188q-28 20-60.5 34.5T553-131v-62q23-7 44.5-15.5T638-231L473-397v237L273-360H113v-240h156L49-820l43-43 764 763-43 44Zm-36-232-43-43q20-34 29.5-71.92Q773-440.85 773-481q0-103.32-60-184.66T553-769v-62q124 28 202 125.5T833-481q0 51-14 100t-42 93ZM643-422l-90-90v-130q47 22 73.5 66t26.5 96q0 15-2.5 29.5T643-422ZM473-592 369-696l104-104v208Zm-60 286v-150l-84-84H173v120h126l114 114Zm-42-192Z',cam:'M479.5-267q72.5 0 121.5-49t49-121.5q0-72.5-49-121T479.5-607q-72.5 0-121 48.5t-48.5 121q0 72.5 48.5 121.5t121 49Zm0-60q-47.5 0-78.5-31.5t-31-79q0-47.5 31-78.5t78.5-31q47.5 0 79 31t31.5 78.5q0 47.5-31.5 79t-79 31.5ZM140-120q-24 0-42-18t-18-42v-513q0-23 18-41.5t42-18.5h147l73-87h240l73 87h147q23 0 41.5 18.5T880-693v513q0 24-18.5 42T820-120H140Zm0-60h680v-513H645l-73-87H388l-73 87H140v513Zm340-257Z',play:'M320-203v-560l440 280-440 280Zm60-280Zm0 171 269-171-269-171v342Z',pause:'M525-200v-560h235v560H525Zm-325 0v-560h235v560H200Zm385-60h115v-440H585v440Zm-325 0h115v-440H260v440Zm0-440v440-440Zm325 0v440-440Z',cut:'M782-114 481-415 364-298q11 17 13.5 33t2.5 35q0 64-43 107T230-80q-64 0-107-43T80-230q0-64 43-107t107-43q18 0 35.5 5t36.5 15l116-116-118-118q-17 8-34.5 11t-35.5 3q-64 0-107-43T80-730q0-64 43-107t107-43q64 0 107 43t43 107q0 19-2.5 36T367-662l514 514v34h-99ZM599-527l-66-66 249-249h99v33L599-527ZM230-640q38 0 64-26t26-64q0-38-26-64t-64-26q-38 0-64 26t-26 64q0 38 26 64t64 26Zm253 183q8 0 13.5-5.5T502-476q0-8-5.5-13.5T483-495q-8 0-13.5 5.5T464-476q0 8 5.5 13.5T483-457ZM230-140q38 0 64-26t26-64q0-38-26-64t-64-26q-38 0-64 26t-26 64q0 38 26 64t64 26Z',full:'M120-120v-193h60v133h133v60H120Zm527 0v-60h133v-133h60v193H647ZM120-647v-193h193v60H180v133h-60Zm660 0v-133H647v-60h193v193h-60Z',back:'m274-450 248 248-42 42-320-320 320-320 42 42-248 248h526v60H274Z',star:'m323-245 157-94 157 95-42-178 138-120-182-16-71-168-71 167-182 16 138 120-42 178Zm-90 125 65-281L80-590l288-25 112-265 112 265 288 25-218 189 65 281-247-149-247 149Zm247-355Z',starred:'m233-120 65-281L80-590l288-25 112-265 112 265 288 25-218 189 65 281-247-149-247 149Z',edit:'M180-180h44l472-471-44-44-472 471v44Zm-60 60v-128l575-574q8-8 19-12.5t23-4.5q11 0 22 4.5t20 12.5l44 44q9 9 13 20t4 22q0 11-4.5 22.5T823-694L248-120H120Zm659-617-41-41 41 41Zm-105 64-22-22 44 44-22-22Z',pick:'M222-214 80-356l42-42 100 99 179-179 42 43-221 221Zm0-320L80-676l42-42 100 99 179-179 42 43-221 221Zm298 244v-60h360v60H520Zm0-320v-60h360v60H520Z',share:'M686-80q-47.5 0-80.75-33.25T572-194q0-8 5-34L278-403q-16.28 17.34-37.64 27.17Q219-366 194-366q-47.5 0-80.75-33.25T80-480q0-47.5 33.25-80.75T194-594q24 0 45 9.3 21 9.29 37 25.7l301-173q-2-8-3.5-16.5T572-766q0-47.5 33.25-80.75T686-880q47.5 0 80.75 33.25T800-766q0 47.5-33.25 80.75T686-652q-23.27 0-43.64-9Q622-670 606-685L302-516q3 8 4.5 17.5t1.5 18q0 8.5-1 16t-3 15.5l303 173q16-15 36.09-23.5 20.1-8.5 43.07-8.5Q734-308 767-274.75T800-194q0 47.5-33.25 80.75T686-80Zm.04-60q22.96 0 38.46-15.54 15.5-15.53 15.5-38.5 0-22.96-15.54-38.46-15.53-15.5-38.5-15.5-22.96 0-38.46 15.54-15.5 15.53-15.5 38.5 0 22.96 15.54 38.46 15.53 15.5 38.5 15.5Zm-492-286q22.96 0 38.46-15.54 15.5-15.53 15.5-38.5 0-22.96-15.54-38.46-15.53-15.5-38.5-15.5-22.96 0-38.46 15.54-15.5 15.53-15.5 38.5 0 22.96 15.54 38.46 15.53 15.5 38.5 15.5Zm492-286q22.96 0 38.46-15.54 15.5-15.53 15.5-38.5 0-22.96-15.54-38.46-15.53-15.5-38.5-15.5-22.96 0-38.46 15.54-15.5 15.53-15.5 38.5 0 22.96 15.54 38.46 15.53 15.5 38.5 15.5ZM686-194ZM194-480Zm492-286Z',del:'M261-120q-24.75 0-42.37-17.63Q201-155.25 201-180v-570h-41v-60h188v-30h264v30h188v60h-41v570q0 24-18 42t-42 18H261Zm438-630H261v570h438v-570ZM367-266h60v-399h-60v399Zm166 0h60v-399h-60v399ZM261-750v570-570Z',ok:'M378-246 154-470l43-43 181 181 384-384 43 43-427 427Z',copy:'M300-200q-24 0-42-18t-18-42v-560q0-24 18-42t42-18h440q24 0 42 18t18 42v560q0 24-18 42t-42 18H300Zm0-60h440v-560H300v560ZM180-80q-24 0-42-18t-18-42v-620h60v620h500v60H180Zm120-180v-560 560Z',zip:'M160-410v-70h640v70H160Zm0-121v-60h640v60H160ZM449-80v-158l-77 76-42-42 149-148 147 148-42 42-75-76v158h-60Zm30-568L331-796l42-42 75 76v-158h60v158l77-76 42 42-148 148Z'};
const svg=n=>'<svg viewBox="0 -960 960 960"><path d="'+I[n]+'"/></svg>';
// Custom tags: the app frame's "body>div" rules must not reach these layers.
const make=(tag,cls,html)=>{const e=document.createElement(tag);e.className=cls;if(html)e.innerHTML=html;if(tag==='button')e.type='button';return e};
{const a=S.accent,n=parseInt(a.slice(1),16),dim=((n>>16)*299+(n>>8&255)*587+(n&255)*114)/1000<130,r=document.documentElement.style;
Object.entries({acc:a,on:dim?'#fff':'#090d10',ink:dim?`color-mix(in srgb,${a} 55%,#fff)`:a,strong:S.dark?a:`color-mix(in srgb,${a} 45%,#000)`,
card:S.dark?'#1a1c21':'#fff',well:S.dark?'#22252b':'#e6e9ef',line:S.dark?'#2e323b':'#cfd5df',bg:S.dark?'#121316':'#f2f4f7',text:S.dark?'#f2f4f7':'#121316'}).forEach(([k,v])=>r.setProperty('--'+k,v))}
document.head.appendChild(make('style','')).textContent=`
.dc-keys{position:absolute;top:4px;right:4px;z-index:2;display:flex;gap:4px}
.dc-key{width:24px;height:24px;display:flex;align-items:center;justify-content:center;border-radius:4px;background:rgba(18,19,22,.9);border:1px solid rgba(255,255,255,.16);color:var(--ink);transition:background .12s,color .12s}
.dc-key:hover{background:var(--acc);border-color:var(--acc);color:var(--on)}
.dc-key.armed{background:#e5484d;border-color:#e5484d;color:#fff}
.dc-key svg{width:15px;height:15px;fill:currentColor}
dc-layer{position:fixed;inset:0;z-index:60;display:flex;flex-direction:column;justify-content:flex-end;padding:12px;background:rgba(0,0,0,.6)}
.dc-sheet{position:relative;padding:16px;background:var(--card);border:1px solid var(--line);border-radius:6px;color:var(--text)}
.dc-sheet::before,.dc-sheet::after{content:'';position:absolute;top:-1px;width:12px;height:12px;border:solid var(--strong);border-width:2px 0 0 2px;left:-1px}
.dc-sheet::after{left:auto;right:-1px;border-width:2px 2px 0 0}
.dc-title{font:700 14px 'Chakra Petch';text-transform:uppercase}
.dc-sub{font:11px 'IBM Plex Mono';opacity:.65;margin:2px 0 8px}
.dc-opt{display:flex;align-items:center;gap:10px;width:100%;height:44px;margin-top:8px;padding:0 12px;border-radius:6px;border:1px solid var(--line);background:var(--well);font:600 13px 'Space Grotesk'}
.dc-opt.main{background:var(--acc);border-color:var(--acc);color:var(--on)}
.dc-opt svg{width:18px;height:18px;fill:currentColor}
.dc-opt small{margin-left:auto;font:10px 'IBM Plex Mono';opacity:.75}
.dc-cancel{display:block;width:100%;height:32px;margin-top:8px;font:700 12px 'Chakra Petch';opacity:.7}
dc-toast{position:fixed;left:16px;right:16px;bottom:24px;z-index:70;padding:10px 12px;background:var(--card);color:var(--text);border:1px solid var(--line);border-left:3px solid var(--strong);border-radius:6px;font:600 12px 'Space Grotesk';text-align:center}`;
let timer;window.toast=(text,stay)=>{let t=$('dc-toast');if(!t){t=make('dc-toast','');document.body.append(t)}t.textContent=text;clearTimeout(timer);if(!stay)timer=setTimeout(()=>t.remove(),4000)};
// Cutting and compressing: the same spot as the toast, with a bar that fills.
// The update popup. Release notes are shown as plain text.
window.updater=u=>{
let layer=$('dc-update');const close=()=>layer?.remove();
if(u.state==='none'){toast('You are up to date (v'+u.current+')');return}
if(u.state==='failed'){toast(u.asked?u.message:"Couldn't check for updates. DELTA CLIP keeps working.");return}
if(u.state==='available'){close();$('dc-toast')?.remove();layer=make('dc-update','');const box=make('div','dc-up');
box.innerHTML='<h3>Update available</h3><div class="dc-ver"><span>Current version</span><b></b></div><div class="dc-ver new"><span>New version</span><b></b></div><h4>Changelog</h4><pre></pre><div class="dc-job"><p></p><div class="dc-pbar"><i></i></div></div><div class="dc-acts"><button type="button" class="later">Later</button><button type="button" class="go">Update Now</button></div>';
const [cur,next]=$$('.dc-ver b',box);cur.textContent=u.current;next.textContent=u.version;$('pre',box).textContent=u.notes.trim()||'No notes for this release.';
$('.later',box).onclick=close;$('.go',box).onclick=()=>{box.classList.add('busy');$('.dc-job p',box).textContent='Downloading… 0%';$('.dc-pbar i',box).style.width='0';post('update-now')};
layer.append(box);document.body.append(layer);return}
if(!layer)return;const box=$('.dc-up',layer),text=$('.dc-job p',box),bar=$('.dc-pbar i',box);
if(u.state==='progress'){text.textContent='Downloading… '+u.percent+'%';bar.style.width=u.percent+'%'}
if(u.state==='finishing'){text.textContent='Saving any recording, then installing. DELTA CLIP will reopen.';bar.style.width='100%'}
if(u.state==='error'){box.classList.remove('busy');box.classList.add('failed');text.textContent=u.message;$('.go',box).textContent='Try Again';$('.later',box).textContent='Close'}};
document.head.appendChild(make('style','')).textContent=`dc-update{position:fixed;inset:0;z-index:70;display:flex;align-items:center;justify-content:center;padding:16px;background:rgba(0,0,0,.6);backdrop-filter:blur(5px)}
.dc-up{width:100%;max-width:380px;max-height:100%;display:flex;flex-direction:column;padding:18px;border-radius:10px;background:var(--card);color:var(--text);border:1px solid var(--strong);box-shadow:0 20px 50px rgba(0,0,0,.6);font-family:'Space Grotesk'}
.dc-up h3{font:700 19px 'Chakra Petch';text-transform:uppercase;margin-bottom:12px}
.dc-up h4{font:700 10px 'IBM Plex Mono';text-transform:uppercase;color:var(--strong);margin:14px 0 6px}
.dc-ver{display:flex;justify-content:space-between;padding:7px 10px;margin-bottom:4px;border-radius:5px;background:var(--well);font-size:12px}
.dc-ver b{font:700 12px 'IBM Plex Mono'}
.dc-ver.new b{color:var(--strong)}
.dc-up pre{min-height:60px;max-height:200px;overflow:auto;white-space:pre-wrap;overflow-wrap:anywhere;font:12px/1.5 'Space Grotesk';padding:10px;border-radius:6px;border:1px solid var(--line)}
.dc-job{display:none;margin-top:12px;font-size:12px}
.dc-job p{margin-bottom:8px}
.busy .dc-job,.failed .dc-job{display:block}
.failed .dc-pbar{display:none}
.failed .dc-job p{color:#ef4444}
.busy .dc-acts{display:none}
.dc-acts{display:grid;grid-template-columns:1fr 1.4fr;gap:8px;margin-top:14px}
.dc-acts button{height:36px;border-radius:6px;border:1px solid var(--line);background:var(--well);color:var(--text);font:700 12px 'Chakra Petch';text-transform:uppercase}
.dc-acts button.go{background:var(--acc);border-color:var(--acc);color:var(--on)}`;
window.progress=(label,percent)=>{toast('',true);const t=$('dc-toast');
t.innerHTML='<div class="dc-prow"><span></span><b></b></div><div class="dc-pbar"><i></i></div><small>Keep the app open</small>';
$('span',t).textContent=label+'…';$('b',t).textContent=percent+'%';$('i',t).style.width=percent+'%'};
document.head.appendChild(make('style','')).textContent=`.dc-prow{display:flex;justify-content:space-between;gap:12px;margin-bottom:8px}
.dc-pbar{height:8px;border-radius:4px;background:var(--well);border:1px solid var(--line);overflow:hidden}
.dc-pbar i{display:block;height:100%;background:var(--acc);transition:width .2s}
dc-toast small{display:block;margin-top:6px;font-weight:500;opacity:.6;font-size:11px}`;
const sheet=k=>{const layer=make('dc-layer','center'),box=make('div','dc-share'),head=make('div','dc-shot','<span class="dc-tag">SHARE CLIP</span><b></b><small></small><i></i>'),two=make('div','dc-bento');
head.style.backgroundImage="linear-gradient(transparent 30%,rgba(0,0,0,.85)),url('/t/"+k.id+"')";$('b',head).textContent=k.title||k.game;$('small',head).textContent=k.mb.toFixed(1)+' MB · MP4';$('i',head).textContent=time(k.s);
const x=make('button','dc-x','×');x.onclick=()=>layer.remove();head.append(x);let mb=20;
const choice=(cls,icon,badge,title,sub)=>{const c=make('div','dc-choice '+cls,'<div><span class="dc-ico">'+svg(icon)+'</span><em>'+badge+'</em></div><strong>'+title+'</strong><p>'+sub+'</p>');two.append(c);return c};
const small=choice('main','zip','~20 MB','Discord Compress','Auto-shrink &amp; copy'),sizes=make('div','dc-sizes');
[10,20,50].forEach(n=>{const b=make('button',n===mb?'on':'',n+'M');b.onclick=e=>{e.stopPropagation();mb=n;$('em',small).textContent='~'+n+' MB';[...sizes.children].forEach(s=>s.classList.toggle('on',s===b))};sizes.append(b)});small.append(sizes);
small.onclick=()=>{layer.remove();progress('Compressing for Discord',0);post('discord',{id:k.id,mb})};
const full=choice('','copy','Ctrl+V','Copy Original','Full quality file');full.append(make('small','',k.mb.toFixed(1)+' MB MP4'));full.onclick=()=>{layer.remove();post('copy',k.id)};
layer.onclick=e=>{if(e.target===layer)layer.remove()};box.append(head,two);layer.append(box);document.body.append(layer)};
const actions=(thumb,k)=>{const keys=make('div','dc-keys');
const key=(icon,title,f)=>{const b=make('button','dc-key',svg(icon));b.title=title;b.onclick=e=>{e.preventDefault();e.stopPropagation();f(b)};keys.append(b)};
key(k.fav?'starred':'star','Favorite',()=>fav(k));
key('share','Share',()=>sheet(k));
key('del','Delete',b=>{if(b.classList.contains('armed'))return post('delete',k.id);b.classList.add('armed');b.innerHTML=svg('ok');toast('Click ✓ to delete this clip');setTimeout(()=>{b.classList.remove('armed');b.innerHTML=svg('del')},4000)});
const text=thumb.parentElement.lastElementChild;text.lastElementChild.classList.add('dc-line');text.append(keys)};
window.refresh=()=>refresh();
const fav=k=>{post('fav',k.id);setTimeout(refresh,150)};
const rename=k=>{const layer=make('dc-layer',''),box=make('div','dc-sheet'),input=make('input','dc-input');input.value=k.title||k.game;input.maxLength=60;
const save=()=>{post('rename',{id:k.id,title:input.value.trim()});layer.remove();setTimeout(refresh,150)};input.onkeydown=e=>{if(e.key==='Enter')save()};
const ok=make('button','dc-opt main','Save'),no=make('button','dc-cancel','Cancel');ok.onclick=save;no.onclick=()=>layer.remove();box.append(make('div','dc-title','Rename clip'),input,ok,no);layer.append(box);document.body.append(layer);input.select()};
const player=(k,simple)=>{post('wide',true);const box=make('dc-player',''),top=make('div','dc-top'),stage=make('div','dc-stage'),over=make('div','dc-over dc-ui'),video=make('video',''),wrap=make('div','dc-wrap'),line=make('div','dc-tl'),film=make('canvas',''),range=make('div','dc-range'),now=make('div','dc-now'),from=make('input',''),to=make('input',''),tip=make('span','dc-tip'),ctl=make('div','dc-ctl'),speeds=make('div','dc-speed');
let a=0,b=0,full=false,held=false,frame;video.src='/v/'+k.id+'?'+k.v;video.autoplay=true;
const btn=(parent,cls,html,title,f)=>{const e=make('button',cls,html);e.title=title;e.onclick=()=>{f();e.blur()};parent.append(e);return e};
const clock=s=>String(s/60|0).padStart(2,'0')+':'+(s%60).toFixed(1).padStart(4,'0');
const toggle=()=>{if(!video.paused)return video.pause();if(video.currentTime<a||video.currentTime>=b-.05)video.currentTime=a;video.play()};
const jump=s=>{video.currentTime=Math.max(0,Math.min(video.duration,video.currentTime+s));draw()};
const close=()=>{video.pause();video.removeAttribute('src');video.load();box.remove();removeEventListener('keydown',keys,true);post('full',false);post('wide',false)};
btn(stage,'dc-chip dc-ui dc-back',svg('back')+'Back','Back',close);
const title=make('span','dc-title1'),badge=make('span','dc-badge'),size=make('span','dc-size',k.mb.toFixed(1)+' MB');title.textContent=k.title||k.game;top.prepend($('header img').cloneNode(),make('span','','Delta Clip'));top.append(title,badge,size);
btn(top,'dc-chip','—','Minimize',()=>post('min'));btn(top,'dc-chip','×','Close',()=>post('close'));
top.onmousedown=e=>{if(e.button===0&&!e.target.closest('button'))post('drag')};
btn(over,'dc-chip',svg('cam')+'Snapshot','Copy this frame',()=>{const c=make('canvas','');c.width=video.videoWidth;c.height=video.videoHeight;c.getContext('2d').drawImage(video,0,0);
c.toBlob(img=>navigator.clipboard.write([new ClipboardItem({'image/png':img})]).then(()=>toast('Snapshot copied. Paste with Ctrl+V'),()=>toast("Couldn't copy the snapshot")),'image/png')});
btn(over,'dc-chip',svg('share')+'Share','Share',()=>{video.pause();sheet(k)});
const big=make('button','dc-big',svg('play'));big.onclick=toggle;stage.append(video,over,big);video.onclick=toggle;
const play=btn(ctl,'dc-go',svg('play'),'Play / Pause',toggle);btn(ctl,'',svg('r5'),'Back 5 s',()=>jump(-5));btn(ctl,'',svg('f5'),'Forward 5 s',()=>jump(5));
const vol=make('input','');vol.type='range';vol.max=1;vol.step=.05;vol.value=1;const mute=btn(ctl,'',svg('vol'),'Mute',()=>{video.muted=!video.muted;mute.innerHTML=svg(video.muted?'mute':'vol')});
vol.oninput=()=>{video.volume=+vol.value;video.muted=false;mute.innerHTML=svg('vol')};ctl.append(vol);
const at=make('span',''),length=make('span','dc-size'),gap=make('span',''),chip=make('span','dc-badge');gap.style.flex=1;ctl.append(at,length,gap,chip,speeds);
const trim=btn(ctl,'dc-box',svg('cut')+'Trim','Trim',()=>{simple=!simple;mode()});
const save=btn(ctl,'dc-go',svg('ok')+'Save','Save the trimmed clip',()=>{progress('Cutting',0);post('cut',{id:k.id,start:a,end:b});close()});
btn(stage,'dc-chip dc-ui dc-fs',svg('full'),'Fullscreen',()=>{full=!full;box.classList.toggle('full',full);post('full',full)});
[.5,1,1.5,2].forEach(rate=>{const e=btn(speeds,rate===1?'on':'',rate+'x','Speed',()=>{video.playbackRate=rate;[...speeds.children].forEach(x=>x.classList.toggle('on',x===e))})});
const draw=()=>{const d=video.duration||1,p=video.currentTime/d*100;now.style.left=p+'%';range.style.left=(simple?0:a/d*100)+'%';range.style.right=(100-(simple?p:b/d*100))+'%';
at.textContent=clock(video.currentTime);length.textContent='/ '+clock(video.duration||0);chip.textContent=clock(a)+' – '+clock(b)+' ('+(b-a).toFixed(1)+'s)';save.disabled=a<.05&&b>d-.05};
const mode=()=>{to.style.display=from.style.display=chip.style.display=save.style.display=simple?'none':'';trim.classList.toggle('on',!simple);if(video.duration){a=0;b=video.duration;from.value=0;to.value=b}draw()};
video.onloadedmetadata=()=>{a=0;b=video.duration;badge.textContent=video.videoHeight+'P';[from,to].forEach(i=>{i.type='range';i.min=0;i.max=b;i.step=.1});from.value=0;to.value=b;draw()};
from.oninput=()=>{a=Math.max(0,Math.min(+from.value,b-.5));from.value=a;video.currentTime=a;draw()};to.oninput=()=>{b=Math.min(video.duration,Math.max(+to.value,a+.5));to.value=b;video.currentTime=b;draw()};
const tick=()=>{if(!box.isConnected||video.paused)return;draw();if(video.currentTime>=b){video.pause();video.currentTime=b;return}frame=requestAnimationFrame(tick)};
video.onplaying=()=>{cancelAnimationFrame(frame);frame=requestAnimationFrame(tick)};video.ontimeupdate=draw;
video.onplay=video.onpause=()=>{play.innerHTML=svg(video.paused?'play':'pause');big.style.display=video.paused?'':'none'};
const seek=e=>{const r=line.getBoundingClientRect();video.currentTime=Math.max(0,Math.min(1,(e.clientX-r.left)/r.width))*video.duration;draw()};
line.onpointerdown=e=>{if(e.target.tagName==='INPUT')return;held=true;line.setPointerCapture(e.pointerId);seek(e)};line.onpointerup=line.onpointercancel=()=>held=false;
line.onpointermove=e=>{if(held)seek(e);const r=line.getBoundingClientRect(),x=Math.max(0,Math.min(e.clientX-r.left,r.width));tip.textContent=clock(x/r.width*(video.duration||0));tip.style.left=x+'px';tip.style.display='block'};line.onpointerleave=()=>tip.style.display='none';
const strip=async()=>{const s=make('video',''),once=n=>new Promise(r=>s.addEventListener(n,r,{once:true})),ctx=film.getContext('2d');film.width=960;film.height=54;s.muted=true;s.preload='auto';const ready=once('loadeddata');s.src='/v/'+k.id+'?'+k.v;await ready;
for(let i=0;i<10&&box.isConnected;i++){const seeked=once('seeked');s.currentTime=s.duration*(i+.5)/10;await seeked;ctx.drawImage(s,i*96,0,96,54)}s.removeAttribute('src');s.load()};
const keys=e=>{if($('dc-layer'))return;if(e.key==='Escape')close();if(e.key===' '){e.preventDefault();toggle()}if(e.key==='ArrowLeft')jump(-5);if(e.key==='ArrowRight')jump(5)};addEventListener('keydown',keys,true);
line.append(film,range,now,from,to);wrap.append(line,tip);box.append(top,stage,wrap,ctl);document.body.append(box);mode();strip()};
document.head.appendChild(make('style','')).textContent=`
body>div{width:100%!important;max-width:none!important}
body:has(dc-player) dc-toast{top:56px;bottom:auto}
article{transition:transform .12s,border-color .12s}
article:hover{position:relative;z-index:3;transform:scale(1.12);border-color:var(--acc)!important}
article .dc-line{height:18px;line-height:18px}
article .dc-keys{position:static;display:none;gap:4px}
article .dc-key{width:26px;height:18px}
article:not(.picking):hover .dc-keys{display:flex}
article:not(.picking):hover .dc-line{display:none}
dc-player{position:fixed;inset:4px;z-index:58;display:flex;flex-direction:column;gap:8px;padding:0 10px 10px;border-radius:8px;background:var(--bg);color:var(--text)}
dc-player.full{inset:0;border-radius:0;padding-top:10px}
dc-player.full .dc-top{display:none}
.dc-top{display:flex;flex-shrink:0;align-items:center;gap:10px;height:42px;margin:0 -10px;padding:0 10px;border-bottom:1px solid var(--line);background:var(--card);border-radius:8px 8px 0 0;font:700 13px 'Chakra Petch';text-transform:uppercase}
.dc-top img{width:22px;height:22px}
.dc-title1{flex:1;text-align:center;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
.dc-badge{padding:3px 7px;border-radius:4px;border:1px solid color-mix(in srgb,var(--acc) 45%,transparent);color:var(--strong);font:700 10px 'IBM Plex Mono'}
.dc-size{font:500 11px 'IBM Plex Mono';opacity:.6}
.dc-ctl .dc-size{font-size:12px}
.dc-ctl .dc-badge{font-size:11px}
.dc-ctl>span{white-space:nowrap}
.dc-chip{display:flex;align-items:center;justify-content:center;gap:5px;height:26px;min-width:26px;padding:0 8px;border-radius:4px;border:1px solid var(--line);background:var(--well);font:600 11px 'Space Grotesk'}
.dc-chip svg{width:15px;height:15px;fill:currentColor}
.dc-ctl svg{width:19px;height:19px;fill:currentColor}
.dc-stage{position:relative;flex:1;min-height:0;overflow:hidden;border:1px solid var(--line);border-radius:6px;background:#050608}
.dc-stage video{width:100%;height:100%}
.dc-over{position:absolute;top:8px;right:8px;display:flex;gap:6px}
.dc-over .dc-chip,.dc-stage>.dc-chip{background:rgba(18,19,22,.85);border-color:rgba(255,255,255,.18);color:#fff}
.dc-back{position:absolute;top:8px;left:8px}
.dc-fs{position:absolute;right:8px;bottom:8px}
.dc-stage .dc-ui{opacity:0;pointer-events:none;transition:opacity .15s}
.dc-stage:hover .dc-ui,.dc-stage:has(:focus-visible) .dc-ui{opacity:1;pointer-events:auto}
.dc-big{position:absolute;left:50%;top:50%;transform:translate(-50%,-50%);display:flex;align-items:center;justify-content:center;width:48px;height:48px;border-radius:50%;background:rgba(18,19,22,.85);border:1px solid var(--acc);color:var(--acc)}
.dc-big svg{width:24px;height:24px;fill:currentColor}
.dc-wrap{position:relative;flex-shrink:0}
.dc-tl{position:relative;height:36px;overflow:hidden;border-radius:4px;background:var(--well);cursor:pointer;touch-action:none}
.dc-tl canvas{position:absolute;inset:0;width:100%;height:100%}
.dc-range{position:absolute;top:0;bottom:0;box-shadow:0 0 0 2000px rgba(8,9,12,.68);border-block:2px solid var(--acc)}
.dc-now{position:absolute;top:0;bottom:0;z-index:1;width:2px;margin-left:-1px;background:#fff;pointer-events:none}
.dc-now::after{content:'';position:absolute;top:0;left:50%;width:9px;height:9px;transform:translateX(-50%);border-radius:50%;background:#fff}
.dc-tl input{position:absolute;inset:0;width:100%;height:100%;margin:0;padding:0;appearance:none;background:none;border:0;pointer-events:none}
.dc-tl input::-webkit-slider-thumb{appearance:none;pointer-events:auto;width:10px;height:36px;border-radius:2px;cursor:ew-resize;background:linear-gradient(var(--on),var(--on)) center/2px 14px no-repeat var(--acc)}
.dc-tip{position:absolute;bottom:100%;margin-bottom:2px;transform:translateX(-50%);padding:2px 6px;border-radius:4px;background:var(--acc);color:var(--on);font:600 11px 'IBM Plex Mono';pointer-events:none;display:none}
.dc-ctl{display:flex;flex-shrink:0;align-items:center;gap:7px;font:600 13px 'IBM Plex Mono'}
.dc-ctl button{display:flex;align-items:center;justify-content:center;gap:5px;height:34px;min-width:34px;padding:0 7px;border-radius:4px}
.dc-ctl input{width:70px;accent-color:var(--acc)}
.dc-ctl button.dc-go{background:var(--acc);color:var(--on);font:700 13px 'Chakra Petch';text-transform:uppercase}
.dc-ctl button.dc-box{padding:0 11px;border:1px solid var(--line);background:var(--card);font-size:13px}
.dc-ctl button.dc-box.on{border-color:var(--acc);color:var(--strong)}
.dc-ctl button:disabled{opacity:.45}
.dc-speed{display:flex;gap:2px;padding:2px;border:1px solid var(--line);border-radius:4px;background:var(--card)}
.dc-ctl .dc-speed button{height:28px;font:600 12px 'IBM Plex Mono'}
.dc-ctl .dc-speed button.on{background:var(--well);color:var(--strong)}
dc-layer.center{justify-content:center;align-items:center;backdrop-filter:blur(8px)}
.dc-share{width:100%;max-width:420px;overflow:hidden;border:1px solid var(--acc);border-radius:10px;background:var(--card);color:var(--text)}
.dc-shot{position:relative;display:flex;flex-direction:column;justify-content:flex-end;height:118px;padding:10px 12px;background-size:cover;background-position:center;color:#fff}
.dc-shot b{font:700 16px 'Chakra Petch';text-transform:uppercase}
.dc-shot small{font:500 10px 'IBM Plex Mono'}
.dc-tag{position:absolute;top:10px;left:12px;padding:3px 8px;border-radius:4px;border:1px solid var(--acc);background:rgba(0,0,0,.65);color:var(--acc);font:700 10px 'IBM Plex Mono'}
.dc-shot i{position:absolute;right:12px;bottom:10px;padding:2px 7px;border-radius:4px;background:var(--acc);color:var(--on);font:normal 700 11px 'IBM Plex Mono'}
.dc-x{position:absolute;top:8px;right:10px;width:26px;height:26px;border-radius:4px;background:rgba(0,0,0,.65);color:#fff}
.dc-bento{display:grid;grid-template-columns:1.35fr 1fr;gap:10px;padding:12px}
.dc-choice{display:flex;flex-direction:column;gap:3px;padding:12px;border:1px solid var(--line);border-radius:8px;background:var(--well);cursor:pointer}
.dc-choice:hover{border-color:var(--acc)}
.dc-choice.main{border-color:var(--acc);background:color-mix(in srgb,var(--acc) 10%,var(--card))}
.dc-choice>div:first-child{display:flex;align-items:center;justify-content:space-between;margin-bottom:8px}
.dc-ico{display:flex;align-items:center;justify-content:center;width:32px;height:32px;border-radius:6px;background:var(--card)}
.main .dc-ico{background:var(--acc);color:var(--on)}
.dc-ico svg{width:18px;height:18px;fill:currentColor}
.dc-choice em{padding:3px 6px;border:1px solid var(--line);border-radius:4px;font:normal 700 10px 'IBM Plex Mono'}
.dc-choice strong{font:700 13px 'Space Grotesk'}
.dc-choice p,.dc-choice>small{font:500 11px 'Space Grotesk';opacity:.65}
.dc-choice>small{margin-top:auto}
.dc-sizes{display:flex;gap:6px;margin-top:8px}
.dc-sizes button{flex:1;height:26px;border-radius:4px;border:1px solid var(--line);background:var(--card);font:700 10px 'IBM Plex Mono'}
.dc-sizes button.on{background:var(--acc);border-color:var(--acc);color:var(--on)}
.dc-input{width:100%;margin-top:10px;height:38px;border-radius:6px;border:1px solid var(--line);background:var(--well);color:var(--text);user-select:text}`;
const cards=(box,list)=>{if(box===grid){shown=list;title.textContent=(game==='★'?'Favorites':game||'All clips')+' · '+list.length;selectButton.style.display=list.length?'':'none'}box.replaceChildren(...list.map(k=>{const a=tpl.cloneNode(true),img=$('img',a),t=$('h2,h3',a),info=t.parentElement.lastElementChild;
img.src='/t/'+k.id+'?'+k.v;img.decoding='async';img.onerror=()=>img.style.visibility='hidden';img.nextElementSibling.textContent=time(k.s);
t.textContent=k.title||k.game;t.classList.remove('truncate');t.classList.add('break-words','leading-tight');info.classList.remove('truncate');info.textContent=k.mb.toFixed(1)+' MB · '+k.age;
actions(img.parentElement,k);a.clip=k;on(a,()=>selecting&&box===grid?toggle(k.id):player(k,box!==grid));if(box===grid)mark(a);return a}));
if(!list.length)box.innerHTML='<p class="col-span-3 py-4 text-center text-label-md opacity-60">No clips yet.</p>'};
on($('button',secs[0]),()=>post('open'));
// Multi-select in the Library, and our own right-click menu.
let selecting=false,shown=[];const chosen=new Set();
const head=make('div','dc-head'),title=make('span','dc-headtitle'),selectButton=make('button','dc-select',svg('pick')+'Select');head.append(title,selectButton);grid.before(head);
function mark(a){const picked=chosen.has(a.clip.id),thumb=a.firstElementChild;let t=$('.dc-tick',a);if(!t){t=make('span','dc-tick');thumb.append(t)}
t.hidden=!selecting;t.classList.toggle('on',picked);t.innerHTML=picked?svg('ok'):'';a.classList.toggle('picking',selecting);a.style.outline=selecting&&picked?'2px solid var(--strong)':'';a.style.outlineOffset='-2px'}
const redraw=()=>{[...grid.children].forEach(a=>a.clip&&mark(a));let bar=$('dc-bar');lib.style.paddingBottom=selecting?'72px':'';if(!selecting)return bar?.remove();if(!bar){bar=make('dc-bar','');document.body.append(bar)}
const n=chosen.size,button=(cls,html,f)=>{const b=make('button',cls,html);b.onclick=()=>f(b);return b};
const del=button('dc-del',svg('del')+'Delete',b=>{if(!b.classList.contains('armed')){b.classList.add('armed');b.innerHTML=svg('ok')+'Confirm ('+n+')';return}post('delete',[...chosen]);setSelect(false)});del.disabled=!n;
bar.replaceChildren(make('span','dc-count',n+' selected'),button('','All',()=>{shown.forEach(k=>chosen.add(k.id));redraw()}),button('','Cancel',()=>setSelect(false)),del)};
function toggle(id){chosen.has(id)?chosen.delete(id):chosen.add(id);redraw()}
function setSelect(v){selecting=v;chosen.clear();selectButton.innerHTML=svg('pick')+(v?'Done':'Select');selectButton.classList.toggle('on',v);redraw()}
on(selectButton,()=>setSelect(!selecting));navs.forEach(a=>a.addEventListener('click',()=>setSelect(false)));
const closeMenu=()=>$('dc-menu')?.remove();
addEventListener('contextmenu',e=>{e.preventDefault();closeMenu();const a=e.target.closest('article');if(!a?.clip||selecting)return;const k=a.clip,menu=make('dc-menu','');
const item=(icon,text,f)=>{const b=make('button','',svg(icon)+text);b.onclick=()=>f(b);menu.append(b)};
item('edit','Rename',()=>{closeMenu();rename(k)});
item(k.fav?'starred':'star',k.fav?'Remove favorite':'Add to favorites',()=>{closeMenu();fav(k)});
item('share','Share',()=>{closeMenu();sheet(k)});
item('zip','Compress for Discord',()=>{closeMenu();progress('Compressing for Discord',0);post('discord',{id:k.id,mb:20})});
item('del','Delete',b=>{if(b.classList.contains('armed')){closeMenu();return post('delete',k.id)}b.classList.add('armed');b.innerHTML=svg('ok')+'Confirm delete'});
document.body.append(menu);menu.style.left=Math.min(e.clientX,innerWidth-menu.offsetWidth-8)+'px';menu.style.top=Math.min(e.clientY,innerHeight-menu.offsetHeight-8)+'px'});
addEventListener('pointerdown',e=>{if(!e.target.closest('dc-menu'))closeMenu()},true);
addEventListener('keydown',e=>{if(e.key==='Escape'){closeMenu();$('dc-layer')?.remove();if(selecting)setSelect(false)}});
document.head.appendChild(make('style','')).textContent=`
.dc-head{display:flex;align-items:center;justify-content:space-between;color:var(--text)}
.dc-headtitle{font:700 14px 'Chakra Petch';text-transform:uppercase}
.dc-select{display:flex;align-items:center;gap:6px;height:28px;padding:0 10px;border-radius:2px;border:1px solid var(--line);background:var(--card);font:600 11px 'IBM Plex Mono';text-transform:uppercase}
.dc-select svg{width:15px;height:15px;fill:var(--strong)}
.dc-select.on{background:var(--acc);border-color:var(--acc);color:var(--on)}
.dc-select.on svg{fill:currentColor}
.dc-tick{position:absolute;top:4px;left:4px;z-index:2;width:22px;height:22px;display:flex;align-items:center;justify-content:center;border-radius:4px;border:2px solid #fff;background:rgba(18,19,22,.7)}
.dc-tick[hidden]{display:none}
.dc-tick.on{background:var(--acc);border-color:var(--acc);color:var(--on)}
dc-menu{position:fixed;z-index:80;display:flex;flex-direction:column;min-width:200px;padding:4px;background:var(--card);border:1px solid var(--line);border-radius:6px;color:var(--text)}
dc-menu button{display:flex;align-items:center;gap:10px;height:34px;padding:0 10px;border-radius:4px;font:600 12px 'Space Grotesk'}
dc-menu button:hover{background:var(--acc);color:var(--on)}
dc-bar{position:fixed;left:12px;right:12px;bottom:22px;z-index:55;display:flex;align-items:center;gap:6px;padding:8px;background:var(--card);border:1px solid var(--line);border-radius:6px;color:var(--text);font:600 12px 'Space Grotesk'}
dc-bar .dc-count{margin-right:auto;font-family:'IBM Plex Mono'}
dc-bar button{display:flex;align-items:center;gap:6px;height:32px;padding:0 10px;border:1px solid var(--line);border-radius:6px;background:var(--well)}
dc-bar button.dc-del{background:var(--acc);border-color:var(--acc);color:var(--on)}
dc-bar button:disabled{opacity:.45}
dc-bar button.armed,dc-menu button.armed{background:#e5484d;border-color:#e5484d;color:#fff}
.dc-tick svg,dc-menu svg,dc-bar svg{width:15px;height:15px;fill:currentColor}`;
let game='',seen='';
function paint(){const c=S.cfg;paintSw(rt,S.running);paintSw(audio[0],c.system_audio);paintSw(audio[1],c.microphone);
len.forEach((b,i)=>b.className=L[i]===c.replay_seconds?LA:LO);if(document.activeElement!==mic){mic.value=c.microphone_volume;mic.oninput()}
$('span.font-mono',prof).textContent=(c.resolution?c.resolution+'P':'NATIVE')+' · '+c.fps+' FPS · '+c.bitrate_mbps+' MBPS';
const total=S.clips.reduce((n,k)=>n+k.mb,0);$('div.flex-col',secs[0]).lastElementChild.textContent=S.clips.length+' Clips · '+total.toFixed(1)+' MB'+(S.cap&&total>S.cap*1024?' · OVER '+S.cap+' GB':'');
const sig=JSON.stringify(S.clips.map(k=>[k.id,k.s,k.title,k.fav,k.mb]));if(sig===seen)return;seen=sig;
cards(recent,S.clips.slice(0,6));
const games=['','★',...new Set(S.clips.map(k=>k.game))];if(!games.includes(game))game='';
const show=()=>{$$('button',secs[1]).forEach((b,i)=>b.className=games[i]===game?CA:CO);cards(grid,S.clips.filter(k=>!game||(game==='★'?k.fav:k.game===game)))};
secs[1].replaceChildren(...games.map(g=>{const b=chip.cloneNode(true);b.firstElementChild.textContent=g==='★'?'★ Favorites':g||'All';on(b,()=>{game=g;show()});return b}));show()}
async function refresh(){fetch('/goto').then(r=>r.text()).then(t=>{if(t==='settings')tab(2)});const n=await(await fetch('/state')).json();if(n.dark!==S.dark)return location.reload();S=n;paint()}
// settings, built from all of DELTA CLIP's options
let d={},D;const el=(tag,cls,text)=>{const e=document.createElement(tag);e.className=cls||'';if(text!=null)e.textContent=text;return e};
window.picked=(k,v)=>{d[k]=v;const i=stg.querySelector('[data-k='+k+']');if(i)i.value=v};
async function build(){D=D||await(await fetch('/devices')).json();d={};let cap=S.cap,acc=S.accent;const c=S.cfg,out=[];let card;
const sec=t=>{card=el('section',T.card);card.append(el('h2',T.h2,t));out.push(card)};
const row=(name,ctl,tall)=>{const r=el('div',T.row);if(tall)r.classList.add('flex-col','!items-stretch','gap-1');r.append(el('span',T.label,name),ctl);card.append(r)};
const toggle=(name,k)=>{const b=el('button',T.sw);b.type='button';b.append(el('span','w-4 h-full rounded-sm'));let v=c[k];paintSw(b,v);on(b,()=>{v=!v;d[k]=v;paintSw(b,v)});row(name,b)};
const select=(name,k,opts,cur=c[k],f=v=>d[k]=typeof cur==='number'?+v:v)=>{const s=el('select',T.sel+' max-w-[220px]');if(!opts.some(o=>o[0]==cur))opts=[...opts,[cur,cur]];
opts.forEach(([v,t])=>s.add(new Option(t,v,false,v==cur)));s.onchange=()=>f(s.value);row(name,s)};
const input=(name,k,browse,area)=>{const w=el('div','flex gap-1'),i=el(area?'textarea':'input',T.sel+' flex-1 min-w-0 select-text');i.value=c[k];i.dataset.k=k;i.oninput=()=>d[k]=i.value;
if(area){i.rows=3;i.placeholder='Discord: discord.exe'}w.append(i);if(browse){const b=el('button',T.key,'Browse');b.type='button';on(b,()=>post('browse',k));w.append(b)}row(name,w,true)};
const hotkey=(name,k,m,text)=>{const b=el('button',T.key,text||'None');b.type='button';on(b,()=>{const old=b.textContent;b.textContent='Press keys… (Esc)';
const down=e=>{e.preventDefault();if([16,17,18,91,92].includes(e.keyCode))return;const mods=(e.altKey?1:0)|(e.ctrlKey?2:0)|(e.shiftKey?4:0)|(e.metaKey?8:0),f=e.keyCode>=112&&e.keyCode<=135;
let label;if(e.keyCode===27)label=old;else if(e.keyCode===8||e.keyCode===46){d[k]=0;d[m]=0;label='None'}else if(!mods&&!f)return;
else{d[k]=e.keyCode;d[m]=mods;label=[e.ctrlKey&&'Ctrl',e.altKey&&'Alt',e.shiftKey&&'Shift',e.metaKey&&'Win',e.code.replace(/^(Key|Digit)/,'')].filter(Boolean).join('+')}
b.textContent=label;removeEventListener('keydown',down,true)};addEventListener('keydown',down,true)});row(name,b)};
const nums=(a,u)=>a.map(v=>[v,v+u]);
sec('01 // General');if(!S.addon){select('Theme','theme',[['system','Same as Windows'],['light','Light'],['dark','Dark']]);{const box=el('div','flex items-center gap-1'),pick=el('input','w-9 h-7 p-0 cursor-pointer');pick.type='color';pick.value=acc;pick.title='Custom color';pick.oninput=()=>acc=pick.value;
['#ceeb62','#4ade80','#38bdf8','#a78bfa','#f472b6','#fb923c','#f87171'].forEach(v=>{const b=el('button','w-5 h-5 rounded-sm');b.type='button';b.title=v;b.style.background=v;on(b,()=>pick.value=acc=v);box.append(b)});
box.append(pick);row('Accent color',box)}}
if(!S.addon)toggle('Launch with Windows','start_with_windows');toggle('Clip sound','save_sound');input('Sound file (.wav, empty = default)','save_sound_file',true);
if(!S.addon){const b=el('button',T.key,'Check for Updates');b.type='button';on(b,()=>{toast('Checking for updates…',true);post('update-check')});row('Version '+S.version,b)}
sec('02 // Hotkeys');hotkey('Save clip','hotkey_key','hotkey_modifiers',c.hk);hotkey('Start / stop recording','record_hotkey_key','record_hotkey_modifiers',c.rhk);
sec('03 // Video');select('Display','monitor',D.screens.map((t,i)=>[i,t]));select('Resolution','resolution',[[0,'Native'],[1440,'1440p'],[1080,'1080p'],[900,'900p'],[720,'720p']]);
select('Frame rate','fps',nums([30,60,90,120,144,165,240,360],' FPS'));select('Bitrate','bitrate_mbps',nums([5,8,10,15,20,30,40,50,60,80,100,150],' Mbps'));
{const enc=D.encoders||[],gpu=n=>/nvidia/i.test(n)?'NVIDIA NVENC':/amd/i.test(n)?'AMD AMF':/intel|quick/i.test(n)?'Intel Quick Sync':n.replace(/ encoder mft$/i,'');
select('Encoder','encoder',[['','Auto'+(enc.length?' · '+gpu(enc[0]):' · GPU')],...enc.slice(1).map(n=>[n,gpu(n)+' (GPU)']),['cpu','CPU · Microsoft']]);
const note=el('small','','recommended: Auto');note.style.cssText='margin-left:6px;font-size:10px;opacity:.55;white-space:nowrap';card.lastElementChild.firstElementChild.append(note)}
select('Replay length','replay_seconds',[[15,'15 sec'],[30,'30 sec'],[60,'1 min'],[90,'1.5 min'],[120,'2 min'],[180,'3 min'],[300,'5 min'],[600,'10 min'],[1200,'20 min'],[1800,'30 min']]);
toggle('Record the mouse cursor','capture_cursor');toggle('Keep stretched resolutions','keep_stretched');
sec('04 // Audio');toggle('System audio','system_audio');select('Output device','system_audio_device',[['','Default output'],...D.outs]);toggle('Microphone','microphone');select('Mic input','microphone_device',[['','Default microphone'],...D.mics]);
select('Mic volume','microphone_volume',nums([25,50,75,100,150,200,300,400],'%'));toggle('Separate audio tracks','separate_audio_tracks');input('App tracks (one per line, Windows 11)','app_tracks',false,true);
sec('05 // Storage');input('Clips folder','save_folder',true);select('Max folder size','cap',[[20,'20 GB'],[50,'50 GB'],[100,'100 GB'],[0,'Unlimited']],cap,v=>cap=+v);
sec('06 // Automation');toggle('Auto delete old clips when over the size limit','auto_delete');toggle('Replay only while a game runs','games_only');input('My games (one .exe per line)','games',false,true);card.querySelector('textarea').placeholder='mygame.exe';
const bar=T.bar.cloneNode(true),[no,yes]=$$('a',bar);bar.id='footer';bar.className+=' shrink-0 px-page-margin py-gutter-md bg-surface-card border-t';bar.style.borderColor=getComputedStyle($('nav')).borderBottomColor;if(!S.dark)bar.classList.replace('bg-surface-card','bg-light-surface-card');bar.style.background=getComputedStyle(document.body).backgroundColor;on(no,()=>tab(0));on(yes,()=>{post('accent',acc);post('cap',cap);save(d);tab(0);if(acc!==S.accent)setTimeout(()=>location.reload(),400)});stg.replaceChildren(...out);$('#footer')?.remove();if(!stg.hidden)h.parentElement.append(bar)}
{const v=document.createElement('div');v.textContent='v'+S.version;v.style.cssText="order:99;flex-shrink:0;text-align:right;padding:0 8px 2px;font:10px 'IBM Plex Mono',monospace;opacity:.6";h.parentElement.append(v)}
paint();tab(+sessionStorage.tab||0);addEventListener('focus',()=>refresh());refresh();setTimeout(()=>post('ready'),60);
setInterval(()=>{if(!document.hidden)refresh()},3000)})();