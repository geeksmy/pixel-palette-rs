/**
 * Tauri 命令封装 —— 与 Rust 侧 src/commands/*.rs 一一对应（共 166 个命令）。
 * 全部走 invoke；出错时抛出的就是后端的中文提示文案。
 */
import { invoke } from '@tauri-apps/api/core'

const call = (cmd, args) => invoke(cmd, args)

/* ---------------------------------------------------------- 应用 / 窗口 */
export const app = {
  appInfo: () => call('app_info'),
  getSettings: () => call('get_settings'),
  saveSettings: (patch) => call('save_settings', { patch }),
  setTheme: (theme) => call('set_theme', { theme }),
  setLastTab: (index) => call('set_last_tab', { index }),
  resetSettings: () => call('reset_settings'),
  windowMinimize: () => call('window_minimize'),
  windowToggleMaximize: () => call('window_toggle_maximize'),
  windowClose: () => call('window_close'),
  windowIsMaximized: () => call('window_is_maximized'),
  windowStartDrag: () => call('window_start_drag'),
  logTail: (lines) => call('log_tail', { lines }),
  logWrite: (level, category, message) => call('log_write', { level, category, message }),
  openDataDir: () => call('open_data_dir'),
  openPath: (path) => call('open_path', { path }),
  backupFiles: () => call('backup_files'),
  backupExport: (path) => call('backup_export', { path }),
  backupImport: (path) => call('backup_import', { path }),
  backupClear: () => call('backup_clear'),
  defaultExportDir: () => call('default_export_dir'),
  savePngB64: (pngB64, path) => call('save_png_b64', { pngB64, path }),
  saveTextFile: (content, path) => call('save_text_file', { content, path }),
}

/* ---------------------------------------------------------- 颜色 */
export const color = {
  colorInfo: (hex) => call('color_info', { hex }),
  colorFromHsv: (h, s, v) => call('color_from_hsv', { h, s, v }),
  colorFromRgb: (r, g, b) => call('color_from_rgb', { r, g, b }),
  harmonyRules: () => call('harmony_rules'),
  harmonyPalette: (hex, rule) => call('harmony_palette', { hex, rule }),
  shadingRamp: (hex, steps, endHex, strength) => call('shading_ramp', { hex, steps, endHex, strength }),
  valueDelta: (a, b) => call('value_delta', { a, b }),
  colorTemperature: (hex) => call('color_temperature', { hex }),
  valueReading: (hex) => call('value_reading', { hex }),
  contrastScore: (a, b) => call('contrast_score', { a, b }),
  colorRelation: (a, b) => call('color_relation', { a, b }),
  colorWheelProbe: (hex) => call('color_wheel_probe', { hex }),
  imageValueHistogram: (png) => call('image_value_histogram', { png }),
}

/* ---------------------------------------------------------- 效果 */
export const effects = {
  ditherPattern: (c1, c2, size, ratio) => call('dither_pattern', { c1, c2, size, ratio }),
  ditherPreview: (png, c1, c2, size, ratio) => call('dither_preview', { png, c1, c2, size, ratio }),
  ditherMulti: (colors, weights, size) => call('dither_multi', { colors, weights, size }),
  colorBlindTypes: () => call('color_blind_types'),
  simulateColors: (colors, kind) => call('simulate_colors', { colors, kind }),
  simulateImage: (png, kind) => call('simulate_image', { png, kind }),
  posterize: (png, levels) => call('posterize', { png, levels }),
  extractOutline: (png) => call('extract_outline', { png }),
  makeSilhouette: (png, color) => call('make_silhouette', { png, color }),
  simplifyImage: (png, targetW, targetH, colors) => call('simplify_image', { png, targetW, targetH, colors }),
  imageHistogram: (png) => call('image_histogram', { png }),
  valueReadings: (colors) => call('value_readings', { colors }),
}

