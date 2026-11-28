/**
 * 图片类 Tab 的通用逻辑：加载、保存、导出、下载结果。
 *
 * 后端所有图片命令都收发「base64 PNG」，前端只在这个文件里做转换，
 * 页面里统一用 `{ png, width, height, colors, hasAlpha }` 这个对象。
 */
import { ref, computed } from 'vue'
import api from './api'
import { pickSave, pickImage, bareB64 } from './util'
import { toast } from './state'

export function useImage(initial = null) {
  const image = ref(initial) // { png, width, height, colors, hasAlpha, name?, path? }
  const result = ref(null) // 工具处理后的结果图
  const busy = ref(false)
  const error = ref('')

  const hasImage = computed(() => !!image.value?.png)
  const src = computed(() => (image.value ? 'data:image/png;base64,' + bareB64(image.value.png) : ''))
  const outSrc = computed(() => (result.value ? 'data:image/png;base64,' + bareB64(result.value.png) : ''))

  function set(img) {
    image.value = img
    result.value = null
    error.value = ''
  }

  async function open() {
    const p = await pickImage()
    if (!p) return null
    return await loadFile(p)
  }

  async function loadFile(path) {
    busy.value = true
    error.value = ''
    try {
      const img = await api.image.loadImage(path)
      set(img)
      return img
    } catch (e) {
      error.value = String(e)
      toast('读取失败：' + e, 3000)
      return null
    } finally {
      busy.value = false
    }
  }

  /** 用后端返回的 ImagePayload（{png,width,height,colors,hasAlpha}）替换结果图 */
  function setResult(payload) {
    result.value = payload
    return payload
  }

  /** 包一层：跑一个后端命令，自动 setResult + 忙碌态 + 错误提示 */
  async function run(fn, label = '处理') {
    if (!image.value?.png) {
      toast('请先选择一张图片')
      return null
    }
    busy.value = true
    error.value = ''
    try {
      const r = await fn(bareB64(image.value.png))
      if (r && r.png) result.value = r
      return r
    } catch (e) {
      error.value = String(e)
      toast(label + '失败：' + e, 3500)
      return null
    } finally {
      busy.value = false
    }
  }

  /** 把结果图（没有结果就存原图）另存为 */
  async function saveAs(defaultName = 'pixelpalette.png') {
    const target = result.value || image.value
    if (!target?.png) {
      toast('还没有可保存的图片')
      return null
    }
    const path = await pickSave(defaultName, defaultName.split('.').pop() || 'png')
    if (!path) return null
    try {
      await api.image.exportImage(bareB64(target.png), path)
      toast('已保存到 ' + path, 2600)
      return path
    } catch (e) {
      toast('保存失败：' + e, 3500)
      return null
    }
  }

  /** 把结果图送入另一个工具（跨 Tab 联动） */
  function payload() {
    return (result.value || image.value)?.png || ''
  }

  function clear() {
    image.value = null
    result.value = null
    error.value = ''
  }

  return {
    image,
    result,
    busy,
    error,
    hasImage,
    src,
    outSrc,
    set,
    open,
    loadFile,
    setResult,
    run,
    saveAs,
    payload,
    clear
  }
}

/**
 * 通用「运行并显示结果」的异步包装，非图片页也用它统一 loading/错误。
 */
export function useAsync() {
  const busy = ref(false)
  const error = ref('')
  async function call(fn, label = '操作') {
    busy.value = true
    error.value = ''
    try {
      return await fn()
    } catch (e) {
      error.value = String(e)
      toast(label + '失败：' + e, 3500)
      return null
    } finally {
      busy.value = false
    }
  }
  return { busy, error, call }
}
