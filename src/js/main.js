/* ObsiLite frontend - vanilla JS, no framework/bundler.
   Works in Tauri (window.__TAURI__) and as a plain browser preview
   with an in-page mock backend of identical JSON shapes. */
'use strict';

const $ = (id) => document.getElementById(id);
const esc = (s) => String(s ?? '').replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));

/* ---------------- static data (mirrors Rust backend) ---------------- */
const PROFILES = [
  { id: 'balanced', label: 'Balanced', desc: 'Seimbang — tekstur & MSAA menengah, resolusi render 720p.' },
  { id: 'competitive', label: 'Competitive', desc: 'Fokus FPS stabil — tekstur rendah, resolusi 480p, grass & LOD dipangkas.' },
  { id: 'ultra-low', label: 'Ultra Low Spec', desc: 'PC kentang — resolusi 360p, tekstur & efek terendah.' },
  { id: 'legacy-igpu', label: 'Legacy Spec', desc: 'Intel HD 4000 — render 240p, efek dipangkas maksimal.' },
];
const PROFILE_FLAGS = {
  'balanced': { "DFIntDebugFRMQualityLevelOverride": "6", "FIntRomarkStartWithGraphicQualityLevel": "5", "DFIntDebugDynamicRenderKiloPixels": "922", "DFFlagTextureQualityOverrideEnabled": "True", "DFIntTextureQualityOverride": "2", "FIntDebugForceMSAASamples": "2", "DFIntCSGLevelOfDetailSwitchingDistance": "150", "DFIntCSGLevelOfDetailSwitchingDistanceL12": "300", "DFIntCSGLevelOfDetailSwitchingDistanceL23": "500", "DFIntCSGLevelOfDetailSwitchingDistanceL34": "750", "FIntFRMMinGrassDistance": "0", "FIntFRMMaxGrassDistance": "50", "FIntGrassMovementReducedMotionFactor": "0", "FIntRenderGrassDetailStrands": "0", "FFlagDebugSkyGray": "True", "FIntRenderShadowIntensity": "30", "FFlagFastGPULightCulling3": "True", "FFlagDebugForceFSMCPULightCulling": "True", "DFIntTextureCompositorActiveJobs": "0", "FIntRenderLocalLightUpdatesMax": "6", "FIntRenderLocalLightUpdatesMin": "2", "FIntRenderLocalLightFadeInMs": "0", "FIntTerrainArraySliceSize": "4", "DFIntMaxFrameBufferSize": "4", "FIntDebugTextureManagerSkipMips": "2", "FIntRobloxGuiBlurIntensity": "0", "DFFlagDisableDPIScale": "True", "FFlagHandleAltEnterFullscreenManually": "False", "DFFlagFRMParticleDrawDistanceFade": "True", "DFFlagFRMParticleScalabilityImprovements": "True", "DFFlagFRMUseParticleCountBudget": "True", "DFFlagFRMUseGlobalParticleCountBudget": "True", "FFlagRenderParticlesCapNonVisibleEmission": "True", "DFIntParticlesFramesBetweenNonVisibleUpdates": "2", "DFIntParticleScalabilityDist1": "80", "DFIntParticleScalabilityDist2": "200", "DFIntParticleScalabilityMinMultNearHundredths": "100", "DFIntParticleScalabilityMinMultMidHundredths": "70", "DFIntParticleScalabilityMinMultFarHundredths": "40", "DFIntFRMParticleBudgetMaxLerp": "75", "DFIntFRMParticleBudgetMinLerp": "50", "DFIntFRMGlobalParticleBudgetMaxLerp": "75", "DFIntFRMGlobalParticleBudgetMinLerp": "50", "DFFlagDebugAnimationLodEvaluationAndUpdateThrottling": "True", "DFIntAnimationLodDistanceMaxLod0": "60", "DFIntAnimationLodDistanceMaxLod1": "120", "DFIntAnimationLodOutsideFrustumDistanceMaxLod0": "40", "DFIntAnimationLodThrottleMaxFramesToSkip": "1" },
  'competitive': { "DFIntDebugFRMQualityLevelOverride": "3", "FIntRomarkStartWithGraphicQualityLevel": "2", "DFIntDebugDynamicRenderKiloPixels": "410", "DFFlagTextureQualityOverrideEnabled": "True", "DFIntTextureQualityOverride": "1", "FIntDebugForceMSAASamples": "1", "DFIntCSGLevelOfDetailSwitchingDistance": "25", "DFIntCSGLevelOfDetailSwitchingDistanceL12": "50", "DFIntCSGLevelOfDetailSwitchingDistanceL23": "100", "DFIntCSGLevelOfDetailSwitchingDistanceL34": "200", "FIntFRMMinGrassDistance": "0", "FIntFRMMaxGrassDistance": "0", "FIntGrassMovementReducedMotionFactor": "0", "FIntRenderGrassDetailStrands": "0", "FFlagDebugSkyGray": "True", "FIntRenderShadowIntensity": "30", "FFlagFastGPULightCulling3": "True", "FFlagDebugForceFSMCPULightCulling": "True", "FIntRenderLocalLightUpdatesMax": "4", "FIntRenderLocalLightUpdatesMin": "2", "FIntRenderLocalLightFadeInMs": "0", "FIntTerrainArraySliceSize": "4", "DFIntTextureCompositorActiveJobs": "0", "DFIntMaxFrameBufferSize": "4", "FIntDebugTextureManagerSkipMips": "2", "FFlagMovePrerender": "True", "FFlagDebugCheckRenderThreading": "True", "FFlagRenderDebugCheckThreading2": "True", "FIntRobloxGuiBlurIntensity": "0", "DFFlagDisableDPIScale": "True", "FFlagHandleAltEnterFullscreenManually": "False", "DFFlagFRMParticleDrawDistanceFade": "True", "DFFlagFRMParticleScalabilityImprovements": "True", "DFFlagFRMUseParticleCountBudget": "True", "DFFlagFRMUseGlobalParticleCountBudget": "True", "FFlagRenderParticlesCapNonVisibleEmission": "True", "DFIntParticlesFramesBetweenNonVisibleUpdates": "4", "DFIntParticleScalabilityDist1": "50", "DFIntParticleScalabilityDist2": "140", "DFIntParticleScalabilityMinMultNearHundredths": "90", "DFIntParticleScalabilityMinMultMidHundredths": "50", "DFIntParticleScalabilityMinMultFarHundredths": "25", "DFIntFRMParticleBudgetMaxLerp": "50", "DFIntFRMParticleBudgetMinLerp": "30", "DFIntFRMGlobalParticleBudgetMaxLerp": "50", "DFIntFRMGlobalParticleBudgetMinLerp": "30", "DFFlagDebugAnimationLodEvaluationAndUpdateThrottling": "True", "DFIntAnimationLodDistanceMaxLod0": "40", "DFIntAnimationLodDistanceMaxLod1": "80", "DFIntAnimationLodOutsideFrustumDistanceMaxLod0": "25", "DFIntAnimationLodThrottleMaxFramesToSkip": "2" },
  'ultra-low': { "FFlagDebugGraphicsPreferD3D11": "True", "DFIntDebugFRMQualityLevelOverride": "1", "FIntRomarkStartWithGraphicQualityLevel": "1", "DFIntDebugDynamicRenderKiloPixels": "230", "DFFlagTextureQualityOverrideEnabled": "True", "DFIntTextureQualityOverride": "0", "FIntDebugForceMSAASamples": "1", "DFIntCSGLevelOfDetailSwitchingDistance": "0", "DFIntCSGLevelOfDetailSwitchingDistanceL12": "0", "DFIntCSGLevelOfDetailSwitchingDistanceL23": "0", "DFIntCSGLevelOfDetailSwitchingDistanceL34": "0", "FIntFRMMinGrassDistance": "0", "FIntFRMMaxGrassDistance": "0", "FIntGrassMovementReducedMotionFactor": "0", "FIntRenderGrassDetailStrands": "0", "FFlagDebugSkyGray": "True", "FFlagDisablePostFx": "True", "FIntRenderShadowIntensity": "0", "FFlagFastGPULightCulling3": "True", "FFlagDebugForceFSMCPULightCulling": "True", "FIntRenderLocalLightUpdatesMax": "1", "FIntRenderLocalLightUpdatesMin": "0", "FIntRenderLocalLightFadeInMs": "0", "FIntTerrainArraySliceSize": "4", "DFIntTextureCompositorActiveJobs": "0", "DFIntPerformanceControlTextureQualityBestUtility": "-1", "FIntDebugTextureManagerSkipMips": "8", "DFIntMaxFrameBufferSize": "4", "FFlagMovePrerender": "True", "FFlagDebugCheckRenderThreading": "True", "FFlagRenderDebugCheckThreading2": "True", "FIntRobloxGuiBlurIntensity": "0", "DFFlagDisableDPIScale": "True", "FFlagHandleAltEnterFullscreenManually": "False", "DFFlagFRMParticleDrawDistanceFade": "True", "DFFlagFRMParticleScalabilityImprovements": "True", "DFFlagFRMUseParticleCountBudget": "True", "DFFlagFRMUseGlobalParticleCountBudget": "True", "FFlagRenderParticlesCapNonVisibleEmission": "True", "DFIntParticlesFramesBetweenNonVisibleUpdates": "8", "DFIntParticleScalabilityDist1": "30", "DFIntParticleScalabilityDist2": "90", "DFIntParticleScalabilityMinMultNearHundredths": "70", "DFIntParticleScalabilityMinMultMidHundredths": "30", "DFIntParticleScalabilityMinMultFarHundredths": "10", "DFIntFRMParticleBudgetMaxLerp": "25", "DFIntFRMParticleBudgetMinLerp": "10", "DFIntFRMGlobalParticleBudgetMaxLerp": "25", "DFIntFRMGlobalParticleBudgetMinLerp": "10", "DFFlagDebugAnimationLodEvaluationAndUpdateThrottling": "True", "DFIntAnimationLodDistanceMaxLod0": "25", "DFIntAnimationLodDistanceMaxLod1": "50", "DFIntAnimationLodOutsideFrustumDistanceMaxLod0": "15", "DFIntAnimationLodThrottleMaxFramesToSkip": "4" },
  'legacy-igpu': { "FFlagDebugGraphicsPreferD3D11": "True", "DFIntDebugFRMQualityLevelOverride": "1", "FIntRomarkStartWithGraphicQualityLevel": "1", "DFIntDebugDynamicRenderKiloPixels": "102", "DFFlagTextureQualityOverrideEnabled": "True", "DFIntTextureQualityOverride": "0", "FIntDebugForceMSAASamples": "1", "DFIntCSGLevelOfDetailSwitchingDistance": "0", "DFIntCSGLevelOfDetailSwitchingDistanceL12": "0", "DFIntCSGLevelOfDetailSwitchingDistanceL23": "0", "DFIntCSGLevelOfDetailSwitchingDistanceL34": "0", "FIntFRMMinGrassDistance": "0", "FIntFRMMaxGrassDistance": "0", "FIntGrassMovementReducedMotionFactor": "0", "FIntRenderGrassDetailStrands": "0", "FFlagDebugSkyGray": "True", "FIntRenderShadowIntensity": "30", "FFlagFastGPULightCulling3": "True", "FFlagDebugForceFSMCPULightCulling": "True", "FIntRenderLocalLightUpdatesMax": "4", "FIntRenderLocalLightUpdatesMin": "2", "FIntRenderLocalLightFadeInMs": "0", "FIntTerrainArraySliceSize": "4", "DFIntTextureCompositorActiveJobs": "0", "DFIntPerformanceControlTextureQualityBestUtility": "-1", "FIntDebugTextureManagerSkipMips": "8", "DFIntMaxFrameBufferSize": "4", "FFlagMovePrerender": "True", "FFlagDebugCheckRenderThreading": "True", "FFlagRenderDebugCheckThreading2": "True", "FIntRobloxGuiBlurIntensity": "0", "FFlagHandleAltEnterFullscreenManually": "False", "DFFlagFRMParticleDrawDistanceFade": "True", "DFFlagFRMParticleScalabilityImprovements": "True", "DFFlagFRMUseParticleCountBudget": "True", "DFFlagFRMUseGlobalParticleCountBudget": "True", "FFlagRenderParticlesCapNonVisibleEmission": "True", "DFIntParticlesFramesBetweenNonVisibleUpdates": "8", "DFIntParticleScalabilityDist1": "30", "DFIntParticleScalabilityDist2": "90", "DFIntParticleScalabilityMinMultNearHundredths": "70", "DFIntParticleScalabilityMinMultMidHundredths": "30", "DFIntParticleScalabilityMinMultFarHundredths": "10", "DFIntFRMParticleBudgetMaxLerp": "25", "DFIntFRMParticleBudgetMinLerp": "10", "DFIntFRMGlobalParticleBudgetMaxLerp": "25", "DFIntFRMGlobalParticleBudgetMinLerp": "10", "DFFlagDebugAnimationLodEvaluationAndUpdateThrottling": "True", "DFIntAnimationLodDistanceMaxLod0": "25", "DFIntAnimationLodDistanceMaxLod1": "50", "DFIntAnimationLodOutsideFrustumDistanceMaxLod0": "15", "DFIntAnimationLodThrottleMaxFramesToSkip": "4" },
};
/* Legacy profile ids (mock only; Tauri backend normalizes via serde aliases). */
const PROFILE_ALIASES = { 'low': 'ultra-low', 'medium': 'balanced', 'high': 'balanced', 'ultra': 'competitive', 'fps-boost': 'competitive', 'legacy_igpu': 'legacy-igpu', 'hd4000': 'legacy-igpu', 'igpu': 'legacy-igpu' };
function normalizeProfileId(id) {
  if (PROFILES.some((p) => p.id === id)) return id;
  return PROFILE_ALIASES[id] || 'balanced';
}
function normalizeGraphicsApi(v) {
  return ['auto', 'd3d11', 'vulkan', 'opengl'].includes(v) ? v : 'auto';
}
function graphicsApiLabel(id) {
  return { auto: 'Otomatis', d3d11: 'D3D11', vulkan: 'Vulkan', opengl: 'OpenGL' }[normalizeGraphicsApi(id)];
}
const REGIONS_BASE = [
  { id: 'sg', code: 'SG', name: 'Singapore', pingMs: 35 },
  { id: 'jp', code: 'JP', name: 'Jepang - Tokyo', pingMs: 65 },
  { id: 'kr', code: 'KR', name: 'Korea - Seoul', pingMs: 80 },
  { id: 'au', code: 'AU', name: 'Australia - Sydney', pingMs: 95 },
  { id: 'in', code: 'IN', name: 'India - Mumbai', pingMs: 120 },
  { id: 'usw', code: 'USW', name: 'US West - Oregon', pingMs: 170 },
  { id: 'use', code: 'USE', name: 'US East - Virginia', pingMs: 210 },
  { id: 'euw', code: 'EUW', name: 'EU West - Frankfurt', pingMs: 230 },
  { id: 'br', code: 'BR', name: 'Brazil - Sao Paulo', pingMs: 285 },
];
const BUILTIN_FONTS = [
  { id: 'inter', label: 'Inter (Profesional)', stack: "'Inter', 'Segoe UI', system-ui, sans-serif" },
  { id: 'segoe', label: 'Segoe UI (Sistem)', stack: "'Segoe UI', system-ui, sans-serif" },
  { id: 'poppins', label: 'Poppins', stack: "'Poppins', 'Segoe UI', system-ui, sans-serif" },
  { id: 'orbitron', label: 'Orbitron (Gaming)', stack: "'Orbitron', 'Segoe UI', sans-serif" },
  { id: 'tahoma', label: 'Tahoma', stack: "Tahoma, 'Segoe UI', sans-serif" },
  { id: 'consolas', label: 'Consolas (Mono)', stack: "'Cascadia Code', Consolas, monospace" },
];
const PRESET_GAMES = [
  { id: 'preset-blox-fruits', name: 'Blox Fruits', placeId: '2753915549', profile: 'competitive', regionId: 'sg', isPreset: true, graphicsApi: 'auto' },
  { id: 'preset-grow-a-garden', name: 'Grow a Garden', placeId: '126884695634066', profile: 'competitive', regionId: 'sg', isPreset: true, graphicsApi: 'auto' },
  { id: 'preset-brookhaven', name: 'Brookhaven RP', placeId: '4924922222', profile: 'balanced', regionId: 'sg', isPreset: true, graphicsApi: 'auto' },
  { id: 'preset-adopt-me', name: 'Adopt Me!', placeId: '920587237', profile: 'balanced', regionId: 'sg', isPreset: true, graphicsApi: 'auto' },
  { id: 'preset-tower-of-hell', name: 'Tower of Hell', placeId: '1962086868', profile: 'balanced', regionId: 'sg', isPreset: true, graphicsApi: 'auto' },
  { id: 'preset-doors', name: 'DOORS', placeId: '6516141723', profile: 'balanced', regionId: 'sg', isPreset: true, graphicsApi: 'auto' },
  { id: 'preset-pet-sim-99', name: 'Pet Simulator 99', placeId: '8737899170', profile: 'ultra-low', regionId: 'sg', isPreset: true, graphicsApi: 'auto' },
  { id: 'preset-blade-ball', name: 'Blade Ball', placeId: '13772394625', profile: 'competitive', regionId: 'jp', isPreset: true, graphicsApi: 'auto' },
  { id: 'preset-murder-mystery-2', name: 'Murder Mystery 2', placeId: '142823291', profile: 'balanced', regionId: 'sg', isPreset: true, graphicsApi: 'auto' },
  { id: 'preset-jujutsu-shenanigans', name: 'Jujutsu Shenanigans', placeId: '9391468976', profile: 'competitive', regionId: 'sg', isPreset: true, graphicsApi: 'auto' },
];
const DEFAULT_SETTINGS = {
  fontMode: 'builtin', builtinFont: 'inter', customFontFamily: null, customFontFile: null,
  defaultProfile: 'balanced', defaultRegionId: 'sg', multiInstanceDefault: false, instanceCount: 1, autoPowerPlan: true, graphicsApiDefault: 'auto',
};
const FPS_OPTIONS = [60, 120, 144, 240];

