let S=null,selectedStyle='discord',pending={},flushTimer=null,viewGeneration=0;
let last={discord:null,microphone:null},cursor={discord:0,microphone:0},lastSeq={discord:0,microphone:0},active={discord:false,microphone:false};
let sessionStart={discord:null,microphone:null},lineCount={discord:0,microphone:0};
let currentPage='conversation',histTab='all';
let historyModel={discord:[],microphone:[]},historySeq=0;
let helpData=null,profilesData={},booted=false,booting=false,modelPending=false;
let updatePolling=false,updateRestarting=false;
let uninstallInfo=null,uninstallBusy=false;
let voiceCatalog=null,voiceFilter='',voiceFilterTouched=false,voiceJob=null,voiceJobHandled=0;
const audioTesting={discord:false,microphone:false};
const $=(s,p=document)=>p.querySelector(s),$$=(s,p=document)=>Array.from(p.querySelectorAll(s));
const sleep=ms=>new Promise(resolve=>setTimeout(resolve,ms));

function svg(name){return `<svg class="i" aria-hidden="true"><use href="#i-${esc(name)}"/></svg>`}
function t(key){return (S?.translations[key]||key).replace(/^[▶●]\s*/,'')}
function esc(value){return String(value).replace(/[&<>"']/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'}[c]))}
function translateDOM(root=document){
  $$('[data-t]',root).forEach(n=>n.textContent=t(n.dataset.t));
  $$('[data-icon]',root).forEach(n=>n.innerHTML=svg(n.dataset.icon));
  $$('[data-t-title]',root).forEach(n=>n.title=t(n.dataset.tTitle));
  $$('[data-t-label]',root).forEach(n=>n.setAttribute('aria-label',t(n.dataset.tLabel)));
  $$('[data-t-placeholder]',root).forEach(n=>n.placeholder=t(n.dataset.tPlaceholder));
}
function options(values,value,localized=true){return values.map(v=>`<option value="${esc(v)}"${v===value?' selected':''}>${esc(localized?t(v):v)}</option>`).join('')}
function cfgKey(channel,key){return (channel==='microphone'?'mic_':'')+key}

/* ---------- alerts, toasts, copy ---------- */
function showAlert(message){
  $('#alert-title').textContent=message.title||t('Erreur');
  $('#alert-text').textContent=message.text||'';
  $('#alert-details').hidden=!message.details;
  $('#alert-details').open=false;
  $('#alert-details pre').textContent=message.details||'';
  $('#alert').hidden=false;
}
async function api(name,...args){
  try{return await window.pywebview.api[name](...args)}
  catch(error){
    let message=error.message||String(error);
    try{showAlert(await window.pywebview.api.error_message(message))}
    catch(e){showAlert({title:t('Erreur'),text:message})}
    return null;
  }
}
function toast(message,warn=false){
  const box=$('#toasts');if(!box||!message)return;
  const el=document.createElement('div');
  el.className='toast'+(warn?' warn':'');
  el.innerHTML=svg(warn?'warn':'check')+'<span></span>';
  el.querySelector('span').textContent=message;
  box.append(el);
  while(box.children.length>3)box.firstElementChild.remove();
  setTimeout(()=>{el.classList.add('out');setTimeout(()=>el.remove(),230)},3400);
}
async function copyText(text,message){
  if(!text)return;
  let copied=await api('copy_text',text);
  if(!copied){
    try{await navigator.clipboard.writeText(text);copied=true}
    catch(error){showAlert({title:t('Copier le diagnostic'),text:t('Copie automatique impossible. Sélectionnez le texte ci-dessous.'),details:text});return}
  }
  toast(message||t('Ligne copiée.'));
}
function copyLine(button){copyText(button.dataset.copy||'')}
async function copyDiagnostic(){
  const button=$('#copy-diagnostic');if(!button||button.disabled)return;
  const label=button.querySelector('.diag-label');
  button.disabled=true;
  try{
    const result=await api('copy_diagnostic');
    if(result?.ok){
      button.classList.add('copied');
      if(label)label.textContent=t('Diagnostic copié');
      toast(t('Diagnostic copié dans le presse-papiers.'));
      setTimeout(()=>{button.classList.remove('copied');if(label)label.textContent=t('Copier le diagnostic')},2200);
    }else if(result?.text){
      showAlert({title:t('Copier le diagnostic'),text:t('Copie automatique impossible. Sélectionnez le texte ci-dessous.'),details:result.text});
      $('#alert-details').open=true;
    }
  }finally{button.disabled=false}
}

/* ---------- settings ---------- */
const audioThresholds={discord:'threshold',microphone:'mic_threshold'};
function thresholdPosition(value){return Math.sqrt(Math.min(1,Math.max(0,Number(value)||0)/.1))}
function paintThresholdMarks(){
  if(!S)return;
  for(const [channel,key]of Object.entries(audioThresholds)){
    const mark=$('#audio-threshold-mark-'+channel);
    if(mark)mark.style.left=(thresholdPosition(S.config[key])*100)+'%';
  }
}
function syncModelSelects(){
  if(!S)return;
  for(const select of $$('[data-key="model"],[data-key="device"]'))if(document.activeElement!==select)select.value=S.config[select.dataset.key];
}
function setting(key,value){
  S.config[key]=value;pending[key]=value;paintStyles();paintThresholdMarks();
  if(key==='target'||key==='tts_voice')paintTTSNotice();
  if(key==='target'&&!voiceFilterTouched&&voiceCatalog){voiceFilter='';renderVoiceCatalog();}
  if(key==='model'||key==='device'){syncModelSelects();paintModelChip();}
  clearTimeout(flushTimer);flushTimer=setTimeout(flush,150);
}
async function flush(){
  const batch=pending;pending={};
  for(const [key,value]of Object.entries(batch)){
    let result=await api('setting',key,value);
    if(result)S={...result,config:{...result.config,...batch,...pending}};
  }
}
function rangeProgress(input){
  const lo=Number(input.min),hi=Number(input.max);
  input.style.setProperty('--progress',((Number(input.value)-lo)/(hi-lo)*100)+'%');
}
function fieldValue(key,value){
  if(key==='tts_volume')return value+' %';
  if(key==='tts_rate')return Number(value)>0?'+'+value:String(value);
  return String(value);
}
function paintTTSNotice(){
  if(!S)return;
  const voices=Array.isArray(S.tts_voices)?S.tts_voices:[];
  const empty=$('#tts-empty');if(empty)empty.hidden=Boolean(voices.length);
  const note=$('#tts-no-match');if(!note)return;
  const code=String((S.language_codes||{})[S.config.target]||'').toLowerCase();
  const manual=Boolean(S.config.tts_voice)&&voices.some(v=>v.name===S.config.tts_voice);
  const matches=voices.some(v=>{const culture=String(v.culture||'').toLowerCase();return code&&(culture===code||culture.startsWith(code+'-'))});
  note.hidden=!voices.length||!code||code==='auto'||manual||matches;
}
function bindSettings(root=document){
  $$('[data-key]',root).forEach(input=>{
    const key=input.dataset.key;
    if(input.tagName==='SELECT'&&!input.options.length)return;
    if(input.type==='checkbox')input.checked=Boolean(S.config[key]);else input.value=S.config[key];
    if(input.type==='range')rangeProgress(input);
    const update=()=>{
      const value=input.type==='checkbox'?input.checked:input.type==='range'?Number(input.value):input.value;
      setting(key,value);
      if(input.type==='range'){
        rangeProgress(input);
        $$(`[data-value="${key}"]`).forEach(o=>o.textContent=fieldValue(key,value));
      }
    };
    if(input.type==='checkbox'||input.tagName==='SELECT')input.onchange=update;else input.oninput=update;
  });
}

/* ---------- navigation ---------- */
const PAGE_TITLES={conversation:'Conversation',audio:'Audio',appearance:'Apparence',models:'Modèles',history:'Historique',profiles:'Profils',help:'Aide & diagnostic'};
function buildNavigation(){
  const groups=[
    ['Écoute',[['conversation','conversation','Conversation'],['audio','headphones','Audio']]],
    ['Personnaliser',[['appearance','appearance','Apparence'],['profiles','profiles','Profils']]],
    ['Système',[['models','models','Modèles'],['history','history','Historique'],['help','help','Aide & diagnostic']]]
  ];
  let html=groups.map(([group,entries])=>`<p class="nav-group">${esc(t(group))}</p>`+entries.map(([id,icon,label])=>
    `<button data-page="${id}" class="${id===currentPage?'selected':''}" onclick="page('${id}')" title="${esc(t(label))}" aria-label="${esc(t(label))}">${svg(icon)}<span class="label">${esc(t(label))}</span></button>`
  ).join('')).join('');
  html+=`<p class="nav-group">&nbsp;</p><button onclick="openGuide()" title="${esc(t('Assistant'))}" aria-label="${esc(t('Assistant'))}">${svg('profiles')}<span class="label">${esc(t('Assistant'))}</span></button>`;
  $('#navigation').innerHTML=html;
}
function page(id){
  if(!PAGE_TITLES[id])return;
  closeModelMenu();
  currentPage=id;
  translateDOM();
  $$('.page').forEach(p=>p.classList.toggle('selected',p.id===id));
  $$('#navigation button[data-page]').forEach(b=>b.classList.toggle('selected',b.dataset.page===id));
  $('#page-title').textContent=t(PAGE_TITLES[id]);
  pageSubtitle();
  closeInspector();
  const scroller=$('.page.selected .docs')||$('.page.selected');
  if(scroller)scroller.scrollTop=0;
  if(id==='history')renderHistory();
  if(id==='models'&&typeof loadModelCatalog==='function'&&!modelCatalogData)loadModelCatalog();
  if(id==='audio'&&typeof loadVoiceCatalog==='function')loadVoiceCatalog();
  if(id==='help'&&booted)refreshHelp();
}
function pageSubtitle(){
  const sub=$('#page-sub');if(!sub)return;
  if(currentPage==='conversation'&&S){
    const source=t(S.config.source),target=t(S.config.target),micSource=t(S.config.mic_source),micTarget=t(S.config.mic_target);
    sub.textContent=`${source} → ${target} · ${micSource} → ${micTarget}`;
  }else if(currentPage==='history'){
    sub.textContent=`${lineCount.discord+lineCount.microphone} · ${t('Vue fusionnée et exports')}`;
  }else if(currentPage==='models'&&S){
    sub.textContent=`${S.config.model} · ${S.config.device==='cuda'?'NVIDIA':t('Processeur')}`;
  }else if(currentPage==='help'&&S){
    sub.textContent='Voxora '+S.version;
  }else sub.textContent='';
}

/* ---------- conversation panels ---------- */
function panel(channel){
  const mic=channel==='microphone';
  const title=mic?'Ma voix':'Ce que j’entends';
  const source=mic?'mic_source':'source',target=mic?'mic_target':'target';
  const el=$('#'+channel+'-panel');if(!el)return;
  el.innerHTML=`<header class="panel-head">
      <div class="panel-id"><span class="tile">${svg(mic?'microphone':'headphones')}</span><div><h2>${esc(t(title))}</h2><p>${esc(t(mic?'Microphone · traduction':'Discord · sortie stéréo'))}</p></div></div>
      <div class="panel-tools">
        <button class="icon-btn" onclick="api('show_overlay','${channel}')" title="${esc(t('Ouvrir la fenêtre'))}" aria-label="${esc(t('Ouvrir la fenêtre'))}">${svg('window')}</button>
        <button class="icon-btn" onclick="api('export','${channel}','json')" title="${esc(t('Exporter'))}" aria-label="${esc(t('Exporter'))}">${svg('export')}</button>
      </div>
    </header>
    <div class="langbar"><select data-key="${source}" aria-label="${esc(t('Langue parlée'))}">${options(S.languages,S.config[source])}</select><span class="arrow">→</span><select data-key="${target}" aria-label="${esc(t('Traduire vers'))}">${options(S.languages.slice(1),S.config[target])}</select><span class="auto">${esc(t(mic?'Ma voix':'Sortie Discord'))}</span></div>
    <div class="now state-idle" id="now-${channel}">
      <div class="now-meta"><span class="tag">${esc(t('Arrêté'))}</span><span class="time"></span><button class="now-copy" data-copy="" title="${esc(t('Copier la ligne'))}" aria-label="${esc(t('Copier la ligne'))}" hidden>${svg('copy')}</button></div>
      <p class="now-tr translation empty">${esc(t('Les traductions apparaîtront ici'))}</p>
      <p class="now-or original"></p>
    </div>
    <div class="hist-head"><span>${esc(t('Lignes précédentes'))}</span><span id="hist-count-${channel}">0</span></div>
    <div class="messages stream-history" id="messages-${channel}" aria-live="polite"></div>
    <footer class="panel-foot"><span class="level-bar"><i></i></span><span class="channel-status">${esc(t(mic?'Microphone arrêté.':'Capture arrêtée.'))}</span><span class="secure">${svg('shield')}${esc(t('Traitement local'))}</span></footer>`;
  bindSettings(el);
  renderNow(channel,last[channel]);
}
function renderNow(channel,item){
  const now=$('#now-'+channel);if(!now)return;
  const text=$('.now-tr',now),original=$('.now-or',now);
  text.textContent=item?item.translation:t('Les traductions apparaîtront ici');
  text.classList.toggle('empty',!item);
  original.textContent=item?item.original:'';
  const live=Boolean(active[channel]);
  now.classList.toggle('state-idle',!live);
  $('.tag',now).textContent=t(live?'EN DIRECT':'Arrêté');
  $('.time',now).textContent=item?item.time:'';
  const copy=$('.now-copy',now);
  copy.hidden=!item;copy.dataset.copy=item?item.translation:'';
  syncCurrentLine(channel);
  paintStyles();
}
function appendHistory(channel,item){
  const list=$('#messages-'+channel);if(!list)return;
  if(item.seq!=null){
    if(item.seq<=lastSeq[channel])return;
    lastSeq[channel]=item.seq;
  }
  const record={...item,channel,seq:++historySeq};
  historyModel[channel].push(record);
  if(historyModel[channel].length>600)historyModel[channel].shift();
  const row=document.createElement('div');
  row.className='msg';
  row.innerHTML=`<div class="meta"><span class="time"></span><span class="src"></span><button class="copy" data-copy="" title="${esc(t('Copier la ligne'))}" aria-label="${esc(t('Copier la ligne'))}">${svg('copy')}</button></div><p class="tr"></p><p class="or"></p>`;
  $('.time',row).textContent=item.time||'';
  $('.src',row).textContent=channel==='discord'?'Discord':t('Ma voix');
  $('.tr',row).textContent=item.translation||'';
  $('.or',row).textContent=item.original||'';
  $('.copy',row).dataset.copy=item.translation||'';
  list.append(row);
  while(list.children.length>1000)list.firstElementChild.remove();
  list.scrollTop=list.scrollHeight;
  const count=$('#hist-count-'+channel);if(count)count.textContent=lineCount[channel];
  syncCurrentLine(channel);
  if(currentPage==='history')renderHistory();
}
function syncCurrentLine(channel){
  const list=$('#messages-'+channel);if(!list)return;
  const current=last[channel];
  Array.from(list.children).forEach(row=>{
    const sameTime=current&&row.querySelector('.time')?.textContent===current.time;
    const sameText=current&&row.querySelector('.tr')?.textContent===current.translation;
    row.classList.toggle('current',Boolean(sameTime&&sameText));
  });
}

/* ---------- history page ---------- */
function setHistoryTab(tab){
  histTab=tab;
  $$('[data-hist]').forEach(b=>{b.classList.toggle('active',b.dataset.hist===tab);b.setAttribute('aria-selected',b.dataset.hist===tab?'true':'false')});
  renderHistory();
}
function renderHistory(){
  const list=$('#hist-list'),empty=$('#hist-empty');if(!list)return;
  const query=($('#hist-search')?.value||'').trim().toLowerCase();
  let rows=[];
  for(const channel of ['discord','microphone']){
    if(histTab!=='all'&&histTab!==channel)continue;
    rows.push(...historyModel[channel]);
  }
  if(query)rows=rows.filter(r=>`${r.translation} ${r.original}`.toLowerCase().includes(query));
  rows.sort((a,b)=>(b.time||'').localeCompare(a.time||'')||b.seq-a.seq);
  rows=rows.slice(0,300);
  list.innerHTML=rows.map(r=>{
    const channel=r.channel==='discord'?'discord':'microphone';
    const label=channel==='discord'?'Discord':t('Ma voix');
    return `<div class="hist-row"><span class="time">${esc(r.time||'')}</span><span class="chan ${channel==='discord'?'lav':'mint'}">${esc(label)}</span><div class="body"><b>${esc(r.translation||'')}</b><span>${esc(r.original||'')}</span></div><button class="copy icon-btn" data-copy="${esc(r.translation||'')}" title="${esc(t('Copier la ligne'))}" aria-label="${esc(t('Copier la ligne'))}">${svg('copy')}</button></div>`;
  }).join('');
  if(empty)empty.hidden=rows.length>0;
}
function exportHistory(fmt){
  api('export',histTab,fmt);
}

/* ---------- appearance ---------- */
function styleForm(channel){
  return `<div class="field"><label>${esc(t('Police'))}</label><select data-style="font_family">${options(['Segoe UI','Arial','Calibri','Consolas','Verdana','Tahoma'],S.config[cfgKey(channel,'font_family')],false)}</select></div>
  <div class="field"><label><span>${esc(t('Taille de traduction'))}</span><output data-output="font"></output></label><input type="range" min="12" max="60" step="1" data-style="font"></div>
  <div class="field"><label><span>${esc(t('Opacité de la fenêtre'))}</span><output data-output="opacity"></output></label><input type="range" min="0.2" max="1" step="0.05" data-style="opacity"></div>
  <div class="field"><label>${esc(t('Couleur du texte'))}</label><div class="swatches">${['#b8a7ff','#ffffff','#98dfbe','#90c9ec','#f5dc8e','#efaacb'].map(c=>`<button class="swatch" style="background:${c}" data-swatch="${c}" aria-label="${c}"></button>`).join('')}</div></div>
  <div class="field"><label>${esc(t('Couleur personnalisée'))}</label><select class="color-part">${[['color','Texte'],['background','Fond'],['original_color','Original']].map(([key,label])=>`<option value="${key}">${esc(t(label))}</option>`).join('')}</select></div>
  <div class="color-picker"><div class="color-surface"><canvas class="color-square" width="250" height="155"></canvas><span class="picker-cursor"></span></div><div class="hue"><span class="hue-indicator"></span></div></div>
  <div class="hex-row"><label>HEX</label><input class="hex" maxlength="7" spellcheck="false"></div>
  <div class="color-actions"><button class="color-cancel">${esc(t('Annuler'))}</button><button class="primary color-apply">${esc(t('Appliquer'))}</button></div>
  <div class="preview-box"><label>${esc(t('Aperçu des sous-titres'))}</label><div class="preview-text">${esc(t('Salut ! On joue ensemble ce soir ?'))}</div><div class="preview-original">Hello! Shall we play together tonight?</div></div>
  <details class="extra-styles"><summary>${esc(t('Autres réglages'))}</summary>
    <div class="field"><label>${esc(t('Alignement'))}</label><select data-style="align">${options(['left','center','right'],S.config[cfgKey(channel,'align')])}</select></div>
    ${[['bold','Traduction en gras'],['original','Afficher le texte original (sans doublons)'],['borderless','Masquer la barre de titre · glisser pour déplacer'],['show_header','Afficher l’en-tête du panneau'],['show_status','Afficher l’état (en écoute / arrêté)'],['show_tags','Afficher les badges de langue'],['show_latency','Afficher les temps (VAD · STT · MT · Σ)'],['click_through','Laisser passer les clics (mode jeu)']].map(([key,label])=>`<label class="check"><input type="checkbox" data-style="${key}"><span>${esc(t(label))}</span></label>`).join('')}
    <div class="field"><label><span>${esc(t('Taille du texte original'))}</span><output data-output="original_size"></output></label><input type="range" min="10" max="36" step="1" data-style="original_size"></div>
    <div class="field"><label><span>${esc(t('Lignes affichées'))}</span><output data-output="lines"></output></label><input type="range" min="1" max="8" step="1" data-style="lines"></div>
    <div class="field"><label><span>${esc(t('Marge intérieure'))}</span><output data-output="padding"></output></label><input type="range" min="6" max="36" step="1" data-style="padding"></div>
    <div class="field"><label><span>${esc(t('Effacer après · secondes'))}</span><output data-output="display_duration"></output></label><input type="range" min="0" max="60" step="1" data-style="display_duration"></div>
    <button class="preview-open">${esc(t('Ouvrir l’aperçu'))}</button>
  </details>`;
}
function hsv(h,s,v){
  const a=h*6,i=Math.floor(a),f=a-i,p=v*(1-s),q=v*(1-f*s),z=v*(1-(1-f)*s);
  const rgb=[[v,z,p],[q,v,p],[p,v,z],[p,q,v],[z,p,v],[v,p,q]][i%6];
  return '#'+rgb.map(x=>Math.round(x*255).toString(16).padStart(2,'0')).join('');
}
function picker(canvas,h,saturation=.55,brightness=1){
  if(!canvas)return;
  const ctx=canvas.getContext('2d');
  ctx.fillStyle=hsv(h,1,1);ctx.fillRect(0,0,canvas.width,canvas.height);
  const white=ctx.createLinearGradient(0,0,canvas.width,0);white.addColorStop(0,'white');white.addColorStop(1,'#ffffff00');
  ctx.fillStyle=white;ctx.fillRect(0,0,canvas.width,canvas.height);
  const black=ctx.createLinearGradient(0,0,0,canvas.height);black.addColorStop(0,'#00000000');black.addColorStop(1,'black');
  ctx.fillStyle=black;ctx.fillRect(0,0,canvas.width,canvas.height);
  const marker=canvas.parentElement.querySelector('.picker-cursor');
  if(marker){marker.style.left=(saturation*100)+'%';marker.style.top=((1-brightness)*100)+'%'}
}
function bindStyle(root,channel){
  if(!root)return;
  let localHue=.73,localSat=.55,localVal=1;
  root.dataset.channel=channel;
  $$('[data-style]',root).forEach(input=>{
    const key=input.dataset.style,value=S.config[cfgKey(channel,key)];
    if(input.type==='checkbox')input.checked=Boolean(value);else input.value=value;
    if(input.type==='range')rangeProgress(input);
    input.oninput=()=>{
      const next=input.type==='checkbox'?input.checked:input.type==='range'?Number(input.value):input.value;
      setting(cfgKey(channel,key),next);
    };
  });
  const select=$('.style-channel',root);
  if(select)select.onchange=()=>setStyleChannel(select.value);
  const openButton=$('.preview-open',root);
  if(openButton)openButton.onclick=()=>api('show_overlay',channel);
  $$('[data-swatch]',root).forEach(b=>b.onclick=()=>setting(cfgKey(channel,'color'),b.dataset.swatch));
  const canvas=$('.color-square',root),hueEl=$('.hue',root),hex=$('.hex',root);
  picker(canvas,localHue,localSat,localVal);
  const part=$('.color-part',root);
  if(part)part.onchange=e=>{root.dataset.colorPart=e.target.value;if(hex)hex.value=S.config[cfgKey(channel,e.target.value)]};
  root.dataset.colorPart='color';
  if(hex)hex.value=S.config[cfgKey(channel,'color')];
  const drag=(target,callback)=>{
    if(!target)return;
    target.onpointerdown=e=>{target.setPointerCapture(e.pointerId);callback(e)};
    target.onpointermove=e=>{if(e.buttons===1)callback(e)};
  };
  drag(canvas,e=>{
    const r=canvas.getBoundingClientRect();
    localSat=Math.max(0,Math.min(1,(e.clientX-r.left)/r.width));
    localVal=1-Math.max(0,Math.min(1,(e.clientY-r.top)/r.height));
    if(hex)hex.value=hsv(localHue,localSat,localVal).toUpperCase();
    picker(canvas,localHue,localSat,localVal);
  });
  drag(hueEl,e=>{
    const r=hueEl.getBoundingClientRect();
    localHue=Math.max(0,Math.min(.999,(e.clientY-r.top)/r.height));
    const indicator=$('.hue-indicator',root);if(indicator)indicator.style.top=localHue*100+'%';
    picker(canvas,localHue,localSat,localVal);
    if(hex)hex.value=hsv(localHue,localSat,localVal).toUpperCase();
  });
  const cancel=$('.color-cancel',root);
  if(cancel)cancel.onclick=()=>{if(hex)hex.value=S.config[cfgKey(channel,root.dataset.colorPart)]};
  const apply=$('.color-apply',root);
  if(apply)apply.onclick=()=>{
    const value=hex.value.trim();
    if(!/^#[a-fA-F0-9]{6}$/.test(value)){showAlert({text:t('Couleur HEX invalide.')});return}
    setting(cfgKey(channel,root.dataset.colorPart),value.toUpperCase());
  };
}
function renderInspector(){
  const root=$('#inspector');if(!root)return;
  root.innerHTML=styleForm(selectedStyle);
  bindStyle(root,selectedStyle);
  paintStyles();
}
function setStyleChannel(channel){
  selectedStyle=channel;
  $$('#inspector-tabs [data-ins]').forEach(b=>{
    const on=b.dataset.ins===channel;
    b.classList.toggle('active',on);b.setAttribute('aria-selected',on?'true':'false');
  });
  renderInspector();
}
function paintStyles(){
  if(!S)return;
  $$('[data-channel]').forEach(root=>{
    const channel=root.dataset.channel;
    $$('[data-style]',root).forEach(input=>{
      if(document.activeElement!==input){
        const value=S.config[cfgKey(channel,input.dataset.style)];
        if(input.type==='checkbox')input.checked=Boolean(value);else input.value=value;
      }
      if(input.type==='range')rangeProgress(input);
    });
    $$('[data-output]',root).forEach(o=>{
      const key=o.dataset.output,value=S.config[cfgKey(channel,key)];
      o.textContent=key==='opacity'?Math.round(value*100)+' %':key==='font'||key==='original_size'||key==='padding'?value+' px':key==='lines'?String(value):value+' s';
    });
    const preview=$('.preview-text',root);
    if(preview){
      preview.style.fontFamily=S.config[cfgKey(channel,'font_family')];
      preview.style.fontSize=Math.min(26,S.config[cfgKey(channel,'font')])+'px';
      preview.style.fontWeight=S.config[cfgKey(channel,'bold')]?700:400;
      preview.style.color=S.config[cfgKey(channel,'color')];
      preview.style.textAlign=S.config[cfgKey(channel,'align')];
    }
    const previewBox=$('.preview-box',root);
    if(previewBox)previewBox.style.background=S.config[cfgKey(channel,'background')];
    const previewOriginal=$('.preview-original',root);
    if(previewOriginal){
      const originalValue=S.config[cfgKey(channel,'original')];
      previewOriginal.style.display=originalValue?'block':'none';
      previewOriginal.style.fontFamily=S.config[cfgKey(channel,'font_family')];
      previewOriginal.style.fontSize=Math.min(20,S.config[cfgKey(channel,'original_size')])+'px';
      previewOriginal.style.color=S.config[cfgKey(channel,'original_color')];
      previewOriginal.style.textAlign=S.config[cfgKey(channel,'align')];
    }
  });
  for(const channel of ['discord','microphone']){
    const panelEl=$('#'+channel+'-panel');if(!panelEl)continue;
    const text=$('.now-tr',panelEl),original=$('.now-or',panelEl);
    if(text){
      text.style.fontFamily=S.config[cfgKey(channel,'font_family')];
      text.style.fontWeight=S.config[cfgKey(channel,'bold')]?700:600;
      if(last[channel])text.style.color=S.config[cfgKey(channel,'color')];
      else text.style.color='';
      text.style.fontSize=Math.max(15,Math.min(24,S.config[cfgKey(channel,'font')]*0.7))+'px';
    }
    if(original){
      original.style.fontFamily=S.config[cfgKey(channel,'font_family')];
      original.style.color=S.config[cfgKey(channel,'original_color')];
      original.style.fontSize=Math.max(10,Math.min(16,S.config[cfgKey(channel,'original_size')]))+'px';
      const show=Boolean(S.config[cfgKey(channel,'original')])&&last[channel]&&last[channel].original.trim().toLowerCase()!==last[channel].translation.trim().toLowerCase();
      original.style.visibility=show?'visible':'hidden';
    }
  }
}

/* ---------- game overlays ---------- */
function repaintStyles(){
  renderSettings();renderInspector();
  for(const channel of ['discord','microphone']){
    const root=$('#style-'+channel);
    if(root){root.innerHTML=styleForm(channel);bindStyle(root,channel)}
  }
  paintStyles();
  const auto=$('#game-auto');if(auto&&S)auto.checked=Boolean(S.config.game_overlay_auto);
}
async function gameAction(action){
  const result=await api(action);
  if(result&&result.config){S=result;repaintStyles();}
  if(action==='game_mode')toast(t('Panneaux affichés sur les côtés. Clics transparents activés.'));
  else if(action==='reset_game_layout')toast(t('Disposition réinitialisée sur les côtés.'));
  else if(action==='position_overlays')toast(t('Placement en cours : déplacez et redimensionnez les panneaux, puis cliquez sur Sauvegarder la position.'));
  else if(action==='save_overlay_positions')toast(t('Position des sous-titres sauvegardée.'));
  else if(action==='finish_position')toast(t('Placement terminé. Les panneaux sont de nouveau transparents aux clics.'));
  else if(action==='close_overlays')toast(t('Panneaux fermés.'));
}
function toggleModelMenu(force){
  const picker=$('#model-picker'),menu=$('#model-menu'),button=$('#model-chip');
  if(!picker||!menu||!button)return;
  const open=typeof force==='boolean'?force:menu.hidden;
  menu.hidden=!open;picker.classList.toggle('open',open);button.setAttribute('aria-expanded',String(open));
}
function closeModelMenu(){toggleModelMenu(false)}
async function testTTS(){
  await flush();
  const ok=await api('test_tts');
  if(ok)toast(t('Test de voix envoyé.'));
  else if(ok===false)toast(t('Aucune voix disponible.'),true);
}
async function stopTTS(){
  await api('stop_tts');
  toast(t('Voix arrêtée.'));
}

/* ---------- downloadable voices ---------- */
function languageLabel(code){
  if(!S||!S.language_codes)return String(code||'').toUpperCase();
  const key=Object.keys(S.language_codes).find(name=>S.language_codes[name]===code);
  return key?t(key):String(code||'').toUpperCase();
}
function qualityLabel(quality){
  return t(({high:'Qualité haute',medium:'Qualité moyenne',low:'Qualité basse',x_low:'Qualité minimale'})[quality]||quality||'');
}
function prettyVoiceName(name){
  const value=String(name||'').replace(/[_-]+/g,' ').trim();
  return value?value[0].toUpperCase()+value.slice(1):'';
}
function applyVoicePayload(data){
  if(!data)return;
  if(Array.isArray(data.voices))voiceCatalog=data.voices;
  if(S){
    if(Array.isArray(data.tts_voices))S.tts_voices=data.tts_voices;
    if(typeof data.tts_voice==='string')S.config.tts_voice=data.tts_voice;
  }
  if(data.voice_download)voiceJob=data.voice_download;
  if(S)renderSettings();
  renderVoiceCatalog();
  paintVoiceJobBox();
}
async function loadVoiceCatalog(){
  if(!window.pywebview?.api?.voice_catalog)return;
  const data=await api('voice_catalog');
  if(data)applyVoicePayload(data);
}
function paintVoiceJobBox(){
  const box=$('#voice-job');if(!box)return;
  const job=voiceJob||{};
  const show=Boolean(job.running);
  box.hidden=!show;
  if(!show)return;
  const label=$('#voice-job-label'),pct=$('#voice-job-pct'),bar=$('#voice-job-bar'),cancel=$('#voice-cancel');
  const name=(voiceCatalog||[]).find(v=>v.id===job.voice);
  if(label)label.textContent=(name?prettyVoiceName(name.name)+' · ':'')+t(job.status||'Téléchargement de la voix…');
  const percent=job.total>0?Math.min(100,Math.round(job.done*100/job.total)):0;
  if(pct)pct.textContent=job.total>0?`${formatBytes(job.done)} / ${formatBytes(job.total)} · ${percent} %`:'';
  if(bar)bar.style.width=percent+'%';
  if(cancel){cancel.disabled=Boolean(job.cancelling);cancel.textContent=t(job.cancelling?'Mise en pause du téléchargement de la voix…':'Mettre en pause');}
}
function renderVoiceCatalog(){
  const list=$('#voice-list'),select=$('#voice-lang'),badge=$('#voice-count');
  if(!list||!select||!S)return;
  if(!voiceCatalog){list.innerHTML=`<p class="tiny voice-empty">${esc(t('Chargement des voix…'))}</p>`;return;}
  const codes=Object.values(S.language_codes||{}).filter(code=>code&&code!=='auto');
  const counts={};
  for(const entry of voiceCatalog)counts[entry.language]=(counts[entry.language]||0)+1;
  const available=codes.filter(code=>counts[code]);
  const targetCode=String((S.language_codes||{})[S.config.target]||'').toLowerCase();
  if(!voiceFilter||(voiceFilter!=='all'&&!counts[voiceFilter])){voiceFilter=counts[targetCode]?targetCode:'all';voiceFilterTouched=false;}
  select.innerHTML=`<option value="all">${esc(t('Toutes les langues'))} (${voiceCatalog.length})</option>`+
    available.map(code=>`<option value="${esc(code)}">${esc(languageLabel(code))} (${counts[code]})</option>`).join('');
  select.value=voiceFilter;
  const installedTotal=voiceCatalog.filter(v=>v.installed).length;
  if(badge)badge.textContent=`${installedTotal} / ${voiceCatalog.length}`;
  const entries=voiceCatalog.filter(v=>voiceFilter==='all'||v.language===voiceFilter);
  if(!entries.length){list.innerHTML=`<p class="tiny voice-empty">${esc(t('Aucune voix téléchargeable pour cette langue.'))}</p>`;return;}
  const running=Boolean(voiceJob&&voiceJob.running);
  const selected=S.config.tts_voice||'';
  const arg=value=>JSON.stringify(value).replace(/"/g,'&quot;');
  list.innerHTML=entries.map(entry=>{
    const busy=running&&voiceJob.voice===entry.id;
    const selectedThis=selected==='piper:'+entry.id;
    const meta=[languageLabel(entry.language),entry.region||'',qualityLabel(entry.quality)].filter(Boolean).map(esc);
    if(entry.speakers>1)meta.push(`${entry.speakers} ${esc(t('locuteurs'))}`);
    meta.push(esc(formatBytes(entry.size)));
    let actions='';
    if(entry.installed){
      actions+=selectedThis?`<span class="voice-selected">${esc(t('Sélectionnée'))}</span>`:`<button class="btn small" onclick="useVoice(${arg(entry.id)})">${esc(t('Utiliser'))}</button>`;
      actions+=`<button class="btn small ghost" onclick="removeVoice(${arg(entry.id)})">${esc(t('Supprimer'))}</button>`;
    }else if(busy){
      actions+=`<button class="btn small ghost" onclick="cancelVoiceDownload()" ${voiceJob.cancelling?'disabled':''}>${esc(t('Pause'))}</button>`;
    }else{
      actions+=`<button class="btn small primary" onclick="downloadVoice(${arg(entry.id)})" ${running?'disabled':''}>${esc(t('Télécharger'))}</button>`;
    }
    return `<div class="voice-row"><div class="voice-info"><strong>${esc(prettyVoiceName(entry.name))}${entry.installed?` <span class="voice-selected">· ${esc(t('Installée'))}</span>`:''}</strong><span class="voice-meta">${meta.join(' · ')}</span></div><div class="voice-actions">${actions}</div></div>`;
  }).join('');
}
function paintVoiceJob(job){
  if(!job)return;
  const previous=voiceJob;
  voiceJob=job;
  const wasRunning=Boolean(previous&&previous.running);
  paintVoiceJobBox();
  if(!previous||Boolean(previous.running)!==Boolean(job.running)||previous.seq!==job.seq)renderVoiceCatalog();
  if(wasRunning&&!job.running){
    if(job.finished&&job.installed){
      voiceJobHandled=job.seq;
      toast(t('Voix installée et sélectionnée.'));
      loadVoiceCatalog();
    }else if(job.error){
      toast(t(job.status||'Téléchargement de la voix impossible. Réessayez.'),true);
      loadVoiceCatalog();
    }else{
      loadVoiceCatalog();
    }
  }
}
async function downloadVoice(id){
  const ok=await api('voice_download',id);
  if(!ok)return;
  await loadVoiceCatalog();
}
async function cancelVoiceDownload(){
  await api('voice_cancel');
  await loadVoiceCatalog();
}
async function useVoice(id){
  const result=await api('setting','tts_voice','piper:'+id);
  if(!result)return;
  S=result;renderSettings();renderVoiceCatalog();paintTTSNotice();
  toast(t('Voix sélectionnée.'));
}
async function removeVoice(id){
  if(!confirm(t('Supprimer cette voix téléchargée ?')))return;
  const data=await api('voice_remove',id);
  if(!data)return;
  applyVoicePayload(data);
  toast(t('Voix supprimée.'));
}

/* ---------- settings pages ---------- */
function renderSettings(){
  for(const key of ['device_name','mic_device_name']){
    const channel=key==='device_name'?'discord':'microphone';
    $$(`[data-key="${key}"]`).forEach(select=>select.innerHTML=options(S.devices[channel],S.config[key],false));
  }
  $$('[data-key="model"]').forEach(select=>select.innerHTML=options(['tiny','base','small','medium','large-v3','turbo'],S.config.model,false));
  $$('[data-key="device"]').forEach(select=>select.innerHTML=['cuda','cpu'].map(v=>`<option value="${v}"${v===S.config.device?' selected':''}>${esc(v==='cuda'?t('Carte graphique NVIDIA'):t('Processeur'))}</option>`).join(''));
  const ttsVoice=$('#tts-voice');
  if(ttsVoice&&S){
    const voices=Array.isArray(S.tts_voices)?S.tts_voices:[];
    const piper=voices.filter(v=>v.kind==='piper'||v.engine==='piper');
    const windows=voices.filter(v=>!(v.kind==='piper'||v.engine==='piper'));
    const option=v=>`<option value="${esc(v.name)}">${esc(v.label||v.name)}</option>`;
    ttsVoice.innerHTML=`<option value="">${esc(t('Automatique (langue cible)'))}</option>`+
      (piper.length?`<optgroup label="${esc(t('Voix téléchargées'))}">${piper.map(option).join('')}</optgroup>`:'')+
      (windows.length?`<optgroup label="${esc(t('Voix Windows'))}">${windows.map(option).join('')}</optgroup>`:'');
    ttsVoice.disabled=!voices.length;
    paintTTSNotice();
  }
  bindSettings();
  $$('[data-value]').forEach(n=>n.textContent=fieldValue(n.dataset.value,S.config[n.dataset.value]));
  paintThresholdMarks();
}
async function refreshDevices(){
  const result=await api('refresh_devices');
  if(!result)return;
  S=result;
  renderSettings();
  paintChannelCards();
}
function renderAll(){
  viewGeneration++;
  last={discord:null,microphone:null};active={discord:false,microphone:false};
  sessionStart={discord:null,microphone:null};lineCount={discord:0,microphone:0};
  cursor={discord:0,microphone:0};lastSeq={discord:0,microphone:0};historyModel={discord:[],microphone:[]};
  translateDOM();
  const autoToggle=$('#game-auto');if(autoToggle)autoToggle.checked=Boolean(S.config.game_overlay_auto);
  const version=$('#app-version');if(version)version.textContent=S.version;
  const locale=$('#locale');if(locale)locale.innerHTML=options(S.interfaces,S.config.interface_language,false);
  buildNavigation();
  panel('discord');panel('microphone');
  renderSettings();
  paintModelChip();
  renderInspector();
  for(const channel of ['discord','microphone']){
    const root=$('#style-'+channel);
    if(root){root.innerHTML=styleForm(channel);bindStyle(root,channel)}
  }
  paintStyles();
  page(currentPage);
  const list=$('#hist-list');if(list)list.replaceChildren();
  for(const channel of ['discord','microphone']){
    const messages=$('#messages-'+channel);if(messages)messages.replaceChildren();
    const count=$('#hist-count-'+channel);if(count)count.textContent='0';
  }
  paintChannelCards();
  renderProfiles();
  if(typeof loadModelCatalog==='function')loadModelCatalog();
}

/* ---------- session ---------- */
function paintModelChip(){
  if(!S)return;
  const label=$('#model-chip-label');
  if(label)label.textContent=`${S.config.model} · ${S.config.device==='cuda'?'NVIDIA':t('Processeur')}${modelPending?' · '+t('à relancer'):''}`;
  const pending=$('#model-pending');if(pending)pending.hidden=!modelPending;
}
function paintChannelCards(){
  if(!S)return;
  for(const channel of ['discord','microphone']){
    const card=$('#channel-'+channel);if(!card)return;
    const mic=channel==='microphone';
    const live=Boolean(active[channel]);
    card.classList.toggle('off',!live);
    const state=$('.state-label',card);if(state)state.textContent=t(live?'En écoute':'Arrêté');
    const source=$('.lang-source',card),target=$('.lang-target',card),device=$('.device-label',card);
    if(source)source.textContent=t(S.config[mic?'mic_source':'source']);
    if(target)target.textContent=t(S.config[mic?'mic_target':'target']);
    if(device)device.textContent=S.config[mic?'mic_device_name':'device_name']||'—';
    const button=$('[data-toggle]',card);
    if(button){
      button.title=t(live?'Arrêter l’écoute':'Démarrer l’écoute');
      button.setAttribute('aria-label',button.title);
      if(button.dataset.state!==String(live)){
        // Replacing the icon on every tick removes the click target under the mouse.
        button.dataset.state=String(live);
        button.innerHTML=svg(live?'stop':'play');
        button.classList.toggle('start',!live);
      }
    }
    const lat=$('.channel-lat',card);
    if(lat){
      const elapsed=last[channel]?.elapsed;
      lat.textContent=elapsed!=null?Number(elapsed).toFixed(1).replace('.',',')+' s':'—';
      lat.title=t('Dernier segment');
    }
    const badge=$('#audio-badge-'+channel);
    if(badge){badge.textContent=t(live?'En écoute':'Arrêté');badge.className='badge'+(live?'':' neutral')}
    const timer=$('[data-timer]',card);
    if(timer)timer.textContent=sessionStart[channel]?formatDuration(Date.now()-sessionStart[channel]):'00:00';
  }
  pageSubtitle();
}
function formatDuration(ms){
  const total=Math.max(0,Math.floor(ms/1000));
  return String(Math.floor(total/60)).padStart(2,'0')+':'+String(total%60).padStart(2,'0');
}
function tickChannelStates(result){
  const pending=Boolean(result.model_pending);
  if(pending!==modelPending){modelPending=pending;paintModelChip();}
  for(const [channel,state]of Object.entries(result.states||{})){
    const wasActive=active[channel];
    active[channel]=Boolean(state.active);
    if(active[channel]&&!wasActive)sessionStart[channel]=Date.now();
    if(!active[channel])sessionStart[channel]=null;
    const panelEl=$('#'+channel+'-panel');if(!panelEl)continue;
    const status=$('.channel-status',panelEl);if(status)status.textContent=state.status;
    if(JSON.stringify(last[channel])!==JSON.stringify(state.last)||wasActive!==active[channel]){last[channel]=state.last;renderNow(channel,state.last)}
    lineCount[channel]=Number(state.count)||0;
    cursor[channel]=state.count;
    for(const item of state.history||[])appendHistory(channel,item);
    const count=$('#hist-count-'+channel);if(count)count.textContent=lineCount[channel];
  }
  paintChannelCards();
}
let tickRunning=false;
async function tick(){
  if(tickRunning)return;
  tickRunning=true;
  const generation=viewGeneration;
  try{
    const result=await api('snapshot',cursor);
    if(result&&generation===viewGeneration){
      tickChannelStates(result);
      for(const alert of result.alerts||[])showAlert(alert);
      paintStyles();
      if(typeof paintModelJob==='function')paintModelJob(result.download,result.busy);
      if(typeof paintVoiceJob==='function')paintVoiceJob(result.voice_download);
    }
  }catch(error){}finally{
    tickRunning=false;
    setTimeout(tick,100);
  }
}

/* ---------- profiles ---------- */
async function refreshProfiles(){
  const data=await api('profiles');
  if(data)profilesData=data;
  renderProfiles();
}
function renderProfiles(){
  const root=$('#profile-grid');if(!root)return;
  const names=Object.keys(profilesData||{});
  if(!names.length){root.innerHTML=`<div class="profile-empty">${esc(t('Aucun profil enregistré.'))}</div>`;return}
  root.innerHTML=names.map(name=>{
    const config=profilesData[name]||{};
    const chips=[`${esc(t(config.source||''))} → ${esc(t(config.target||''))}`,`${esc(config.model||'')}`,`${esc(config.device==='cuda'?'NVIDIA':t('Processeur'))}`,`${esc(t(config.mic_source||''))} → ${esc(t(config.mic_target||''))}`];
    return `<article class="profile"><div class="top"><span class="tile">${svg('profiles')}</span><div><h3>${esc(name)}</h3><p>${esc(profileSummary(config))}</p></div></div><div class="chips">${chips.map(c=>`<span>${c}</span>`).join('')}</div><div class="foot"><button class="btn small" onclick="loadProfile(${esc(JSON.stringify(name))})">${esc(t('Charger'))}</button></div></article>`;
  }).join('');
}
function profileSummary(config){
  const seconds=config.seconds?String(config.seconds).replace('.',',')+' s':'';
  return seconds?seconds+' · '+(config.device==='cuda'?'NVIDIA':t('Processeur')):'';
}
async function saveProfile(){
  const input=$('#profile-name');if(!input)return;
  const name=input.value.trim();
  if(!name){input.focus();return}
  const result=await api('save_profile',name);
  if(result){
    input.value='';
    await refreshProfiles();
    toast(t('Profil enregistré.'));
  }
}
async function loadProfile(name){
  const result=await api('load_profile',name);
  if(result){S=result;renderAll();toast(t('Profil chargé.'))}
}

/* ---------- audio tests ---------- */
async function runAudioTest(channel){
  if(audioTesting[channel])return;
  audioTesting[channel]=true;
  const button=$(`[data-test="${channel}"]`);
  const status=$('#audio-status-'+channel);
  if(button)button.disabled=true;
  if(status){status.textContent=t('Restez silencieux 2 s, puis parlez.');status.classList.remove('good')}
  const ok=await api('test_audio',channel);
  if(!ok){audioTesting[channel]=false;if(button)button.disabled=false;return}
  let heard=false;
  for(let i=0;i<44;i++){
    await sleep(250);
    const state=await api('setup_state');
    const test=state?.tests?.[channel];
    if(test&&status&&test.phase)status.textContent=t(test.phase);
    if(test)heard=Boolean(test.heard);
    if(test&&!test.running)break;
  }
  audioTesting[channel]=false;
  if(button)button.disabled=false;
  if(status)status.classList.toggle('good',heard);
}

/* ---------- help ---------- */
async function refreshHelp(){
  if(!S)return;
  const data=await api('help_info');
  if(!data)return;
  helpData=data;
  paintUninstall(data.uninstall);
  $('#stat-version').textContent='Voxora '+data.version;
  $('#stat-windows').textContent=data.windows;
  const gpuNames=(data.gpu?.names||[]).join(', ')||t('Aucun GPU détecté');
  $('#stat-gpu').textContent=`${gpuNames} · ${t(data.gpu?.cuda?'CUDA disponible':'CUDA absent')}`;
  $('#stat-model').textContent=`${data.model} · ${data.device==='cuda'?'NVIDIA':t('Processeur')}`;
  const none=!data.last_error;
  const notice=$('#help-notice');
  if(notice)notice.hidden=none;
  if(!none)$('#help-error').textContent=data.last_error||'';
  const health=$('#help-health');
  if(health){
    const rows=Object.entries(data.models||{}).map(([channel,state])=>{
      const label=t(channel==='discord'?'Ce que j’entends':'Ma voix');
      const missing=(state.missing||[]).filter(Boolean);
      const detail=state.ready?`<span class="ok">${svg('check')}${esc(t('Prêt'))}</span>`:`<span class="missing">${esc(t('Manquant'))}${missing.length?' · '+esc(missing.join(', ')):''}</span>`;
      return `<div class="health-row"><span class="name">${esc(label)}${state.voice?'':' · Whisper '+esc(data.model)}</span>${detail}</div>`;
    });
    health.innerHTML=rows.join('')||`<p class="muted">—</p>`;
  }
  const logBox=$('#help-log');
  if(logBox){
    const entries=(data.log_entries||[]).slice().reverse();
    logBox.innerHTML=entries.map(entry=>`<div class="${entry.level==='ERREUR'?'err':entry.level==='INFO'?'info':''}">${esc((entry.date||'').slice(5))} ${esc(entry.time)} ${esc(entry.level)} ${esc(entry.message)}</div>`).join('')||'<div>—</div>';
  }
  const meta=$('#help-log-meta');
  if(meta)meta.textContent=formatBytes(data.log_size);
  const path=$('#help-log-path');
  if(path)path.textContent=data.log_path;
  await refreshUpdateState();
}
function paintUpdate(state){
  if(!state)return;
  const current=state.current||S?.version||'';
  const cur=$('#update-current');if(cur)cur.textContent='Voxora '+current;
  const message=$('#update-message'),check=$('#update-check'),install=$('#update-install'),release=$('#update-release'),notesWrap=$('#update-notes-wrap'),notes=$('#update-notes'),progressWrap=$('#update-progress-wrap'),progress=$('#update-progress'),progressText=$('#update-progress-text'),hint=$('#update-hint');
  const phase=state.phase||'idle',running=Boolean(state.running);
  if(check)check.disabled=running||phase==='restart';
  if(install){
    install.hidden=!(state.available&&state.can_update&&!running&&phase!=='restart');
    install.disabled=running;
  }
  if(release)release.hidden=!(state.available&&!state.can_update&&!running&&phase!=='restart');
  if(notesWrap&&notes){
    const show=Boolean(state.available&&state.notes);
    notesWrap.hidden=!show;
    if(show)notes.textContent=state.notes;
  }
  if(progressWrap&&progress){
    const show=running&&(phase==='downloading'||phase==='applying');
    progressWrap.hidden=!show;
    if(show){
      const pct=state.total>0?Math.min(100,Math.round(state.done*100/state.total)):0;
      progress.value=state.total>0?pct:(phase==='applying'?100:0);
      progressText.textContent=state.total>0?`${formatBytes(state.done)} / ${formatBytes(state.total)}`:t(state.status||'Téléchargement de la mise à jour…');
    }
  }
  let text='';
  if(phase==='checking')text=t('Recherche d’une mise à jour…');
  else if(phase==='error'){
    const code=state.error_code||'';
    text=t(code==='network'?'Impossible de vérifier les mises à jour. Vérifiez la connexion Internet.':code==='rate_limit'?'GitHub limite temporairement les vérifications. Réessayez plus tard.':code==='install'?'La mise à jour a échoué. Vos fichiers actuels ont été conservés.':'Impossible de vérifier les mises à jour.');
  }else if(phase==='restart')text=t('Mise à jour installée. Redémarrage de Voxora…');
  else if(state.available){
    if(state.can_update)text=t('Voxora {version} est disponible. La mise à jour se fait directement dans l’application.').replace('{version}',state.latest||'');
    else text=t('Voxora {version} est disponible. Cette version demande l’installateur complet depuis la page Releases.').replace('{version}',state.latest||'');
  }else if(state.checked){
    text=t(state.no_release?'Aucune version publiée pour le moment.':'Voxora est à jour.');
  }else text=t('Recherchez la dernière version publiée de Voxora.');
  if(message)message.textContent=text;
  if(hint)hint.hidden=phase==='restart';
  if(phase==='restart'&&!updateRestarting){
    updateRestarting=true;
    setTimeout(()=>{try{window.pywebview?.api?.update_restart?.().catch(()=>{})}catch(error){}},900);
  }else if(phase!=='restart'&&phase!=='downloading'&&phase!=='applying'&&phase!=='checking')updateRestarting=false;
}
async function refreshUpdateState(){
  if(!window.pywebview?.api?.update_state)return null;
  const state=await api('update_state');
  if(state)paintUpdate(state);
  if(state?.running)startUpdatePolling();
  return state;
}
function startUpdatePolling(){
  if(updatePolling)return;updatePolling=true;
  (async()=>{
    try{
      while(true){
        await sleep(350);
        const state=await api('update_state');
        if(!state)break;
        paintUpdate(state);
        if(!state.running&&state.phase!=='checking')break;
      }
    }finally{updatePolling=false}
  })();
}
async function checkUpdate(){
  const state=await api('update_state');
  if(state?.running)return;
  updateRestarting=false;
  if(!await api('update_check'))return;
  await refreshUpdateState();
  startUpdatePolling();
}
async function installUpdate(){
  if(!await api('update_install'))return;
  await refreshUpdateState();
  startUpdatePolling();
}
async function openReleasePage(){await api('open_release_page')}
function paintUninstall(info){
  uninstallInfo=info||null;
  const card=$('#uninstall-card');if(!card)return;
  const available=Boolean(info?.available);card.hidden=!available;
  const paths=$('#uninstall-paths');
  if(paths&&available)paths.textContent=`Settings and models: ${info.data_dir||''}`;
}
async function openUninstall(){
  if(!uninstallInfo?.available||uninstallBusy)return;
  await flush();
  const path=$('#uninstall-data-path');if(path)path.textContent=uninstallInfo.data_dir||'';
  const modal=$('#uninstall-modal');if(!modal)return;
  modal.hidden=false;
}
function closeUninstall(){const modal=$('#uninstall-modal');if(modal)modal.hidden=true}
async function confirmUninstall(keep){
  if(uninstallBusy||!uninstallInfo?.available)return;
  uninstallBusy=true;closeUninstall();
  const buttons=$$('#uninstall-modal .choice');buttons.forEach(b=>b.disabled=true);
  toast(keep?'Uninstalling Voxora… Your settings and models are kept.':'Uninstalling Voxora…');
  let result=null;
  try{result=await window.pywebview.api.uninstall_start(Boolean(keep));}
  catch(error){showAlert({title:'Uninstall Voxora',text:String(error?.message||error)})}
  if(!result){uninstallBusy=false;buttons.forEach(b=>b.disabled=false);}
}
function formatBytes(bytes){
  const value=Number(bytes)||0;
  if(value<1024)return value+' '+t('o');
  if(value<1048576)return Math.round(value/1024)+' '+t('Ko');
  return (value/1048576).toFixed(1).replace('.',',')+' '+t('Mo');
}
function copyJournalPath(){
  if(helpData?.log_path)copyText(helpData.log_path,t('Chemin du journal copié.'));
}
async function saveDiagnostic(){
  const saved=await api('save_diagnostic');
  if(saved)toast(t('Rapport enregistré.'));
}
async function openJournal(){await api('open_journal')}
async function clearJournal(){
  if(!await api('clear_journal'))return;
  await refreshHelp();
  toast(t('Journal effacé. Les réglages et les modèles sont conservés.'));
}

/* ---------- inspector drawer ---------- */
function openInspector(){
  if(currentPage!=='conversation')page('conversation');
  $('#inspector-wrap')?.classList.add('open');$('#ins-backdrop')?.classList.add('open');
}
function closeInspector(){$('#inspector-wrap')?.classList.remove('open');$('#ins-backdrop')?.classList.remove('open')}

/* ---------- meters ---------- */
const audioMeters={discord:{target:0,value:0},microphone:{target:0,value:0}};
let meterSampleAt=0,meterFrameAt=0;
function meterAmplitude(level){return Math.sqrt(Math.min(1,Math.max(0,Number(level)||0)/.1))}
async function pollAudioMeters(){
  try{
    const testingGuide=!$('#setup-guide').hidden&&typeof guideStep!=='undefined'&&guideStep===1;
    const testing=testingGuide||audioTesting.discord||audioTesting.microphone;
    if(!document.hidden&&(testing||active.discord||active.microphone)){
      const sample=await window.pywebview.api.audio_levels();
      meterSampleAt=performance.now();
      for(const channel of ['discord','microphone']){
        const test=testingGuide||audioTesting[channel];
        audioMeters[channel].target=meterAmplitude(test?sample.tests?.[channel]?.level:sample.levels?.[channel]);
        const label=$('#test-state-'+channel);
        if(testingGuide&&label&&sample.tests?.[channel]?.phase&&label.textContent!==t(sample.tests[channel].phase))label.textContent=t(sample.tests[channel].phase);
      }
    }else for(const meter of Object.values(audioMeters))meter.target=0;
  }catch(error){for(const meter of Object.values(audioMeters))meter.target=0}
  setTimeout(pollAudioMeters,40);
}
function meterBar(element,value){
  if(element)element.style.transform=`scaleX(${value})`;
}
function animateAudioMeters(now){
  const dt=Math.min(100,Math.max(0,now-(meterFrameAt||now)));meterFrameAt=now;
  if(!document.hidden){
    for(const [channel,meter]of Object.entries(audioMeters)){
      const target=now-meterSampleAt>300?0:meter.target;
      meter.value+=(target-meter.value)*(1-Math.exp(-dt/(target>meter.value?45:160)));
      const value=meter.value<.001?0:meter.value;
      meterBar($(`#test-${channel} span`),value);
      meterBar($(`#audio-test-${channel}`),value);
      meterBar($(`#channel-${channel} .meter span`),value);
      meterBar($(`#${channel}-panel .panel-foot .level-bar i`),value);
      const db=$('#audio-db-'+channel);
      if(db)db.textContent=value>0?('−'+Math.max(3,Math.round(42-value*32))+' dB'):'—';
    }
  }
  requestAnimationFrame(animateAudioMeters);
}
requestAnimationFrame(animateAudioMeters);
setTimeout(pollAudioMeters,100);

/* ---------- boot ---------- */
async function boot(){
  if(booted||booting||!window.pywebview?.api)return;
  booting=true;
  try{
    S=await window.pywebview.api.bootstrap();
    if(!S)throw Error('Initialisation indisponible');
    renderAll();
    booted=true;
    $('#startup')?.remove();
    clearInterval(bootRetry);
    tick();
    refreshProfiles();
    refreshHelp();
    if(!S.config.setup_completed&&!S.config.setup_dismissed)openGuide();
  }catch(error){
    const message=$('#startup-message');
    if(message)message.textContent='Voxora · Chargement / Loading…';
    console.error(error);
  }finally{
    booting=false;
  }
}
window.addEventListener('pywebviewready',boot);
const bootRetry=setInterval(boot,500);boot();
setTimeout(()=>{if(!booted){const message=$('#startup-message');if(message)message.textContent='Voxora · Démarrage en cours / Starting…'}},10000);

/* ---------- static bindings ---------- */
$('#locale')?.addEventListener('change',async event=>{
  await flush();
  const result=await api('setting','interface_language',event.target.value);
  if(result){S=result;renderAll();if(currentPage==='help')refreshHelp();}
});
$('#game-auto')?.addEventListener('change',event=>setting('game_overlay_auto',event.target.checked));
$('#inspector-toggle')?.addEventListener('click',openInspector);
$('#inspector-close')?.addEventListener('click',closeInspector);
$('#ins-backdrop')?.addEventListener('click',closeInspector);
$$('[data-toggle]').forEach(button=>button.addEventListener('click',async()=>{
  if(button.disabled)return;
  const channel=button.dataset.toggle;
  button.disabled=true;
  try{await api('toggle',channel)}finally{button.disabled=false}
}));
$$('[data-test]').forEach(button=>button.addEventListener('click',()=>runAudioTest(button.dataset.test)));
$$('[data-reset-style]').forEach(button=>button.addEventListener('click',async()=>{
  const result=await api('reset_style',button.dataset.resetStyle);
  if(result){
    S=result;
    renderSettings();renderInspector();
    for(const channel of ['discord','microphone']){
      const root=$('#style-'+channel);
      if(root){root.innerHTML=styleForm(channel);bindStyle(root,channel)}
    }
    paintStyles();
  }
}));
$('#voice-lang')?.addEventListener('change',event=>{voiceFilter=event.target.value;voiceFilterTouched=true;renderVoiceCatalog();});
$('#hist-search')?.addEventListener('input',renderHistory);
document.addEventListener('click',event=>{
  if(!event.target.closest('.model-picker'))closeModelMenu();
  const target=event.target.closest('[data-copy]');
  if(target&&target.dataset.copy)copyLine(target);
});
document.addEventListener('keydown',event=>{
  if(event.key==='Escape'){
    const alert=$('#alert');if(alert)alert.hidden=true;
    closeUninstall();
    closeModelMenu();
    closeInspector();
  }
});
setInterval(()=>{
  for(const channel of ['discord','microphone']){
    const timer=$(`#channel-${channel} [data-timer]`);
    if(timer)timer.textContent=sessionStart[channel]?formatDuration(Date.now()-sessionStart[channel]):'00:00';
  }
},1000);