/* ---------------------------------------------------------- 图像 */
export const image = {
  loadImage: (path) => call('load_image', { path }),
  loadImagePng: (png) => call('load_image_png', { png }),
  loadImages: (paths) => call('load_images', { paths }),
  saveImage: (png, path) => call('save_image', { png, path }),
  exportImage: (png, path, quality) => call('export_image', { png, path, quality }),
  gifLoad: (path) => call('gif_load', { path }),
  gifSave: (frames, delays, path, loopCount) => call('gif_save', { frames, delays, path, loopCount }),
  spriteFrames: (png, cols, rows, marginX, marginY, spacingX, spacingY) => call('sprite_frames', { png, cols, rows, marginX, marginY, spacingX, spacingY }),
  spriteDetect: (png) => call('sprite_detect', { png }),
  paletteStrip: (colors, cell) => call('palette_strip', { colors, cell }),
  concatHorizontal: (pngs, gap) => call('concat_horizontal', { pngs, gap }),
  uniquePath: (dir, stem, ext) => call('unique_path', { dir, stem, ext }),
}

/* ---------------------------------------------------------- 调色板 */
export const palette = {
  paletteCategories: () => call('palette_categories'),
  paletteAll: () => call('palette_all'),
  paletteFilter: (category, keyword) => call('palette_filter', { category, keyword }),
  paletteGet: (id) => call('palette_get', { id }),
  paletteSwatches: (id) => call('palette_swatches', { id }),
  paletteExportGpl: (name, colors, path) => call('palette_export_gpl', { name, colors, path }),
  paletteAsepriteHex: (colors) => call('palette_aseprite_hex', { colors }),
  paletteAsepriteRgb: (colors) => call('palette_aseprite_rgb', { colors }),
  paletteText: (kind, name, colors) => call('palette_text', { kind, name, colors }),
  snapshotSave: (name, colors) => call('snapshot_save', { name, colors }),
  snapshotList: () => call('snapshot_list'),
  snapshotLoad: (name) => call('snapshot_load', { name }),
  snapshotDelete: (name) => call('snapshot_delete', { name }),
  paletteHealth: (colors) => call('palette_health', { colors }),
  paletteTraps: (colors) => call('palette_traps', { colors }),
  vaultList: () => call('vault_list'),
  vaultAdd: (name, source, note, colors) => call('vault_add', { name, source, note, colors }),
  vaultRemove: (index) => call('vault_remove', { index }),
  vaultClear: () => call('vault_clear'),
  paletteSelfCheck: () => call('palette_self_check'),
}

/* ---------------------------------------------------------- 像素操作 */
export const ops = {
  quantize: (png, colors) => call('quantize', { png, colors }),
  applyPalette: (png, colors) => call('apply_palette', { png, colors }),
  extractColors: (png, max) => call('extract_colors', { png, max }),
  deconstructImage: (png, paletteColors, valueThreshold) => call('deconstruct_image', { png, paletteColors, valueThreshold }),
  compareDraw: (userPng, referencePng, colorThreshold, valueThreshold) => call('compare_draw', { userPng, referencePng, colorThreshold, valueThreshold }),
  scaleImage: (png, factor) => call('scale_image', { png, factor }),
  resizeImage: (png, width, height) => call('resize_image', { png, width, height }),
  mirrorImage: (png, axis) => call('mirror_image', { png, axis }),
  symmetryCheck: (png) => call('symmetry_check', { png }),
  generateShape: (kind, size, color, filled) => call('generate_shape', { kind, size, color, filled }),
  gridOverlay: (png, cols, rows, color, alpha) => call('grid_overlay', { png, cols, rows, color, alpha }),
  gridAnalysis: (png) => call('grid_analysis', { png }),
  heatmap: (png, gridW, gridH) => call('heatmap', { png, gridW, gridH }),
  replaceColors: (png, swaps) => call('replace_colors', { png, swaps }),
  makeBeadPattern: (png, colors, peg) => call('make_bead_pattern', { png, colors, peg }),
  eraseModes: () => call('erase_modes'),
  eraseFill: (png, maskPng, mode, solidColor) => call('erase_fill', { png, maskPng, mode, solidColor }),
  eraseMaskEmpty: (maskPng, width, height) => call('erase_mask_empty', { maskPng, width, height }),
  eraseAutoMask: (png, threshold) => call('erase_auto_mask', { png, threshold }),
}