/* ---------------- Tauri detection + invoke wrapper ---------------- */
const tauriInvoke =
  window.__TAURI__?.core?.invoke ||
  (window.__TAURI_INTERNALS__?.invoke ? (cmd, args) => window.__TAURI_INTERNALS__.invoke(cmd, args) : null);
const hasTauri = typeof tauriInvoke === 'function';

const delay = (ms) => new Promise((r) => setTimeout(r, ms));

/* Mock backend (browser preview only) -------------------------------- */
const MOCK_KEY = 'obsi.preview.v3';
let mockCache = null;
function mockCacheItems() {
  if (!mockCache) {
    const L = 'C:\\\\Users\\\\user\\\\AppData\\\\Local';
    mockCache = [
      { id: 'roblox-logs', name: 'Log Roblox', category: 'Log', path: `${L}\\Roblox\\logs`, sizeBytes: 18400000, fileCount: 42, exists: true, safe: true },
      { id: 'obsi-logs', name: 'Log ObsiLite', category: 'Log', path: `${L}\\ObsiClient\\Logs`, sizeBytes: 6200000, fileCount: 15, exists: true, safe: true },
      { id: 'obsi-temp', name: 'Temp ObsiLite', category: 'Temp', path: `${L}\\Temp\\ObsiClient`, sizeBytes: 96400000, fileCount: 131, exists: true, safe: true },
      { id: 'webview2-cache', name: 'Cache WebView2 Roblox', category: 'WebView', path: `${L}\\Roblox\\UniversalApp\\WebView2\\EBWebView\\Default\\Cache`, sizeBytes: 210000000, fileCount: 864, exists: true, safe: false },
      { id: 'obsi-downloads', name: 'Paket Download ObsiLite (unduh ulang bila dibersihkan)', category: 'Cache', path: `${L}\\ObsiClient\\Downloads`, sizeBytes: 1240000000, fileCount: 22, exists: true, safe: false },
    ];
  }
  return mockCache;
}
function mockLoad() {
  try {
    const raw = localStorage.getItem(MOCK_KEY);
    if (raw) {
      const store = JSON.parse(raw);
      if (Array.isArray(store.games)) store.games = store.games.map((g) => ({ ...g, profile: normalizeProfileId(g.profile), graphicsApi: normalizeGraphicsApi(g.graphicsApi) }));
      if (store.settings) store.settings = { ...DEFAULT_SETTINGS, ...store.settings, defaultProfile: normalizeProfileId(store.settings.defaultProfile) };
      if (!store.fpsCap) store.fpsCap = { fps: 60, exists: true, backupExists: false };
      return store;
    }
  } catch (_) { /* ignore */ }
  return {
    games: structuredClone(PRESET_GAMES), settings: { ...DEFAULT_SETTINGS },
    selectedGameId: 'preset-blox-fruits', regionPingMs: {}, regionUpdatedAt: {},
    fpsCap: { fps: 60, exists: true, backupExists: false },
  };
}
function mockSave(s) { try { localStorage.setItem(MOCK_KEY, JSON.stringify(s)); } catch (_) { /* ignore */ } }

