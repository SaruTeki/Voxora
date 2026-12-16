let guideStep=0,guidePolling=false,preparePending=false;
const guideTitles=['Langues','Tester le son','Réglage conseillé','Télécharger et terminer'];
function openGuide(){guideStep=0;$('#setup-guide').hidden=false;renderGuide();pollGuide();if(!S.config.setup_dismissed)api('dismiss_setup').then(result=>{if(result)S.config.setup_dismissed=true})}
function closeGuide(){$('#setup-guide').hidden=true}
async function deferGuide(){let result=await api('dismiss_setup');if(result){S=result;closeGuide()}}
function guideSelect(key,values){return `<select data-key="${key}">${options(values,S.config[key])}</select>`}
function renderGuide(){
 const root=$('#guide-content');if(!root)return;
 $('#guide-steps').innerHTML=guideTitles.map((label,i)=>`<span class="${i===guideStep?'selected':''}">${i+1}. ${esc(t(label))}</span>`).join('');
 if(guideStep===0)root.innerHTML=`<p>${esc(t('Choisissez les deux directions de votre conversation.'))}</p><div class="guide-columns"><div class="settings-card"><h2>${esc(t('Ce que j’entends'))}</h2>${guideSelect('source',S.languages)}<span>→</span>${guideSelect('target',S.languages.slice(1))}</div><div class="settings-card"><h2>${esc(t('Ma voix'))}</h2>${guideSelect('mic_source',S.languages)}<span>→</span>${guideSelect('mic_target',S.languages.slice(1))}</div></div><p class="muted">${esc(t('Automatique prépare le français, l’anglais, l’allemand et l’espagnol. Les autres langues se préparent une par une.'))}</p>`;
 if(guideStep===1)root.innerHTML=`<p>${esc(t('Au début du test, restez silencieux pendant 2 secondes. Puis parlez ou jouez du son dans Discord. Le test ne sauvegarde aucun son.'))}</p><div class="guide-columns">${['discord','microphone'].map(c=>`<div class="settings-card"><h2>${esc(t(c==='discord'?'Ce que j’entends':'Ma voix'))}</h2>${guideSelect(c==='discord'?'device_name':'mic_device_name',S.devices[c])}<button onclick="api('test_audio','${c}')">${esc(t(c==='discord'?'Tester le son':'Tester le micro'))}</button><div id="test-${c}" class="audio-meter ${c}" role="meter" aria-label="${esc(t(c==='discord'?'Ce que j’entends':'Ma voix'))}" aria-valuemin="0" aria-valuemax="100" aria-valuenow="0"><span></span></div><p id="test-state-${c}" class="muted"></p></div>`).join('')}</div>`;
 if(guideStep===2)root.innerHTML=`<div class="settings-card"><h2>${esc(t('Réglage conseillé'))}</h2><p>${esc(S.recommendation.gpu?t('NVIDIA détectée : accélération GPU et modèle small.'):t('Mode processeur : modèle base pour limiter la charge.'))}</p><button class="primary" onclick="applyRecommendation()">${esc(t('Appliquer le réglage conseillé'))}</button><p>${esc(t('Modèle Whisper'))}: ${esc(S.config.model)} · ${esc(S.config.device==='cuda'?'NVIDIA':t('Processeur'))}</p><p class="muted">${esc(t('Vous pourrez modifier ces réglages dans Modèles.'))}</p></div>`;
 if(guideStep===3)root.innerHTML=`<p>${esc(t('Seuls les modèles manquants pour vos choix seront téléchargés. Une connexion est nécessaire ici ; ensuite vous pourrez utiliser Voxora hors ligne.'))}</p><div class="settings-card"><div id="guide-models"></div><progress id="guide-download" max="100"></progress><p id="guide-download-state" class="muted"></p><p id="guide-download-bytes"></p><div class="button-row"><button id="guide-prepare" class="primary" onclick="startPreparation()">${esc(t('Télécharger / reprendre'))}</button><button id="guide-pause" onclick="pausePreparation()">${esc(t('Mettre en pause'))}</button></div><details id="guide-error" hidden><summary>${esc(t('Détails techniques'))}</summary><pre></pre></details></div>`;
 bindSettings(root);$('#guide-back').disabled=guideStep===0;$('#guide-next').textContent=t(guideStep===3?'Terminer':'Suivant');
}
async function applyRecommendation(){await flush();let result=await api('recommend');if(result){S=result;if(typeof renderSettings==='function')renderSettings();renderGuide()}}
async function guideNext(){await flush();if(guideStep<3){guideStep++;renderGuide()}else{let result=await api('complete_setup');if(result){S=result;closeGuide();renderAll()}}}
async function startPreparation(){
 if(preparePending)return;preparePending=true;
 let button=$('#guide-prepare');if(button)button.disabled=true;
 try{await flush();await api('prepare','both');pollGuide()}finally{preparePending=false}
}
async function pausePreparation(){let button=$('#guide-pause');if(button)button.disabled=true;await api('cancel_prepare')}

async function pollGuide(){
 if(guidePolling)return;guidePolling=true;
 try{
  while(!$('#setup-guide').hidden){
   let state=guideStep===3?await api('setup_state'):null;
   if(state){
    for(let [channel,test] of Object.entries(state.tests)){
     // Live test levels and labels use the independent lightweight meter loop.
    }
    if($('#guide-models')){
     let packages=state.packages||[];
     $('#guide-models').textContent=Object.entries(state.models).map(([c,v])=>t(c==='discord'?'Ce que j’entends':'Ma voix')+' : '+(v.ready?t('Prêt'):(!v.voice?'Whisper '+S.config.model+' · ':'')+v.missing.join(', '))).join(' — ')+(packages.length?` · ${t('Installation incomplète')} : ${packages.join(', ')}`:'');
     let job=state.download,bar=$('#guide-download');$('#guide-prepare').disabled=preparePending||job.running||packages.length>0;$('#guide-pause').disabled=!job.running||job.cancelling;
     if(job.total)bar.value=job.done/job.total*100;else if(job.running)bar.removeAttribute('value');else bar.value=0;
     $('#guide-download-state').textContent=job.status;
     $('#guide-download-bytes').textContent=job.total?`${(job.done/1048576).toFixed(1)} / ${(job.total/1048576).toFixed(1)} MB`:'';
     $('#guide-error').hidden=!job.error;$('#guide-error pre').textContent=job.error||'';
    }
   }
   await new Promise(resolve=>setTimeout(resolve,500));
  }
 }finally{guidePolling=false}
}

async function prepareFromModels(){openGuide();guideStep=3;renderGuide();await startPreparation()}