/* ---------------------------------------------------------- 学习数据 */
export const store = {
  skills: () => call('skills'),
  skillUpdate: (skillId, accuracy) => call('skill_update', { skillId, accuracy }),
  skillSkip: (skillId) => call('skill_skip', { skillId }),
  skillReset: () => call('skill_reset'),
  difficultyGet: () => call('difficulty_get'),
  difficultySet: (level) => call('difficulty_set', { level }),
  records: () => call('records'),
  recordAdd: (record) => call('record_add', { record }),
  recordDelete: (id) => call('record_delete', { id }),
  recordsClear: () => call('records_clear'),
  learningCurve: (days) => call('learning_curve', { days }),
  practiceLog: () => call('practice_log'),
  practiceAdd: (entry) => call('practice_add', { entry }),
  practiceRemove: (date) => call('practice_remove', { date }),
  practiceClear: () => call('practice_clear'),
  pomodoros: () => call('pomodoros'),
  pomodoroAdd: (session) => call('pomodoro_add', { session }),
  pomodoroClear: () => call('pomodoro_clear'),
  pomodoroStats: (days) => call('pomodoro_stats', { days }),
  artworks: () => call('artworks'),
  artworkAdd: (a) => call('artwork_add', { a }),
  artworkDelete: (id) => call('artwork_delete', { id }),
  usageFavorites: () => call('usage_favorites'),
  usageRecent: () => call('usage_recent'),
  usageToggleFavorite: (tab) => call('usage_toggle_favorite', { tab }),
  usageRecord: (tab) => call('usage_record', { tab }),
  usageClear: () => call('usage_clear'),
  watermarkGet: () => call('watermark_get'),
  watermarkSet: (w) => call('watermark_set', { w }),
  watermarkReset: () => call('watermark_reset'),
  exportHistory: () => call('export_history'),
  exportRecord: (record) => call('export_record', { record }),
  exportClear: () => call('export_clear'),
  exportRemove: (index) => call('export_remove', { index }),
}

/* ---------------------------------------------------------- 学习中心 */
export const learn = {
  refsAll: () => call('refs_all'),
  refsBuiltin: () => call('refs_builtin'),
  refsUser: () => call('refs_user'),
  refsBySkill: (skill) => call('refs_by_skill', { skill }),
  refsRecent: (count) => call('refs_recent', { count }),
  refsRandom: (skill, avoid) => call('refs_random', { skill, avoid }),
  refsGet: (id) => call('refs_get', { id }),
  refsUse: (id) => call('refs_use', { id }),
  refsImport: (sourcePath, skill, difficulty) => call('refs_import', { sourcePath, skill, difficulty }),
  refsRemove: (id) => call('refs_remove', { id }),
  refsUserDir: () => call('refs_user_dir'),
  resourcesAll: () => call('resources_all'),
  resourcesBuiltin: () => call('resources_builtin'),
  resourcesUser: () => call('resources_user'),
  resourcesCategories: () => call('resources_categories'),
  resourcesFilter: (category, keyword) => call('resources_filter', { category, keyword }),
  resourceAdd: (name, url, category, description) => call('resource_add', { name, url, category, description }),
  resourceUpdate: (id, name, url, category, description) => call('resource_update', { id, name, url, category, description }),
  resourceRemove: (id) => call('resource_remove', { id }),
  resourceFavorite: (id) => call('resource_favorite', { id }),
  customThemes: () => call('custom_themes'),
  customThemeAdd: (theme) => call('custom_theme_add', { theme }),
  customThemeRemove: (index) => call('custom_theme_remove', { index }),
  customThemeClear: () => call('custom_theme_clear'),
  customThemeImportImage: (path) => call('custom_theme_import_image', { path }),
  customConditions: () => call('custom_conditions'),
  customConditionAdd: (c) => call('custom_condition_add', { c }),
  customConditionRemove: (index) => call('custom_condition_remove', { index }),
  customThemeExport: (path) => call('custom_theme_export', { path }),
  customThemeImport: (path) => call('custom_theme_import', { path }),
  seedEncode: (text) => call('seed_encode', { text }),
  seedDecode: (id) => call('seed_decode', { id }),
  dailyChallenge: (skill) => call('daily_challenge', { skill }),
  weeklyReview: () => call('weekly_review'),
}

export default { app, color, effects, image, palette, ops, store, learn }
