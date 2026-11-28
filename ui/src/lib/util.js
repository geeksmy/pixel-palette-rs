/**
 * 通用小工具：base64 → data URL、文件对话框、格式化、颜色小函数。
 * 前端所有页面共用，避免每个 Tab 重复写一遍。
 */

/** 后端返回的 base64 PNG → 可直接给 <img src> 的 data URL */
export function dataUrl(b64) {
  if (!b64) return ''
  if (b64.startsWith('data:')) return b64
  return 'data:image/png;base64,' + b64
}

/** 从 data URL / base64 里剥出裸 base64（后端 decode 两样都收，这里只做统一） */
export function bareB64(v) {
  if (!v) return ''
  const s = String(v)
  const i = s.indexOf(',')
  return s.startsWith('data:') && i >= 0 ? s.slice(i + 1) : s
}

export const IMAGE_EXTS = ['png', 'jpg', 'jpeg', 'bmp', 'webp', 'gif']

/** 打开一张图片，返回绝对路径或 null */
export async function pickImage(title = '选择图片') {
  const { open } = await import('@tauri-apps/plugin-dialog')
  const p = await open({
    multiple: false,
    title,
    filters: [{ name: '图片', extensions: IMAGE_EXTS }]
  })
  return p || null
}

/** 打开多张图片 */
export async function pickImages(title = '选择图片') {
  const { open } = await import('@tauri-apps/plugin-dialog')
  const p = await open({
    multiple: true,
    title,
    filters: [{ name: '图片', extensions: IMAGE_EXTS }]
  })
  if (!p) return []
  return Array.isArray(p) ? p : [p]
}

/** 保存对话框，返回路径或 null */
export async function pickSave(defaultName, ext = 'png', label = '文件') {
  const { save } = await import('@tauri-apps/plugin-dialog')
  return (
    (await save({
      defaultPath: defaultName,
      filters: [{ name: label, extensions: [ext] }]
    })) || null
  )
}

/** 打开任意文件 */
export async function pickFile(exts = [], title = '选择文件') {
  const { open } = await import('@tauri-apps/plugin-dialog')
  const p = await open({
    multiple: false,
    title,
    filters: exts.length ? [{ name: '文件', extensions: exts }] : undefined
  })
  return p || null
}

export function fmtBytes(n) {
  if (!n) return '0 B'
  if (n < 1024) return n + ' B'
  if (n < 1024 * 1024) return (n / 1024).toFixed(1) + ' KB'
  return (n / 1024 / 1024).toFixed(2) + ' MB'
}

/** 0.8712 → "87.1%" */
export function pct(v, digits = 1) {
  const n = Number(v) || 0
  return (n * 100).toFixed(digits) + '%'
}

/** "2026-11-28T10:00:00" → "2026-11-28 10:00" */
export function dt(iso) {
  if (!iso) return '—'
  const s = String(iso).replace('T', ' ')
  return s.length >= 16 ? s.slice(0, 16) : s
}

export function today(offsetDays = 0) {
  const d = new Date()
  d.setDate(d.getDate() + offsetDays)
  const p = (n) => String(n).padStart(2, '0')
  return `${d.getFullYear()}-${p(d.getMonth() + 1)}-${p(d.getDate())}`
}

export function nowIso() {
  return new Date().toISOString()
}

export function uid() {
  return Date.now().toString(36) + Math.random().toString(36).slice(2, 8)
}

/** 星星字符串 */
export function stars(n) {
  const k = Math.max(1, Math.min(5, Math.round(Number(n) || 1)))
  return '★'.repeat(k) + '☆'.repeat(5 - k)
}

/** 复制文本到剪贴板 */
export async function copyText(text) {
  try {
    await navigator.clipboard.writeText(text)
    return true
  } catch {
    return false
  }
}

/** hex → "255, 140, 0" */
export function hexToRgbText(hex) {
  const h = String(hex || '').replace('#', '')
  if (h.length !== 6) return ''
  return [0, 2, 4].map((i) => parseInt(h.slice(i, i + 2), 16)).join(', ')
}

/** 由 hex 算一个对比色（用于文字压在色块上） */
export function inkOn(hex) {
  const h = String(hex || '').replace('#', '')
  if (h.length !== 6) return '#fff'
  const r = parseInt(h.slice(0, 2), 16)
  const g = parseInt(h.slice(2, 4), 16)
  const b = parseInt(h.slice(4, 6), 16)
  return 0.299 * r + 0.587 * g + 0.114 * b > 150 ? '#222' : '#fff'
}

/** HSV(0..360, 0..100, 0..100) → #RRGGBB（纯前端用，不往返后端） */
export function hsvToHex(h, s, v) {
  const S = s / 100
  const V = v / 100
  const C = V * S
  const X = C * (1 - Math.abs(((h / 60) % 2) - 1))
  const m = V - C
  let r = 0
  let g = 0
  let b = 0
  if (h < 60) [r, g, b] = [C, X, 0]
  else if (h < 120) [r, g, b] = [X, C, 0]
  else if (h < 180) [r, g, b] = [0, C, X]
  else if (h < 240) [r, g, b] = [0, X, C]
  else if (h < 300) [r, g, b] = [X, 0, C]
  else [r, g, b] = [C, 0, X]
  const to = (n) =>
    Math.round((n + m) * 255)
      .toString(16)
      .padStart(2, '0')
      .toUpperCase()
  return '#' + to(r) + to(g) + to(b)
}

/** #RRGGBB → [h(0..360), s(0..100), v(0..100)] */
export function hexToHsv(hex) {
  const h0 = String(hex || '').replace('#', '')
  if (h0.length !== 6) return [0, 0, 0]
  const r = parseInt(h0.slice(0, 2), 16) / 255
  const g = parseInt(h0.slice(2, 4), 16) / 255
  const b = parseInt(h0.slice(4, 6), 16) / 255
  const max = Math.max(r, g, b)
  const min = Math.min(r, g, b)
  const d = max - min
  let h = 0
  if (d !== 0) {
    if (max === r) h = ((g - b) / d) % 6
    else if (max === g) h = (b - r) / d + 2
    else h = (r - g) / d + 4
    h *= 60
    if (h < 0) h += 360
  }
  return [Math.round(h), Math.round(max === 0 ? 0 : (d / max) * 100), Math.round(max * 100)]
}

/** 数组分块，视图里按行渲染 */
export function chunk(arr, size) {
  const out = []
  for (let i = 0; i < arr.length; i += size) out.push(arr.slice(i, i + size))
  return out
}