async function mockBackend(cmd, args = {}) {
  const store = mockLoad();
  switch (cmd) {
    case 'get_status':
      await delay(250);
      return {
        roblox: {
          installed: true, version: 'version-preview0000',
          path: 'C:\\Users\\user\\AppData\\Local\\Roblox\\Versions',
          playerExe: 'C:\\Users\\user\\AppData\\Local\\ObsiClient\\Versions\\version-preview0000\\RobloxPlayerBeta.exe',
          ownInstalled: true, ownVersion: 'version-preview0000',
          ownPath: 'C:\\Users\\user\\AppData\\Local\\ObsiClient\\Versions',
        },
        runningPlayers: 0, platform: 'windows',
      };
    case 'get_app_info': return { name: 'ObsiLite', version: '0.11.7' };
    case 'list_games': return store.games;
    case 'get_settings': return store.settings;
    case 'get_selected_game_id': return store.selectedGameId;
    case 'save_settings': store.settings = { ...store.settings, ...args.settings }; mockSave(store); return store.settings;
    case 'select_game': {
      if (store.games.some((g) => g.id === args.id)) { store.selectedGameId = args.id; mockSave(store); return { ok: true }; }
      return { ok: false };
    }
    case 'upsert_game': {
      const g = { ...args.game };
      g.profile = normalizeProfileId(g.profile);
      g.graphicsApi = normalizeGraphicsApi(g.graphicsApi);
      if (!g.id) {
        g.id = g.placeId
          ? `game-${g.placeId}`
          : `${(g.name || 'game').toLowerCase().trim().replace(/[^a-z0-9]+/g, '-').replace(/^-+|-+$/g, '') || 'game'}-${Date.now().toString(36)}`;
      }
      const i = store.games.findIndex((x) => x.id === g.id || (g.placeId && x.placeId === g.placeId));
      if (i >= 0) { g.id = store.games[i].id; g.isPreset = store.games[i].isPreset && g.isPreset; store.games[i] = g; }
      else store.games.push(g);
      mockSave(store); return g;
    }
    case 'delete_game': {
      const before = store.games.length;
      store.games = store.games.filter((g) => g.id !== args.id);
      if (store.selectedGameId === args.id) store.selectedGameId = store.games[0]?.id || null;
      mockSave(store); return { ok: store.games.length !== before };
    }
    case 'reset_all': {
      const fresh = { games: structuredClone(PRESET_GAMES), settings: { ...DEFAULT_SETTINGS }, selectedGameId: 'preset-blox-fruits', regionPingMs: {}, regionUpdatedAt: {}, fpsCap: { fps: 60, exists: true, backupExists: false } };
      mockSave(fresh); mockCache = null; return { games: fresh.games, settings: fresh.settings, selectedGameId: fresh.selectedGameId };
    }
    case 'list_regions':
      return REGIONS_BASE.map((r) => ({ ...r, pingMs: store.regionPingMs[r.id] ?? r.pingMs, updatedAt: store.regionUpdatedAt[r.id] ?? null }));
    case 'ping_regions': {
      await delay(1000);
      const now = Math.floor(Date.now() / 1000);
      for (const r of REGIONS_BASE) {
        store.regionPingMs[r.id] = Math.max(5, r.pingMs + (Math.floor(Math.random() * 11) - 5));
        store.regionUpdatedAt[r.id] = now;
      }
      mockSave(store);
      return REGIONS_BASE.map((r) => ({ ...r, pingMs: store.regionPingMs[r.id], updatedAt: now }));
    }
    case 'scan_cache': await delay(450); return structuredClone(mockCacheItems());
    case 'clean_cache': {
      await delay(800);
      let freed = 0, files = 0;
      for (const it of mockCacheItems()) {
        if ((args.ids || []).includes(it.id)) { freed += it.sizeBytes; files += it.fileCount; it.sizeBytes = 0; it.fileCount = 0; }
      }
      return { freedBytes: freed, filesDeleted: files, failed: 0, errors: [] };
    }
    case 'clean_prelaunch': {
      await delay(400);
      let freed = 0, files = 0;
      for (const it of mockCacheItems()) {
        if ((it.category === 'Log' || it.category === 'Temp') && it.sizeBytes > 0) {
          freed += it.sizeBytes; files += it.fileCount; it.sizeBytes = 0; it.fileCount = 0;
        }
      }
      return { freedBytes: freed, filesDeleted: files, failed: 0, errors: [] };
    }
    case 'get_fps_cap':
      return { ...(store.fpsCap || { fps: 60, exists: true, backupExists: false }) };
    case 'set_fps_cap': {
      store.fpsCap = { fps: args.fps ?? null, exists: true, backupExists: true };
      mockSave(store); return { ...store.fpsCap };
    }
    case 'reset_fps_cap': {
      store.fpsCap = { fps: 60, exists: true, backupExists: false };
      mockSave(store); return { ...store.fpsCap };
    }
    case 'get_power_status':
      return { currentGuid: '7b7f6f0c-1234-4abc-9def-0123456789ab', currentName: 'Seimbang', savedOriginalGuid: null, isHighPerformance: false };
    case 'get_gpu_info':
      return { vendor: 'Intel', renderer: 'Intel(R) UHD Graphics 620', glVersion: '4.6', glMajor: 4, glMinor: 6, integrated: true, software: false, legacy: false, suggestedUltraLow: true, probeOk: true };
    case 'launch_game':
      await delay(900);
      return { ok: true, method: 'Preview', message: 'Mode preview: peluncuran disimulasikan (backend Rust tidak terhubung).', pid: null };
    case 'get_profile_flags': return PROFILE_FLAGS[normalizeProfileId(args.profile)] || {};
    case 'get_game_info': {
      const mg = (store.games || []).find((x) => x.placeId === args.placeId);
      return { placeId: args.placeId, name: mg?.name ?? null, playing: null, visits: null, iconDataUrl: null, bannerDataUrl: null };
    }
    case 'save_custom_font':
      await delay(300);
      return { fontFamily: 'ObsiClientFont', fileName: args.fileName.replace(/[^\w.-]/g, '_'), ext: args.ext };
    case 'get_custom_font': return null;
    case 'delete_custom_font': return { ok: true };
    case 'open_path': return { ok: true };
    case 'check_update': return { updateAvailable: false, currentVersion: '0.11.7', latestVersion: null, releaseName: null, releaseUrl: null, downloadUrl: null };
    case 'open_update_download': return { ok: true };
    default: throw new Error(`Perintah tidak dikenal: ${cmd}`);
  }
}

async function invoke(cmd, args = {}) {
  if (hasTauri) return tauriInvoke(cmd, args);
  return mockBackend(cmd, args);
}

/* ---------------- state ---------------- */
const state = {
  status: null, games: [], settings: { ...DEFAULT_SETTINGS }, selectedGameId: null,
  regions: [], cacheItems: [], cacheSelected: new Set(),
  detailGameId: null, regionContextGameId: null,
  homeMulti: false, homeCount: 1, busy: false,
  fpsCap: { fps: null, exists: false, backupExists: false },
  powerStatus: null,
  customFont: null, // {dataUrl, ext, fileName}
  appInfo: { name: 'ObsiLite', version: '0.11.7' },
  gpuInfo: null,
  _gpuAutoApplied: false,
};

const profileOf = (id) => PROFILES.find((p) => p.id === id) || PROFILES[0];
const regionOf = (id) => (state.regions.length ? state.regions : REGIONS_BASE).find((r) => r.id === id) || REGIONS_BASE[0];
const activeGame = () => state.games.find((g) => g.id === state.selectedGameId) || state.games[0] || null;

function fmtBytes(n) {
  if (!n) return '0 B';
  const u = ['B', 'KB', 'MB', 'GB', 'TB'];
  let i = 0, v = n;
  while (v >= 1024 && i < u.length - 1) { v /= 1024; i++; }
  return `${v >= 100 ? Math.round(v) : v.toFixed(1).replace(/\.0$/, '')} ${u[i]}`;
}
function shortPath(p) {
  if (!p) return p;
  return p
    .replace(/^[a-z]:\\users\\[^\\]+\\appdata\\local\\/i, '%LOCALAPPDATA%\\')
    .replace(/^[a-z]:\\users\\[^\\]+\\/i, '~\\');
}
function pingBadge(ms) {
  if (ms < 50) return ['Sangat Baik', 'chip'];
  if (ms <= 100) return ['Baik', 'chip'];
  if (ms <= 180) return ['Sedang', 'chip chip-warn'];
  return ['Lambat', 'chip chip-warn'];
}
function fmtUpdated(ts) {
  if (!ts) return 'estimasi awal';
  const d = new Date(ts * 1000);
  return 'cek ' + d.toLocaleTimeString('id-ID', { hour: '2-digit', minute: '2-digit' });
}

