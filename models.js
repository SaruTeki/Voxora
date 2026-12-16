let modelCatalogData=null,modelChoices=null,modelRequestPending=false,modelBusyBefore=false;
const voiceNames={tiny:'Tiny',base:'Base',small:'Small',medium:'Medium','large-v3':'Large v3',turbo:'Turbo'};
function modelFlag(code){let flag=modelCatalogData?.flags?.[code];return flag?`<img class="language-flag" src="${esc(flag)}" alt="">`:`<span class="language-flag">${esc(code.toUpperCase())}</span>`}
function modelBadge(item){if(item.included)return `<span class="model-badge installed">${esc(t('Inclus'))}</span>`;return `<span class="model-badge ${item.installed?'installed':item.partial?'partial':''}">${esc(t(item.installed?'Installé':item.partial?'Partiellement installé':'À télécharger'))}</span>`}
async function loadModelCatalog(){let data=await api('model_catalog');if(!data)return;modelCatalogData=data;if(!modelChoices)modelChoices={voices:new Set(data.voices.filter(v=>v.installed||v.id===S.config.model).map(v=>v.id)),languages:new Set(data.languages.filter(v=>(v.installed||v.included)&&['fr','en','de','es'].includes(v.code)).map(v=>v.code))};renderModelCatalog()}
function languageOption(item){const included=Boolean(item.included);return `<label class="model-option"><input type="checkbox" data-language="${item.code}"${modelChoices.languages.has(item.code)||included?' checked':''}${included?' disabled':''}>${modelFlag(item.code)}<span class="model-option-name">${esc(t(item.label))}${included?`<small>${esc(t('Relais automatique'))}</small>`:''}</span>${modelBadge(item)}</label>`}
function renderModelCatalog(){
 if(!modelCatalogData)return;
 let title=$('#models-heading');title.textContent=t('Installer mes modèles');$('#models-subtitle').textContent=t('Cochez ce que vous souhaitez installer. Vous choisirez vos langues de conversation ensuite.');
 $('#voice-catalog').innerHTML=`<div class="catalog-title">${svg('microphone')}<div><h2>${esc(t('Reconnaissance vocale'))}</h2><p>${esc(t('Transforme la voix en texte'))}</p></div></div><div class="model-options">${modelCatalogData.voices.map(v=>`<label class="model-option"><input type="checkbox" data-voice="${v.id}"${modelChoices.voices.has(v.id)?' checked':''}><span class="model-option-name">${voiceNames[v.id]}${v.id==='base'?`<small>${esc(t('Rapide · ordinateurs modestes'))}</small>`:v.id==='small'?`<small>${esc(t('Équilibré · conseillé avec NVIDIA'))}</small>`:''}</span>${modelBadge(v)}</label>`).join('')}</div>`;
 let order=['fr','en','de','es'];$('#language-catalog').innerHTML=`<div class="catalog-title">${svg('conversation')}<div><h2>${esc(t('Langues de traduction'))}</h2><p>${esc(t('Les deux directions sont préparées automatiquement'))}</p></div></div><div class="model-options">${order.map(code=>modelCatalogData.languages.find(v=>v.code===code)).filter(Boolean).map(languageOption).join('')}</div><p class="muted">${esc(t('Certaines traductions passent par l’anglais.'))}</p><details class="other-languages"><summary>${esc(t('Afficher les autres langues'))}</summary><div>${modelCatalogData.languages.filter(v=>!order.includes(v.code)).map(languageOption).join('')}</div></details>`;
 $$('[data-voice]').forEach(box=>box.onchange=()=>{box.checked?modelChoices.voices.add(box.dataset.voice):modelChoices.voices.delete(box.dataset.voice);paintModelSelection()});
 $$('[data-language]').forEach(box=>box.onchange=()=>{box.checked?modelChoices.languages.add(box.dataset.language):modelChoices.languages.delete(box.dataset.language);paintModelSelection()});
 modelCatalogData.languages.filter(v=>v.included).forEach(v=>modelChoices.languages.add(v.code));$('#model-install').textContent=t('Installer la sélection');$('#model-clear').textContent=t('Tout désélectionner');$('#models-note').textContent=t('Les modèles déjà installés seront conservés.');paintModelSelection();
}
function paintModelSelection(){if(!modelChoices)return;let voices=[...modelChoices.voices].map(v=>voiceNames[v]);let languages=[...modelChoices.languages].map(code=>t(modelCatalogData.languages.find(v=>v.code===code)?.label||code));$('#model-selection').textContent=t('Sélection')+' : '+[voices.join(', '),languages.join(', ')].filter(Boolean).join(' · ')}
function clearModelSelection(){modelChoices={voices:new Set(),languages:new Set()};renderModelCatalog()}
async function installModelSelection(){if(modelRequestPending)return;modelRequestPending=true;$('#model-install').disabled=true;try{await api('prepare_selected',[...modelChoices.voices],[...modelChoices.languages])}finally{modelRequestPending=false}}
function paintModelJob(job,busy){
 if(!job||!$('#model-install'))return;
 $('#model-install').disabled=modelRequestPending||busy;$('#model-clear').disabled=busy;
 const includedCodes=new Set((modelCatalogData?.languages||[]).filter(v=>v.included).map(v=>v.code));
 $$('[data-voice], [data-language]').forEach(box=>box.disabled=busy||includedCodes.has(box.dataset.language));
 $('#models-pause').disabled=!busy||job.cancelling;$('#models-pause').textContent=t('Mettre en pause');
 $('#model-status').textContent=job.status||t('Aucun téléchargement en cours');
 let bar=$('#models-progress');if(job.total)bar.value=job.done/job.total*100;else if(busy)bar.removeAttribute('value');else bar.value=0;
 $('#models-bytes').textContent=job.total?`${(job.done/1048576).toFixed(1)} / ${(job.total/1048576).toFixed(1)} MB`:'';
 $('#models-error').hidden=!job.error;$('#models-error pre').textContent=job.error||'';
 if(modelBusyBefore&&!busy)loadModelCatalog();modelBusyBefore=busy;
}
