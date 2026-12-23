(async function () {
  const out = { errors: [] };
  const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
  const text = (selector) => {
    const node = document.querySelector(selector);
    return node ? node.textContent.trim() : "";
  };
  const api = window.pywebview.api;
  try {
    for (let i = 0; i < 100; i++) {
      let ready = false;
      try { ready = typeof booted !== "undefined" && booted === true; } catch (error) { ready = false; }
      if (ready) break;
      await sleep(100);
    }
    out.booted = typeof booted !== "undefined" && booted === true;
    out.appVersion = text("#app-version");
    out.pageTitle = text("#page-title");
    out.navButtons = Array.from(document.querySelectorAll("#navigation button[data-page]")).map((b) => b.dataset.page);
    out.localeOptions = Array.from(document.querySelectorAll("#locale option")).map((o) => o.value);
    out.guideVisible = Boolean(document.querySelector("#setup-guide") && !document.querySelector("#setup-guide").hidden);
    out.translations = typeof S !== "undefined" && S && S.translations ? Object.keys(S.translations).length : 0;
    const dragSelectors = {
      topbar: ".topbar",
      heading: ".heading",
      brand: ".brand",
      topActions: ".top-actions",
      rail: ".rail",
      modelChip: "#model-chip",
      locale: "#locale",
      winButton: ".win-actions button",
      navButton: "#navigation button",
      searchInput: "#hist-search",
      guideBackdrop: "#setup-guide",
      guideDialog: "#setup-guide .guide-dialog",
      guideButton: "#setup-guide button",
      guideText: "#guide-content p"
    };
    out.dragZones = {};
    if (typeof window.__voxoraDragAllowed === "function") {
      for (const name of Object.keys(dragSelectors)) {
        const node = document.querySelector(dragSelectors[name]);
        out.dragZones[name] = node ? Boolean(window.__voxoraDragAllowed(node)) : null;
      }
    }

    // Device enumeration and model readiness from Rust.
    const initial = await api.bootstrap();
    out.devicesDiscord = initial && initial.devices ? initial.devices.discord.length : 0;
    out.devicesMicrophone = initial && initial.devices ? initial.devices.microphone.length : 0;
    out.configDevice = initial && initial.config ? initial.config.device : "";
    out.configModel = initial && initial.config ? initial.config.model : "";
    out.modelsDiscordReady = Boolean(initial && initial.models && initial.models.discord && initial.models.discord.ready);
    out.modelsMicrophoneReady = Boolean(initial && initial.models && initial.models.microphone && initial.models.microphone.ready);
    out.recommendation = initial && initial.recommendation ? { device: initial.recommendation.device, model: initial.recommendation.model, cuda: initial.recommendation.cuda, gpu: initial.recommendation.gpu } : null;

    // Setting round trip through the Rust bridge.
    const before = await api.setting("seconds", 1.5);
    out.settingApplied = Boolean(before && before.config && before.config.seconds === 1.5);
    let rejected = false;
    try { await api.setting("seconds", 99); } catch (error) { rejected = true; }
    out.outOfRangeRejected = rejected;
    const after = await api.setting("seconds", 1.2);
    out.settingRestored = Boolean(after && after.config && after.config.seconds === 1.2);
    let badColorRejected = false;
    try { await api.setting("color", "red"); } catch (error) { badColorRejected = true; }
    out.badColorRejected = badColorRejected;
    let badVoiceRejected = false;
    try { await api.setting("tts_voice", "bad voice"); } catch (error) { badVoiceRejected = true; }
    out.badVoiceRejected = badVoiceRejected;

    // CUDA device: starts when an NVIDIA GPU/runtime is available, otherwise a clear error.
    await api.setting("device", "cuda");
    let cudaRejected = false;
    let cudaMessage = "";
    let cudaStarted = false;
    try {
      cudaStarted = Boolean(await api.toggle("discord"));
    } catch (error) {
      cudaRejected = true;
      cudaMessage = String(error && error.message ? error.message : error);
    }
    out.cudaSupported = Boolean(initial && initial.recommendation && initial.recommendation.cuda);
    out.cudaToggleRejected = cudaRejected;
    out.cudaStarted = cudaStarted;
    out.cudaMessage = cudaMessage;
    if (cudaStarted) {
      try { await api.toggle("discord"); } catch (error) {}
      for (let i = 0; i < 100; i++) {
        try {
          const snap = await api.snapshot({});
          if (snap && snap.states && snap.states.discord && snap.states.discord.active === false) break;
        } catch (error) {}
        await sleep(150);
      }
    }
    await api.setting("device", "cpu");

    let completeRejected = false;
    try { await api.complete_setup(); } catch (error) { completeRejected = true; }
    out.completeSetupRejected = completeRejected;
    const localeChanged = await api.setting("interface_language", "English");
    out.interfaceSwitched = Boolean(localeChanged && localeChanged.config && localeChanged.config.interface_language === "English");
    out.englishTitle = localeChanged && localeChanged.translations ? localeChanged.translations["Conversation"] || "" : "";
    const localeBack = await api.setting("interface_language", "Français");
    out.interfaceRestored = Boolean(localeBack && localeBack.config && localeBack.config.interface_language === "Français");

    // Profiles.
    const names = await api.save_profile("Prototype Test");
    out.profileSaved = Array.isArray(names) && names.includes("Prototype Test");
    const loaded = await api.load_profile("Prototype Test");
    out.profileLoaded = Boolean(loaded && loaded.config);

    // Catalogs.
    const models = await api.model_catalog();
    out.modelVoices = models && models.voices ? models.voices.length : 0;
    out.modelLanguages = models && models.languages ? models.languages.length : 0;
    out.flags = models && models.flags ? Object.keys(models.flags).length : 0;
    out.installedVoices = models && models.voices ? models.voices.filter((v) => v.installed).map((v) => v.id) : [];
    out.installedLanguages = models && models.languages ? models.languages.filter((l) => l.installed).map((l) => l.code) : [];
    const voices = await api.voice_catalog();
    out.voices = voices && voices.voices ? voices.voices.length : 0;
    out.ttsVoices = voices && Array.isArray(voices.tts_voices) ? voices.tts_voices.length : 0;
    out.ttsVoiceFieldsOk = Boolean(voices && Array.isArray(voices.tts_voices) && voices.tts_voices.every((v) => v && typeof v.name === "string" && typeof v.label === "string" && typeof v.engine === "string" && typeof v.kind === "string"));
    out.voicePayloadOk = Boolean(voices && Array.isArray(voices.voices) && typeof voices.tts_voice === "string" && voices.voice_download && typeof voices.voice_download.running === "boolean" && typeof voices.voice_download.status === "string");
    let badPiperRejected = false;
    try { await api.setting("tts_voice", "piper:unknown_voice"); } catch (error) { badPiperRejected = true; }
    out.badPiperRejected = badPiperRejected;
    if (voices && Array.isArray(voices.tts_voices) && voices.tts_voices.length) {
      const chosen = await api.setting("tts_voice", voices.tts_voices[0].name);
      out.ttsVoiceSelected = Boolean(chosen && chosen.config && chosen.config.tts_voice === voices.tts_voices[0].name);
      await api.setting("tts_voice", "");
    }
    let ttsStarted = false;
    try { ttsStarted = Boolean(await api.test_tts()); } catch (error) { out.ttsError = String(error); }
    out.ttsStarted = ttsStarted;
    await sleep(350);
    out.stopTtsOk = Boolean(await api.stop_tts());
    out.copyTextOk = Boolean(await api.copy_text("Voxora clipboard test"));
    out.copyTextEmptyRejected = !(await api.copy_text("   "));
    const copiedDiag = await api.copy_diagnostic();
    out.copyDiagnosticOk = Boolean(copiedDiag && copiedDiag.ok === true);
    const updated = await api.update_state();
    out.updateStateOk = Boolean(updated && typeof updated.current === "string" && typeof updated.phase === "string" && typeof updated.can_update === "boolean" && updated.release_url === "https://github.com/SaruTeki/Voxora/releases");
    let checkStarted = false;
    try { checkStarted = Boolean(await api.update_check()); } catch (error) { out.updateCheckError = String(error); }
    out.updateCheckStarted = checkStarted;
    for (let i = 0; i < 60; i++) {
      const state = await api.update_state();
      if (state && !state.running && state.phase !== "checking") { out.updateAfterCheck = { phase: state.phase, checked: state.checked, available: state.available, can_update: state.can_update, error_code: state.error_code }; break; }
      await sleep(200);
    }
    let installRejected = false;
    try { await api.update_install(); } catch (error) { installRejected = true; out.updateInstallError = String(error && error.message ? error.message : error); }
    out.updateInstallRejected = installRejected;
    const uninstall = await api.uninstall_info();
    out.uninstallInfoOk = Boolean(uninstall && typeof uninstall.available === "boolean" && typeof uninstall.data_dir === "string" && uninstall.available === false);
    // Floating subtitles: open both windows, read state, close them.
    let overlayShown = false;
    try {
      const shownD = await api.show_overlay("discord");
      const shownM = await api.show_overlay("microphone");
      overlayShown = Boolean(shownD && shownM);
      await sleep(900);
      const stateD = await api.overlay_state("discord");
      const stateM = await api.overlay_state("microphone");
      out.overlayStateOk = Boolean(stateD && stateM && stateD.labels && stateD.labels.title && stateD.style && typeof stateD.style.font === "number" && Array.isArray(stateD.items) && stateD.pair && stateM.labels && stateM.labels.title && stateM.labels.title !== stateD.labels.title);
      out.overlayTitles = stateD && stateM ? [stateD.labels.title, stateM.labels.title] : [];
      out.overlayEditingBefore = Boolean(stateD && stateD.editing);
    } catch (error) { out.overlayError = String((error && error.message) || error); }
    out.overlayShown = overlayShown;
    try { await api.close_overlays(); } catch (error) { out.overlayCloseError = String((error && error.message) || error); }
    await sleep(300);
    try {
      const game = await api.game_mode();
      out.gameModeOk = Boolean(game && game.config && game.config.game_overlay_auto === true && game.config.click_through === true && game.config.mic_click_through === true);
      await sleep(800);
      const statePosition = await api.position_overlays(5);
      out.positionStarted = Boolean(statePosition && statePosition.config);
      await sleep(900);
      const editingState = await api.overlay_state("discord");
      out.positionEditing = Boolean(editingState && editingState.editing === true && editingState.remaining > 0);
      const saved = await api.save_overlay_positions();
      out.positionSaved = Boolean(saved && saved.config);
      await sleep(500);
      const afterFinish = await api.overlay_state("discord");
      out.positionFinished = Boolean(afterFinish && afterFinish.editing === false);
      await api.close_overlays();
    } catch (error) { out.overlayGameError = String((error && error.message) || error); }

    // Snapshot, meters and setup state payloads.
    const snap = await api.snapshot({});
    out.snapshotOk = Boolean(snap && snap.states && snap.states.discord && snap.states.microphone);
    out.snapshotHasRevision = Boolean(snap && snap.revision >= 1);
    out.snapshotDownloadOk = Boolean(snap && snap.download && typeof snap.download.running === "boolean" && typeof snap.download.status === "string");
    out.snapshotVoiceJobOk = Boolean(snap && snap.voice_download && snap.voice_download.running === false);
    const levels = await api.audio_levels();
    out.audioLevelsOk = Boolean(levels && levels.levels && typeof levels.levels.discord === "number" && typeof levels.levels.microphone === "number" && levels.tests && levels.tests.discord && levels.tests.microphone);
    const setup = await api.setup_state();
    out.setupStateOk = Boolean(setup && setup.tests && setup.tests.discord && setup.tests.microphone && setup.download && setup.models && Array.isArray(setup.packages));
    const refreshed = await api.refresh_devices();
    out.refreshDevicesOk = Boolean(refreshed && refreshed.devices && refreshed.devices.discord && refreshed.devices.discord.length > 0 && refreshed.devices.microphone && refreshed.devices.microphone.length > 0);

    // Help page.
    const help = await api.help_info();
    out.helpVersion = help ? help.version : "";
    out.helpLogPath = Boolean(help && help.log_path);
    out.logEntries = help && help.log_entries ? help.log_entries.length : 0;
    out.logEntriesDated = Boolean(help && Array.isArray(help.log_entries) && help.log_entries.some((e) => /^\d{4}-\d{2}-\d{2}$/.test(e.date || "") && /^\d{2}:\d{2}:\d{2}$/.test(e.time || "") && typeof e.level === "string" && typeof e.message === "string"));
    out.helpGpuOk = Boolean(help && help.gpu && Array.isArray(help.gpu.names) && typeof help.gpu.cuda === "boolean" && help.diagnostic && help.diagnostic.includes("GPU :"));
    out.helpModelsOk = Boolean(help && help.models && help.models.discord && help.models.microphone);
    out.helpUninstallOk = Boolean(help && help.uninstall && typeof help.uninstall.available === "boolean");
    out.windowsLabel = help ? help.windows : "";
    out.dataDirIsolated = Boolean(help && help.log_path && !/\\Voxora\\journal\.log$/i.test(help.log_path.replace(/\//g, "\\")));
    const navHelp = document.querySelector('#navigation button[data-page="help"]');
    if (navHelp) {
      navHelp.click();
      await sleep(700);
      out.helpSelected = navHelp.classList.contains("selected");
      out.helpPageVisible = Boolean(document.querySelector("#help") && document.querySelector("#help").classList.contains("selected"));
      out.helpStatVersion = text("#stat-version");
      out.helpHealthRows = document.querySelectorAll("#help-health > *").length;
      out.uninstallHidden = Boolean(document.querySelector("#uninstall-card") && document.querySelector("#uninstall-card").hidden);
    }
    const navModels = document.querySelector('#navigation button[data-page="models"]');
    if (navModels) {
      navModels.click();
      await sleep(900);
      out.modelOptionsRendered = document.querySelectorAll("#voice-catalog .model-option").length;
      out.languageOptionsRendered = document.querySelectorAll("#language-catalog .model-option").length;
    }
    const navAudio = document.querySelector('#navigation button[data-page="audio"]');
    if (navAudio) {
      navAudio.click();
      await sleep(700);
      out.audioPageSelected = Boolean(document.querySelector("#audio") && document.querySelector("#audio").classList.contains("selected"));
      out.voiceRows = document.querySelectorAll("#voice-catalog .model-option, #voice-options .model-option, [data-voice-id]").length;
    }
    const navProfiles = document.querySelector('#navigation button[data-page="profiles"]');
    if (navProfiles) {
      navProfiles.click();
      await sleep(500);
      out.profileCards = document.querySelectorAll("#profile-grid > *").length;
    }
    const navConversation = document.querySelector('#navigation button[data-page="conversation"]');
    if (navConversation) {
      navConversation.click();
      await sleep(400);
      out.backToConversation = Boolean(document.querySelector("#conversation") && document.querySelector("#conversation").classList.contains("selected"));
      out.channelsRendered = Boolean(document.querySelector("#channel-discord") && document.querySelector("#channel-microphone"));
    }
    // Trigger a validation error through the UI alert path and check the dialog.
    let rawAlert = "";
    try { await api.setting("seconds", 99); } catch (error) { rawAlert = String(error && error.message ? error.message : error); }
    out.alertPayload = await api.error_message(rawAlert);
    if (typeof window.showAlert === "function") window.showAlert(out.alertPayload);
    await sleep(100);
    out.alertsShown = Boolean(document.querySelector("#alert") && !document.querySelector("#alert").hidden);
    out.alertText = text("#alert-text");

    // The audio test endpoint answers; the window closes before the 7 s test ends.
    try { out.audioTestStarted = Boolean(await api.test_audio("discord")); } catch (error) { out.audioTestStarted = false; out.audioTestError = String(error); }
  } catch (error) {
    out.errors.push(String((error && error.stack) || error));
  }
  try {
    await window.__TAURI__.core.invoke("bridge", { method: "probe_report", args: [JSON.stringify(out)] });
  } catch (error) {
    document.title = "PROBE_REPORT_FAILED";
  }
})();