/* ---------------- toast & modal ---------------- */
function toast(msg, type = '') {
  const t = document.createElement('div');
  t.className = 'toast ' + type;
  t.textContent = msg;
  $('toasts').appendChild(t);
  setTimeout(() => { t.style.opacity = '0'; setTimeout(() => t.remove(), 250); }, 3600);
}
const toastErr = (e) => toast((e && e.message) || String(e), 'err');

/* ---------------- update check ---------------- */
const UPDATE_DISMISSED_KEY = 'obsi.update.dismissedVersion';
let pendingUpdate = null;

function showUpdateBanner(info) {
  const title = $('updateBannerTitle');
  if (title) title.textContent = `Update ObsiLite v${info.latestVersion} tersedia`;
  const text = $('updateBannerText');
  if (text) {
    text.textContent = info.releaseName
      ? `Rilis baru: ${info.releaseName}. Klik Download untuk membuka halaman rilis di GitHub.`
      : 'Klik Download untuk membuka halaman rilis di GitHub.';
  }
  $('updateBanner')?.classList.remove('hidden');
}

async function checkForUpdates(manual = false) {
  try {
    const info = await invoke('check_update', { force: manual });
    if (info && info.updateAvailable) {
      pendingUpdate = info;
      let dismissed = null;
      try { dismissed = localStorage.getItem(UPDATE_DISMISSED_KEY); } catch (_) {}
      if (manual || dismissed !== info.latestVersion) showUpdateBanner(info);
      if (manual) toast(`Update ObsiLite v${info.latestVersion} tersedia.`, 'ok');
    } else if (manual && info) {
      toast(`ObsiLite v${info.currentVersion} sudah versi terbaru.`, 'ok');
    }
  } catch (e) { if (manual) toastErr(e); }
}

let confirmCb = null;
let lastFocus = null;
function trapFocusIn(container) {
  lastFocus = document.activeElement;
  document.querySelector('.shell')?.setAttribute('inert', '');
  const first = container.querySelector('button, input, select, [tabindex="0"]');
  if (first) first.focus();
}
function releaseFocus() {
  document.querySelector('.shell')?.removeAttribute('inert');
  if (lastFocus && lastFocus.focus) lastFocus.focus();
  lastFocus = null;
}
function openConfirm(title, text, confirmLabel, cb, danger = false) {
  $('modalTitle').textContent = title;
  $('modalText').textContent = text;
  const btn = $('modalConfirm');
  btn.textContent = confirmLabel;
  btn.className = danger ? 'btn-danger' : 'btn-primary';
  confirmCb = cb;
  $('modalBackdrop').classList.remove('hidden');
  trapFocusIn($('modalBackdrop'));
}
function closeConfirm() { $('modalBackdrop').classList.add('hidden'); confirmCb = null; releaseFocus(); }

/* ---------------- router ---------------- */
function showPage(page) {
  document.querySelectorAll('.nav-btn').forEach((b) => {
    const on = b.dataset.page === page;
    b.classList.toggle('active', on);
    if (on) b.setAttribute('aria-current', 'page'); else b.removeAttribute('aria-current');
  });
  document.querySelectorAll('.page').forEach((p) => p.classList.toggle('active', p.id === `page-${page}`));
  $('contentScroll').scrollTop = 0;
  const runHooks = () => {
    const pageEl = document.getElementById(`page-${page}`);
    if (!pageEl || !pageEl.classList.contains('active')) return;
    if (page === 'cleaner' && !state.cacheItems.length) scanCache(false);
    if (page === 'region') renderRegions();
    if (page === 'games') renderGames();
    if (page === 'settings') { renderInstallInfo(); refreshPowerStatus(); loadGpuInfo(); }
  };
  if (page === 'home') runHooks();
  else requestAnimationFrame(() => setTimeout(runHooks, 0));
}

/* ---------------- home ---------------- */
function renderHome() {
  const s = state.status;
  if (s) {
    const runTxt = s.runningPlayers > 0 ? ` · ${s.runningPlayers} proses Roblox berjalan` : '';
    $('playerBtnSub').textContent = s.roblox?.ownInstalled
      ? `Roblox Player terinstall (punya ObsiLite) — klik untuk langsung membuka${runTxt}`
      : (s.roblox?.installed || s.strap?.detected)
        ? `Klik untuk mengunduh Roblox Player ke ObsiLite${runTxt}`
        : `Klik untuk mengunduh & membuka Roblox Player${runTxt}`;
    $('footStrap').textContent = s.roblox?.ownInstalled ? 'Roblox: Terinstall (ObsiLite)' : 'Roblox: Belum terunduh (akan diunduh saat Play)';
  }
  const pb = $('btnLaunchPlayer');
  if (pb) pb.disabled = state.busy;
  const chip = $('backendChip');
  chip.innerHTML = hasTauri
    ? '<span class="dot dot-ok"></span><span>Backend Rust terhubung</span>'
    : '<span class="dot dot-warn"></span><span>Mode Preview — backend belum terhubung</span>';
}

async function refreshStatus() {
  try {
    state.status = await invoke('get_status');
    renderHome(); renderInstallInfo();
  } catch (e) { toastErr(e); }
}

function onLaunchProgress(event) {
  const payload = event?.payload ?? event ?? {};
  const percent = payload.percent;
  const message = payload.message ?? '';
  if (!state.busy) return; // ignore late backend events after launch finished
  const progress = $('launchProgress');
  if (progress) progress.classList.remove('hidden');
  const text = $('launchText');
  if (text) text.textContent = `${message}${percent != null ? ` (${percent}%)` : ''}`;
  const bar = $('launchBar');
  if (bar) {
    if (percent != null) {
      bar.className = 'progress-bar';
      bar.style.width = `${percent}%`;
    } else {
      bar.className = 'progress-bar indeterminate';
      bar.style.width = '';
    }
  }
}

async function launchGame(game, opts = {}) {
  if (!game || state.busy) return;
  state.busy = true;
  const pbtn = $('btnLaunchPlayer');
  if (pbtn) pbtn.disabled = true;
  $('launchText').textContent = `Meluncurkan ${game.name}…`;
  $('launchProgress').classList.remove('hidden');
  try {
    const res = await invoke('launch_game', {
      placeId: game.placeId, profile: game.profile, regionId: game.regionId, graphicsApi: game.graphicsApi || 'auto',
      multiInstance: opts.single ? false : state.homeMulti,
      instanceCount: opts.single ? 1 : state.homeCount,
    });
    toast(res?.message || 'Roblox diluncurkan.', 'ok');
    setTimeout(refreshStatus, 1800);
  } catch (e) { toastErr(e); }
  finally {
    state.busy = false;
    if (pbtn) pbtn.disabled = false;
    $('launchProgress').classList.add('hidden');
  }
}

/* Corestrap-style direct launch: open Roblox Player home, no specific game. */
function launchRobloxPlayer() {
  const g = activeGame();
  launchGame({
    id: '__roblox_player__', name: 'Roblox Player', placeId: '',
    profile: g ? g.profile : state.settings.defaultProfile,
    regionId: g ? g.regionId : state.settings.defaultRegionId,
    isPreset: false,
  }, { single: true });
}

/* ---------------- games ---------------- */
function scrollGameDetailIntoView() {
  const el = $('gameDetail');
  if (!el) return;
  const reduceMotion = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
  el.scrollIntoView({ block: 'start', behavior: reduceMotion ? 'auto' : 'smooth' });
}
let gamesRenderKey = '';
function renderGames() {
  const q = ($('gameSearch').value || '').trim().toLowerCase();
  const key = [q, state.detailGameId, state.selectedGameId,
    state.games.map((g) => `${g.id}:${g.name}:${g.placeId}:${g.profile}:${g.regionId}:${g.isPreset ? 1 : 0}`).join('|')].join('#');
  if (key === gamesRenderKey) return;
  const list = state.games.filter((g) => g.name.toLowerCase().includes(q) || String(g.placeId || '').includes(q));
  $('gamesEmpty').classList.toggle('hidden', list.length > 0);
  $('gamesGrid').innerHTML = list.map((g) => {
    const initial = esc(g.name.trim().charAt(0).toUpperCase() || '?');
    return `
    <article class="game-card ${g.id === state.detailGameId ? 'selected' : ''} ${g.id === state.selectedGameId ? 'active-game' : ''}" data-card="${esc(g.id)}" tabindex="0">
      <div class="game-banner">
        <div class="game-banner-fallback">${initial}</div>
        <div class="game-logo"><span>${initial}</span></div>
      </div>
      <div class="game-body">
        <h3>${esc(g.name)}</h3>
        <div class="game-place">${g.placeId ? `PlaceId ${esc(g.placeId)}` : 'Tanpa PlaceId'}</div>
        <div class="game-stats" data-stats="${esc(g.id)}"></div>
        <div class="game-meta">
          <span>${esc(profileOf(g.profile).label)}</span><span class="sep">·</span>
          <span>${esc(regionOf(g.regionId).code)}</span>
          ${g.isPreset ? '<span class="sep">·</span><span>Preset</span>' : ''}
        </div>
        <div class="game-actions">
          <button class="btn-icon" data-act="play" data-id="${esc(g.id)}" aria-label="Mainkan ${esc(g.name)}" title="Play"><svg><use href="#i-play"/></svg></button>
          <button class="btn-icon" data-act="detail" data-id="${esc(g.id)}" aria-label="Detail ${esc(g.name)}" title="Profil & region"><svg><use href="#i-gear"/></svg></button>
          ${g.isPreset ? '' : `<button class="btn-icon" data-act="edit" data-id="${esc(g.id)}" aria-label="Ubah ${esc(g.name)}" title="Ubah"><svg><use href="#i-zap"/></svg></button>
          <button class="btn-icon danger" data-act="delete" data-id="${esc(g.id)}" aria-label="Hapus ${esc(g.name)}" title="Hapus"><svg><use href="#i-trash"/></svg></button>`}
        </div>
      </div>
    </article>`;
  }).join('');
  renderDetail(list);
  $('gameDetail').classList.toggle('hidden', list.length === 0);
  (async () => {
    for (let i = 0; i < list.length; i += 3) await Promise.all(list.slice(i, i + 3).map(hydrateArt));
  })();
  gamesRenderKey = key;
}

const artCache = new Map();
const artPending = new Map();
const ART_CACHE_MAX = 12;
function fmtCount(n) {
  if (n == null) return '';
  if (n >= 1e6) return (n / 1e6).toFixed(1).replace('.', ',') + ' jt';
  if (n >= 1e3) return (n / 1e3).toFixed(1).replace('.', ',') + ' rb';
  return String(n);
}
function cacheArt(placeId, info) {
  if (artCache.size >= ART_CACHE_MAX) artCache.delete(artCache.keys().next().value);
  artCache.set(placeId, info);
}
async function hydrateArt(g) {
  if (!g.placeId) return;
  let info = artCache.get(g.placeId);
  if (info === undefined) {
    let pending = artPending.get(g.placeId);
    if (!pending) {
      pending = invoke('get_game_info', { placeId: g.placeId })
        .then((res) => { cacheArt(g.placeId, res); return res; })
        .catch(() => null)
        .finally(() => artPending.delete(g.placeId));
      artPending.set(g.placeId, pending);
    }
    info = await pending;
  }
  if (!info) return;
  const card = document.querySelector(`[data-card="${CSS.escape(g.id)}"]`);
  if (!card) return;
  const banner = card.querySelector('.game-banner');
  if (info.bannerDataUrl && banner && !banner.querySelector('.game-banner-img')) {
    banner.insertAdjacentHTML('afterbegin', `<img class="game-banner-img" alt="" decoding="async" loading="lazy" width="384" height="216" src="${info.bannerDataUrl}">`);
    banner.querySelector('.game-banner-fallback')?.remove();
  }
  const logo = card.querySelector('.game-logo');
  if (info.iconDataUrl && logo && !logo.querySelector('img')) logo.innerHTML = `<img alt="" decoding="async" width="150" height="150" src="${info.iconDataUrl}">`;
  const stats = card.querySelector('.game-stats');
  if (stats && info.playing != null) {
    stats.innerHTML = `<span class="game-stat"><i class="dot-live"></i><b>${fmtCount(info.playing)}</b> bermain</span>`;
  }
}

function renderDetail(list = state.games) {
  const box = $('gameDetail');
  const g = list.find((x) => x.id === state.detailGameId) || list[0];
  if (!g) { box.innerHTML = '<p class="dim">Pilih game untuk mengatur profil & region.</p>'; return; }
  state.detailGameId = g.id;
  box.innerHTML = `
    <div class="detail-head">
      <h3>${esc(g.name)}</h3>
      ${g.placeId ? `<span class="chip chip-dim mono">PlaceId ${esc(g.placeId)}</span>` : ''}
      ${g.isPreset ? '<span class="chip">Preset</span>' : '<span class="chip chip-dim">Custom</span>'}
    </div>
    <p class="dim small">Profil performa — ditulis sebagai FastFlag saat Play (mengikuti allowlist Roblox).</p>
    <div class="segmented" role="radiogroup" aria-label="Profil performa">
      ${PROFILES.map((p) => `<button class="seg-opt ${g.profile === p.id ? 'sel' : ''}" data-profile="${p.id}" role="radio" aria-checked="${g.profile === p.id}"><b>${esc(p.label)}</b><span>${esc(p.desc)}</span></button>`).join('')}
    </div>
    <div class="detail-row">
      <label for="detailRegion">Region</label>
      <select class="select" id="detailRegion">
        ${regionOfList().map((r) => `<option value="${esc(r.id)}" ${g.regionId === r.id ? 'selected' : ''}>${esc(r.code)} · ${esc(r.name)}</option>`).join('')}
      </select>
    </div>
    <p class="note">${g.placeId ? 'Profil & region tersimpan per game dan dipakai saat Play.' : 'Game nama saja (tanpa PlaceId): Play akan membuka halaman utama Roblox. Profil & region tetap tersimpan untuk game ini.'}</p>
    <div class="detail-row">
      <button class="btn-primary" id="detailPlay"><svg><use href="#i-play"/></svg><span>Mainkan</span></button>
      <button class="btn-ghost" id="detailActivate">Jadikan Game Aktif</button>
      ${g.isPreset ? '' : '<button class="btn-danger" id="detailDelete"><svg><use href="#i-trash"/></svg><span>Hapus Game</span></button>'}
    </div>`;
  box.querySelectorAll('[data-profile]').forEach((b) => b.addEventListener('click', async () => {
    const saved = await upsertGame({ ...g, profile: b.dataset.profile });
    if (saved) toast(`Profil ${g.name} → ${profileOf(b.dataset.profile).label}`, 'ok');
  }));
  $('detailRegion').addEventListener('change', async (e) => {
    const saved = await upsertGame({ ...g, regionId: e.target.value });
    if (saved) toast(`Region ${g.name} → ${regionOf(e.target.value).code}`, 'ok');
    else e.target.value = g.regionId;
  });
  $('detailPlay').addEventListener('click', () => launchGame(g));
  $('detailActivate').addEventListener('click', async () => {
    try { await invoke('select_game', { id: g.id }); state.selectedGameId = g.id; renderGames(); renderHome(); renderRegionContext(); toast(`${g.name} jadi game aktif.`, 'ok'); }
    catch (e) { toastErr(e); }
  });
  const del = $('detailDelete');
  if (del) del.addEventListener('click', () => confirmDelete(g));
}

function regionOfList() { return state.regions.length ? state.regions : REGIONS_BASE; }

async function upsertGame(game) {
  try {
    const saved = await invoke('upsert_game', { game });
    const i = state.games.findIndex((x) => x.id === saved.id);
    if (i >= 0) state.games[i] = saved; else state.games.push(saved);
    if (!state.selectedGameId) state.selectedGameId = saved.id;
    state.detailGameId = saved.id;
    renderGames(); renderHome(); renderRegionContext();
    return saved;
  } catch (e) { toastErr(e); return null; }
}

function confirmDelete(game) {
  openConfirm('Hapus game?', `"${game.name}" akan dihapus dari daftar ObsiLite. Profil & region game ini ikut terhapus.`, 'Hapus', async () => {
    try {
      await invoke('delete_game', { id: game.id });
      state.games = state.games.filter((x) => x.id !== game.id);
      if (state.selectedGameId === game.id) state.selectedGameId = state.games[0]?.id || null;
      state.detailGameId = state.selectedGameId;
      renderGames(); renderHome(); renderRegionContext();
      toast('Game dihapus.', 'ok');
    } catch (e) { toastErr(e); }
  }, true);
}

/* game modal */
let editingGame = null;
function openGameModal(game = null) {
  editingGame = game;
  $('gameModalTitle').textContent = game ? 'Ubah Game' : 'Tambah Game';
  $('gameNameInput').value = game ? game.name : '';
  $('gamePlaceInput').value = game ? (game.placeId || '') : '';
  $('gameModalError').textContent = '';
  $('gameModalBackdrop').classList.remove('hidden');
  trapFocusIn($('gameModalBackdrop'));
  setTimeout(() => $('gameNameInput').focus(), 50);
}
function closeGameModal() { $('gameModalBackdrop').classList.add('hidden'); editingGame = null; releaseFocus(); }

/* ---------------- regions ---------------- */
function renderRegionContext() {
  if (!state.regionContextGameId || !state.games.some((g) => g.id === state.regionContextGameId)) {
    state.regionContextGameId = state.games.some((g) => g.id === state.selectedGameId) ? state.selectedGameId : state.games[0]?.id || null;
  }
  const q = ($('regionGameSearch').value || '').trim().toLowerCase();
  const list = state.games.filter((g) => !q || g.name.toLowerCase().includes(q));
  $('regionGameResults').innerHTML = list.length
    ? list.map((g) => `<button type="button" class="game-chip ${g.id === state.regionContextGameId ? 'sel' : ''}" data-gameid="${esc(g.id)}">${esc(g.name)}</button>`).join('')
    : '<span class="region-none">Tidak ada game yang cocok.</span>';
}
let regionsRenderKey = '';
function renderRegions() {
  if (!state.regionContextGameId || !state.games.some((g) => g.id === state.regionContextGameId)) {
    state.regionContextGameId = state.games.some((g) => g.id === state.selectedGameId) ? state.selectedGameId : state.games[0]?.id || null;
  }
  const q = ($('regionGameSearch').value || '').trim().toLowerCase();
  const key = [q, state.regionContextGameId, state.settings.defaultRegionId,
    state.games.map((g) => `${g.id}:${g.name}:${g.regionId}`).join('|'),
    state.regions.map((r) => `${r.id}:${r.pingMs}`).join('|')].join('#');
  if (key === regionsRenderKey) return;
  regionsRenderKey = key;
  renderRegionContext();
  const gid = state.regionContextGameId;
  const game = state.games.find((g) => g.id === gid);
  const activeRegion = game ? game.regionId : state.settings.defaultRegionId;
  $('regionList').innerHTML = regionOfList().map((r) => {
    const active = r.id === activeRegion;
    return `<button class="region-row ${active ? 'active' : ''}" data-region="${esc(r.id)}" ${active ? 'aria-current="true"' : ''}>
      <span class="region-code">${esc(r.code)}</span>
      <span class="region-name">${esc(r.name)}</span>
      <span class="region-ping">≈ ${r.pingMs} ms</span>
    </button>`;
  }).join('') || '<div class="loading-row">Memuat region…</div>';
}

/* ---------------- cleaner ---------------- */
async function scanCache(announce) {
  if (state._scanning) return state._scanning;
  state._scanning = (async () => {
    $('cacheList').innerHTML = '<div class="loading-row"><span class="spinner"></span> Memindai cache…</div>';
    try {
      state.cacheItems = await invoke('scan_cache');
      state.cacheSelected = new Set(state.cacheItems.filter((i) => i.exists && i.sizeBytes > 0 && i.safe).map((i) => i.id));
      renderCache();
      if (announce) toast('Pindaian cache selesai.', 'ok');
    } catch (e) { $('cacheList').innerHTML = ''; toastErr(e); }
  })();
  try { await state._scanning; } finally { state._scanning = null; }
}
function renderCache() {
  const items = [...state.cacheItems].sort((a, b) => b.sizeBytes - a.sizeBytes);
  const existing = items.filter((i) => i.exists && i.sizeBytes > 0);
  $('cleanItemCount').textContent = `${existing.length} item`;
  if (!existing.length) {
    $('cacheList').innerHTML = '<div class="empty-state"><svg><use href="#i-broom"/></svg><p>Tidak ada cache ditemukan.</p></div>';
  } else {
    $('cacheList').innerHTML = items.map((i) => `
      <label class="cache-row">
        <input type="checkbox" class="cache-check" data-cache="${esc(i.id)}" ${state.cacheSelected.has(i.id) ? 'checked' : ''} ${i.exists && i.sizeBytes > 0 ? '' : 'disabled'}>
        <svg style="color:var(--violet-300)"><use href="#i-folder"/></svg>
        <span class="cache-meta">
          <span class="cache-name">${esc(i.name)} <span class="chip chip-dim">${esc(i.category)}</span>${i.safe ? '<span class="chip">Aman</span>' : '<span class="chip chip-warn">Hati-hati</span>'}</span><br>
          <span class="cache-path" title="${esc(i.path)}">${esc(shortPath(i.path))}</span>
        </span>
        <span class="cache-size">${i.exists ? fmtBytes(i.sizeBytes) : '—'}<small>${i.exists ? `${i.fileCount} berkas` : 'tidak ada'}</small></span>
      </label>`).join('');
    $('cacheList').querySelectorAll('[data-cache]').forEach((cb) =>
      cb.addEventListener('change', () => {
        if (cb.checked) state.cacheSelected.add(cb.dataset.cache); else state.cacheSelected.delete(cb.dataset.cache);
        renderCleanSummary();
      }));
  }
  renderCleanSummary();
}
function renderCleanSummary() {
  const sel = state.cacheItems.filter((i) => state.cacheSelected.has(i.id));
  const total = sel.reduce((a, i) => a + i.sizeBytes, 0);
  $('cleanSelectedSize').textContent = fmtBytes(total);
  $('btnCleanNow').disabled = sel.length === 0;
  $('btnCleanLabel').textContent = sel.length ? `Bersihkan (${fmtBytes(total)})` : 'Bersihkan';
}
async function cleanNow() {
  const sel = state.cacheItems.filter((i) => state.cacheSelected.has(i.id));
  if (!sel.length) return;
  const total = sel.reduce((a, i) => a + i.sizeBytes, 0);
  openConfirm('Bersihkan cache?', `Bersihkan ${fmtBytes(total)} dari ${sel.length} item? Konten folder cache akan dikosongkan; folder penting dan versi game tidak disentuh.`, 'Bersihkan', async () => {
    $('cleanProgress').classList.remove('hidden');
    $('btnCleanNow').disabled = true; $('btnRescanCache').disabled = true;
    try {
      const res = await invoke('clean_cache', { ids: sel.map((i) => i.id) });
      const box = $('cleanResult');
      box.classList.remove('hidden');
      box.innerHTML = `<h3>Hasil pembersihan</h3>
        <p class="dim">Dibersihkan: <b>${fmtBytes(res.freedBytes)}</b> · ${res.filesDeleted} berkas · gagal: ${res.failed}</p>
        ${res.errors && res.errors.length ? `<div class="result-errors">${esc(res.errors.join('\n'))}</div>` : ''}`;
      toast(`Cache dibersihkan: ${fmtBytes(res.freedBytes)}`, 'ok');
      await scanCache(false);
    } catch (e) { toastErr(e); }
    finally {
      $('cleanProgress').classList.add('hidden');
      $('btnRescanCache').disabled = false;
      renderCleanSummary();
    }
  }, true);
}

/* ---------------- settings / fonts ---------------- */
let saveTimer = null;
async function persistSettings(patch) {
  state.settings = { ...state.settings, ...patch };
  clearTimeout(saveTimer);
  saveTimer = setTimeout(async () => {
    try { state.settings = await invoke('save_settings', { settings: state.settings }); syncSettingsUI(false); }
    catch (e) { toastErr(e); }
  }, 250);
}
function applyCurrentFont() {
  const dyn = $('dynamicFont');
  if (state.settings.fontMode === 'custom' && state.customFont) {
    const fmt = state.customFont.ext === 'otf' ? 'opentype' : 'truetype';
    dyn.textContent = `@font-face{font-family:'ObsiClientFont';src:url("${state.customFont.dataUrl}") format("${fmt}");font-display:swap;}`;
    document.documentElement.style.setProperty('--font-ui', "'ObsiClientFont', 'Segoe UI', sans-serif");
  } else {
    dyn.textContent = '';
    const f = BUILTIN_FONTS.find((x) => x.id === state.settings.builtinFont) || BUILTIN_FONTS[0];
    document.documentElement.style.setProperty('--font-ui', f.stack);
  }
  syncSettingsUI(false);
}
function syncSettingsUI(resetFontSelect = true) {
  const s = state.settings;
  if (resetFontSelect || $('fontSelect').value !== s.builtinFont) $('fontSelect').value = s.builtinFont;
  $('toggleMultiDefault').setAttribute('aria-checked', String(s.multiInstanceDefault));
  const togglePower = $('togglePower');
  if (togglePower) togglePower.setAttribute('aria-checked', String(!!s.autoPowerPlan));
  $('defCount').textContent = s.instanceCount;
  if ($('defaultProfileSelect').value !== s.defaultProfile) $('defaultProfileSelect').value = s.defaultProfile;
  if ($('defaultRegionSelect').value !== s.defaultRegionId && s.defaultRegionId) $('defaultRegionSelect').value = s.defaultRegionId;
  const settingGraphicsApi = $('settingGraphicsApi');
  if (settingGraphicsApi) settingGraphicsApi.value = normalizeGraphicsApi(s.graphicsApiDefault);
  const custom = s.fontMode === 'custom';
  $('btnResetFont').classList.toggle('hidden', !custom);
  $('fontStatus').textContent = custom
    ? `Font custom aktif: ${s.customFontFile || 'font'} ${hasTauri ? '(tersimpan)' : '(sesi ini saja — mode preview)'}.`
    : 'Font bawaan aktif.';
  applyFontPreview();
}
function applyFontPreview() {
  const fam = state.settings.fontMode === 'custom' ? "'ObsiClientFont', sans-serif" : (BUILTIN_FONTS.find((x) => x.id === state.settings.builtinFont) || BUILTIN_FONTS[0]).stack;
  $('fontPreview').style.fontFamily = fam;
}
function fileToBase64(file) {
  return new Promise((resolve, reject) => {
    const rd = new FileReader();
    rd.onerror = () => reject(new Error('Gagal membaca file font.'));
    rd.onload = () => {
      const bytes = new Uint8Array(rd.result);
      let bin = '';
      const CH = 0x8000;
      for (let i = 0; i < bytes.length; i += CH) bin += String.fromCharCode(...bytes.subarray(i, i + CH));
      resolve(btoa(bin));
    };
    rd.readAsArrayBuffer(file);
  });
}
async function importFontFile(file) {
  if (!file) return;
  const ext = (file.name.split('.').pop() || '').toLowerCase();
  if (ext !== 'ttf' && ext !== 'otf') { toast('Hanya file .ttf atau .otf.', 'err'); return; }
  if (file.size > 10 * 1024 * 1024) { toast('Ukuran font melebihi batas 10 MB.', 'err'); return; }
  try {
    toast('Mengimpor font…');
    const b64 = await fileToBase64(file);
    const saved = await invoke('save_custom_font', { fileName: file.name, ext, dataBase64: b64 });
    state.customFont = { ext: saved.ext, fileName: saved.fileName, dataUrl: `data:font/${saved.ext};base64,${b64}` };
    await persistSettings({ fontMode: 'custom', customFontFamily: saved.fontFamily, customFontFile: saved.fileName });
    applyCurrentFont();
    toast(`Font "${saved.fileName}" diterapkan.`, 'ok');
  } catch (e) { toastErr(e); }
}
let installInfoKey = '';
function renderInstallInfo() {
  const s = state.status;
  const el = $('installInfo');
  if (!s) { el.innerHTML = '<p class="dim">Memuat…</p>'; return; }
  const key = [s.roblox?.ownInstalled ? 1 : 0, s.roblox?.ownVersion || '', s.roblox?.ownPath || '',
    s.roblox?.playerExe || '', state.appInfo.version].join('#');
  if (key === installInfoKey) return;
  installInfoKey = key;
  const ownInstalled = !!s.roblox?.ownInstalled;
  const ownVersion = s.roblox?.ownVersion || '';
  const ownPath = s.roblox?.ownPath || '';
  const ownExeFull = ownInstalled
    ? (ownVersion ? `${ownPath}\\${ownVersion}\\RobloxPlayerBeta.exe` : (s.roblox?.playerExe || ''))
    : '';
  const version = state.appInfo.version;
  const row = (k, v, title) => `<div class="info-row"><span class="dim">${k}</span><span class="mono" title="${esc(title ?? v)}">${esc(v || '—')}</span></div>`;
  el.innerHTML =
    row('Roblox (ObsiLite)', ownInstalled ? (ownVersion ? `Terinstall (${ownVersion})` : 'Terinstall') : 'Belum terunduh — akan diunduh saat Play') +
    row('Path Roblox (ObsiLite)', shortPath(ownPath), ownPath) +
    row('Player EXE (ObsiLite)', ownInstalled ? shortPath(ownExeFull) : '—', ownInstalled ? ownExeFull : '—') +
    row('Versi ObsiLite', version);
}

/* ---------------- FPS cap & power status ---------------- */
function renderFpsPanel() {
  const cap = state.fpsCap || { fps: null, exists: false, backupExists: false };
  const text = $('fpsCurrentText');
  if (text) text.textContent = cap.exists ? `FramerateCap saat ini: ${cap.fps ?? 'tidak terbaca'} FPS` : 'File GlobalBasicSettings_13.xml belum ada — jalankan Roblox sekali dulu.';
  const box = $('fpsButtons');
  if (box) {
    box.innerHTML = FPS_OPTIONS.map((fps) => `<button type="button" class="seg-opt ${cap.fps === fps ? 'sel' : ''}" data-fps="${fps}" aria-pressed="${cap.fps === fps}"><b>${fps} FPS</b></button>`).join('');
  }
}
async function loadFpsCap() {
  try { state.fpsCap = await invoke('get_fps_cap'); } catch (_) { /* keep default */ }
  renderFpsPanel();
}
async function refreshPowerStatus() {
  const el = $('powerStatusText');
  if (!el) return;
  try {
    const st = await invoke('get_power_status');
    state.powerStatus = st;
    el.textContent = `Power plan aktif: ${st.currentName} (${st.currentGuid})` + (st.savedOriginalGuid ? ` · tersimpan untuk dikembalikan: ${st.savedOriginalGuid}` : '');
  } catch (_) {
    el.textContent = 'Status power plan tidak tersedia.';
  }
}

/* ---------------- GPU info (Setting 4play) ---------------- */
function renderGpuInfo() {
  const el = $('gpuInfoText');
  const btn = $('btnApplyUltraLow');
  if (!el) return;
  const info = state.gpuInfo;
  if (!info || !info.probeOk) {
    el.textContent = info ? 'Deteksi GPU tidak tersedia.' : '';
    if (btn) btn.classList.add('hidden');
    return;
  }
  const renderer = info.renderer || 'GPU tidak dikenal';
  const gl = info.glVersion ? ` (${info.glVersion})` : '';
  el.textContent = `GPU terdeteksi: ${renderer}${gl}` + (info.suggestedUltraLow ? ' — cocok untuk Ultra Low Spec' : '');
  if (btn) btn.classList.toggle('hidden', !(info.suggestedUltraLow && state.settings.defaultProfile !== 'ultra-low'));
}
async function loadGpuInfo() {
  try {
    state.gpuInfo = await invoke('get_gpu_info');
  } catch (_) {
    state.gpuInfo = null;
    renderGpuInfo();
    return;
  }
  const info = state.gpuInfo;
  if (info && info.probeOk && info.suggestedUltraLow && state.settings.defaultProfile === 'balanced' && !state._gpuAutoApplied) {
    state._gpuAutoApplied = true;
    persistSettings({ defaultProfile: 'ultra-low' });
    syncSettingsUI();
    renderGpuInfo();
    toast('GPU terintegrasi/legacy terdeteksi — profil default diset ke Ultra Low Spec.');
    return;
  }
  renderGpuInfo();
}

/* ---------------- load ---------------- */
async function loadAll() {
  const settled = (p, fb) => p.then((v) => v ?? fb).catch(() => fb);
  const [appInfo, status, games, settings, regions, sel] = await Promise.all([
    settled(invoke('get_app_info'), state.appInfo),
    settled(invoke('get_status'), null),
    settled(invoke('list_games'), []),
    settled(invoke('get_settings'), {}),
    settled(invoke('list_regions'), []),
    settled(invoke('get_selected_game_id'), null),
  ]);
  state.appInfo = appInfo;
  state.status = status;
  state.games = games;
  state.settings = { ...DEFAULT_SETTINGS, ...settings };
  state.regions = regions;
  state.selectedGameId = sel;
  if (!state.selectedGameId && state.games[0]) state.selectedGameId = state.games[0].id;
  state.detailGameId = state.selectedGameId;
  state.regionContextGameId = state.selectedGameId;
  state.homeMulti = !!state.settings.multiInstanceDefault;
  state.homeCount = state.settings.instanceCount || 1;
  // Custom font restore (Tauri: backend holds the file; preview: session only).
  if (state.settings.fontMode === 'custom' && hasTauri) {
    const fd = await settled(invoke('get_custom_font'), null);
    if (fd) state.customFont = { ext: fd.ext, fileName: fd.fileName, dataUrl: `data:${fd.mime};base64,${fd.dataBase64}` };
  }
  $('tbVersion').textContent = 'v' + state.appInfo.version;
  $('aboutVersion').textContent = state.appInfo.version;
}

function fillSettingSelects() {
  $('fontSelect').innerHTML = BUILTIN_FONTS.map((f) => `<option value="${f.id}">${esc(f.label)}</option>`).join('');
  $('defaultProfileSelect').innerHTML = PROFILES.map((p) => `<option value="${p.id}">${esc(p.label)}</option>`).join('');
  $('defaultRegionSelect').innerHTML = REGIONS_BASE.map((r) => `<option value="${r.id}">${esc(r.code)} — ${esc(r.name)}</option>`).join('');
}

/* ---------------- events ---------------- */
function bindEvents() {
  document.querySelectorAll('.nav-btn').forEach((b) => b.addEventListener('click', () => showPage(b.dataset.page)));

  /* window controls (Tauri only; preview = toast) */
  const win = window.__TAURI__?.window?.getCurrentWindow?.() || null;
  const winAct = (fn, label) => () => {
    if (win && win[fn]) win[fn]().catch(toastErr);
    else if (!hasTauri) toast(`Mode preview: tombol ${label} tidak berfungsi di browser.`);
  };
  $('btnClose').addEventListener('click', winAct('close', 'Tutup'));
  $('btnMin').addEventListener('click', winAct('minimize', 'Minimalkan'));
  $('btnMax').addEventListener('click', winAct('toggleMaximize', 'Maksimalkan'));

  /* update banner & manual check */
  $('updateDownloadBtn')?.addEventListener('click', () => {
    const url = pendingUpdate?.downloadUrl || pendingUpdate?.releaseUrl;
    if (url) invoke('open_update_download', { url }).catch(toastErr);
  });
  $('updateDismissBtn')?.addEventListener('click', () => {
    $('updateBanner')?.classList.add('hidden');
    if (pendingUpdate?.latestVersion) {
      try { localStorage.setItem(UPDATE_DISMISSED_KEY, pendingUpdate.latestVersion); } catch (_) {}
    }
  });
  $('checkUpdateBtn')?.addEventListener('click', () => checkForUpdates(true));

  /* home */
  $('btnLaunchPlayer').addEventListener('click', launchRobloxPlayer);
  $('quickPlay').addEventListener('click', () => launchGame(activeGame()));
  $('quickClean').addEventListener('click', () => { showPage('cleaner'); scanCache(true); });
  $('quickAdd').addEventListener('click', () => { showPage('games'); openGameModal(); });
  const rescan = () => refreshStatus().then(() => toast('Deteksi diperbarui.', 'ok'));
  $('quickRefresh').addEventListener('click', rescan);

  /* games */
  $('btnAddGame').addEventListener('click', () => openGameModal());
  let searchTimer;
  $('gameSearch').addEventListener('input', () => { clearTimeout(searchTimer); searchTimer = setTimeout(renderGames, 120); });
  $('gamesGrid').addEventListener('error', (e) => { const t = e.target; if (t && t.tagName === 'IMG') t.remove(); }, true);
  $('gamesGrid').addEventListener('click', async (e) => {
    const btn = e.target.closest('[data-act]');
    const card = e.target.closest('[data-card]');
    if (btn) {
      const g = state.games.find((x) => x.id === btn.dataset.id);
      if (!g) return;
      if (btn.dataset.act === 'play') launchGame(g);
      else if (btn.dataset.act === 'detail') { state.detailGameId = g.id; renderGames(); scrollGameDetailIntoView(); }
      else if (btn.dataset.act === 'edit') openGameModal(g);
      else if (btn.dataset.act === 'delete') confirmDelete(g);
      return;
    }
    if (card) { state.detailGameId = card.dataset.card; renderGames(); scrollGameDetailIntoView(); }
  });
  $('gamesGrid').addEventListener('keydown', (e) => {
    if (e.key !== 'Enter' && e.key !== ' ') return;
    if (e.target.closest?.('[data-act]')) return;
    const card = e.target.closest?.('[data-card]');
    if (!card) return;
    e.preventDefault();
    state.detailGameId = card.dataset.card;
    renderGames();
    scrollGameDetailIntoView();
  });
  $('gameModalClose').addEventListener('click', closeGameModal);
  $('gameModalCancel').addEventListener('click', closeGameModal);
  $('gameModalBackdrop').addEventListener('click', (e) => { if (e.target === e.currentTarget) closeGameModal(); });
  ['gameNameInput', 'gamePlaceInput'].forEach((id) => {
    const inp = $(id);
    if (inp) inp.addEventListener('keydown', (e) => { if (e.key === 'Enter') { e.preventDefault(); $('gameModalSave').click(); } });
  });
  $('gameModalSave').addEventListener('click', async () => {
    const name = $('gameNameInput').value.trim();
    if (!name || name.length > 60) { $('gameModalError').textContent = 'Nama game harus 1-60 karakter.'; return; }
    const placeId = ($('gamePlaceInput')?.value || '').trim() || (editingGame ? editingGame.placeId : '');
    const base = editingGame || {
      id: '', name, placeId, profile: state.settings.defaultProfile,
      regionId: state.settings.defaultRegionId, isPreset: false, graphicsApi: 'auto',
    };
    const saved = await upsertGame({ ...base, name, placeId });
    if (saved) { closeGameModal(); toast(`Game "${saved.name}" tersimpan.`, 'ok'); }
  });

  /* regions */
  $('regionGameSearch').addEventListener('input', () => renderRegionContext());
  $('regionGameResults').addEventListener('click', (e) => {
    const chip = e.target.closest('[data-gameid]');
    if (!chip) return;
    state.regionContextGameId = chip.dataset.gameid;
    renderRegions();
  });
  $('regionList').addEventListener('click', async (e) => {
    const row = e.target.closest('[data-region]');
    if (!row) return;
    const game = state.games.find((g) => g.id === state.regionContextGameId);
    if (!game) { await persistSettings({ defaultRegionId: row.dataset.region }); renderRegions(); return; }
    await upsertGame({ ...game, regionId: row.dataset.region });
    renderRegions();
    toast(`Region ${game.name} → ${regionOf(row.dataset.region).code}`, 'ok');
  });
  $('btnPingAll').addEventListener('click', async () => {
    const btn = $('btnPingAll');
    btn.disabled = true; btn.querySelector('span').textContent = 'Menguji…';
    try { state.regions = await invoke('ping_regions', { ids: [] }); renderRegions(); toast('Estimasi ping diperbarui.', 'ok'); }
    catch (e) { toastErr(e); }
    finally { btn.disabled = false; btn.querySelector('span').textContent = 'Tes Semua Ping'; }
  });

  /* cleaner */
  $('btnRescanCache').addEventListener('click', () => scanCache(true));
  $('btnCleanNow').addEventListener('click', cleanNow);
  $('btnPrelaunchClean').addEventListener('click', async () => {
    const btn = $('btnPrelaunchClean');
    btn.disabled = true;
    try {
      const res = await invoke('clean_prelaunch');
      toast(`Pembersihan pra-launch: ${fmtBytes(res.freedBytes)} dibersihkan`, 'ok');
      await scanCache(false);
    } catch (e) { toastErr(e); }
    finally { btn.disabled = false; }
  });

  /* settings */
  $('fontSelect').addEventListener('change', (e) => {
    persistSettings({ fontMode: 'builtin', builtinFont: e.target.value }).then(applyCurrentFont);
  });
  $('btnImportFont').addEventListener('click', () => $('fontFileInput').click());
  $('fontFileInput').addEventListener('change', (e) => { importFontFile(e.target.files[0]); e.target.value = ''; });
  $('btnResetFont').addEventListener('click', async () => {
    try {
      await invoke('delete_custom_font');
      state.customFont = null;
      await persistSettings({ fontMode: 'builtin', customFontFamily: null, customFontFile: null });
      applyCurrentFont();
      toast('Font dikembalikan ke bawaan.', 'ok');
    } catch (e) { toastErr(e); }
  });
  $('toggleMultiDefault').addEventListener('click', () => {
    const v = !state.settings.multiInstanceDefault;
    state.homeMulti = v;
    persistSettings({ multiInstanceDefault: v }).then(() => { syncSettingsUI(); renderHome(); });
  });
  $('togglePower').addEventListener('click', () => {
    persistSettings({ autoPowerPlan: !state.settings.autoPowerPlan }).then(() => syncSettingsUI());
  });
  $('fpsButtons').addEventListener('click', async (e) => {
    const btn = e.target.closest('[data-fps]');
    if (!btn) return;
    try {
      state.fpsCap = await invoke('set_fps_cap', { fps: Number(btn.dataset.fps) });
      renderFpsPanel();
      toast(`Target FPS diatur ke ${btn.dataset.fps} FPS.`, 'ok');
    } catch (err) { toastErr(err); }
  });
  $('btnResetFps').addEventListener('click', () => {
    openConfirm('Reset Target FPS?', 'Target FPS akan dikembalikan dari backup GlobalBasicSettings_13.xml yang dibuat sebelum perubahan pertama.', 'Reset', async () => {
      try {
        state.fpsCap = await invoke('reset_fps_cap');
        renderFpsPanel();
        toast('Target FPS dikembalikan dari backup.', 'ok');
      } catch (err) { toastErr(err); }
    }, true);
  });
  $('defMinus').addEventListener('click', () => persistSettings({ instanceCount: Math.max(1, state.settings.instanceCount - 1) }).then(() => { state.homeCount = state.settings.instanceCount; renderHome(); }));
  $('defPlus').addEventListener('click', () => persistSettings({ instanceCount: Math.min(8, state.settings.instanceCount + 1) }).then(() => { state.homeCount = state.settings.instanceCount; renderHome(); }));
  $('defaultProfileSelect').addEventListener('change', (e) => persistSettings({ defaultProfile: e.target.value }));
  $('defaultRegionSelect').addEventListener('change', (e) => persistSettings({ defaultRegionId: e.target.value }));
  $('settingGraphicsApi').addEventListener('change', (e) => {
    const value = normalizeGraphicsApi(e.target.value);
    const label = e.target.options[e.target.selectedIndex]?.textContent?.trim() || graphicsApiLabel(value);
    persistSettings({ graphicsApiDefault: value });
    toast(`Render API default → ${label}`, 'ok');
  });
  const btnApplyUltraLow = $('btnApplyUltraLow');
  if (btnApplyUltraLow) btnApplyUltraLow.addEventListener('click', async () => {
    await persistSettings({ defaultProfile: 'ultra-low' });
    syncSettingsUI();
    renderGpuInfo();
    toast('Profil default diset ke Ultra Low Spec.', 'ok');
  });
  $('btnDetectAgain').addEventListener('click', rescan);
  const openKind = (kind) => async () => { try { await invoke('open_path', { kind }); } catch (e) { toastErr(e); } };
  $('btnOpenRoblox').addEventListener('click', openKind('obsi'));
  $('btnCopyPaths').addEventListener('click', async () => {
    const s = state.status;
    const ownPath = s?.roblox?.ownPath || '';
    const ownInstalled = !!s?.roblox?.ownInstalled;
    const ownVersion = s?.roblox?.ownVersion || '';
    const ownExeFull = ownInstalled && ownVersion ? ownPath + '\\' + ownVersion + '\\RobloxPlayerBeta.exe' : '';
    const text = [ownPath, ownExeFull].filter(Boolean).join('\n');
    try { await navigator.clipboard.writeText(text); toast('Path disalin ke clipboard.', 'ok'); }
    catch (_) { toast('Gagal menyalin path.', 'err'); }
  });
  $('btnResetAll').addEventListener('click', () => {
    openConfirm('Reset semua pengaturan?', 'Semua game custom, profil, region, font custom, dan preferensi akan dikembalikan ke bawaan ObsiLite.', 'Reset', async () => {
      try {
        const cfg = await invoke('reset_all');
        state.games = cfg.games || []; state.settings = { ...DEFAULT_SETTINGS, ...(cfg.settings || {}) };
        state.selectedGameId = cfg.selectedGameId || state.games[0]?.id || null;
        state.detailGameId = state.selectedGameId; state.regionContextGameId = state.selectedGameId;
        state.customFont = null; state.cacheItems = []; mockCache = null;
        state.gpuInfo = null; state._gpuAutoApplied = false; renderGpuInfo();
        state.homeMulti = !!state.settings.multiInstanceDefault; state.homeCount = state.settings.instanceCount || 1;
        applyCurrentFont(); renderGames(); renderHome(); renderRegions(); syncSettingsUI();
        toast('Pengaturan direset ke bawaan.', 'ok');
      } catch (e) { toastErr(e); }
    }, true);
  });

  /* modal generic */
  $('modalClose').addEventListener('click', closeConfirm);
  $('modalCancel').addEventListener('click', closeConfirm);
  $('modalBackdrop').addEventListener('click', (e) => { if (e.target === e.currentTarget) closeConfirm(); });
  $('modalConfirm').addEventListener('click', () => { const cb = confirmCb; closeConfirm(); if (cb) cb(); });
  document.addEventListener('keydown', (e) => {
    if (e.key === 'Escape') { closeConfirm(); closeGameModal(); }
  });
}

/* ---------------- init ---------------- */
(async function init() {
  setTimeout(() => document.body.classList.remove('boot'), 650);
  fillSettingSelects();
  bindEvents();
  if (hasTauri) {
    const listening = window.__TAURI__?.event?.listen?.('launch-progress', onLaunchProgress);
    if (listening && typeof listening.catch === 'function') listening.catch(() => {});
    const sessionStarted = window.__TAURI__?.event?.listen?.('game-session-started', () => document.body.classList.add('gpu-paused'));
    if (sessionStarted && typeof sessionStarted.catch === 'function') sessionStarted.catch(() => {});
    const sessionEnded = window.__TAURI__?.event?.listen?.('game-session-ended', () => document.body.classList.remove('gpu-paused'));
    if (sessionEnded && typeof sessionEnded.catch === 'function') sessionEnded.catch(() => {});
  }
  try {
    await loadAll();
    await loadFpsCap();
    await refreshPowerStatus();
    await loadGpuInfo();
  } catch (e) {
    toastErr(e);
  }
  applyCurrentFont();
  renderHome();
  renderGames();
  renderRegions();
  syncSettingsUI();
  renderFpsPanel();
  renderInstallInfo();
  showPage('home');
  setTimeout(() => checkForUpdates(false), 2500);
})();
