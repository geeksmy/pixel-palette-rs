<script setup>
/**
 * 📸 打卡海报 —— 把作品 + 数据排成一张可保存的海报。
 */
import { ref, computed, watch } from 'vue'
import Page from '../components/Page.vue'
import ImageDrop from '../components/ui/ImageDrop.vue'
import api from '../lib/api'
import { toast } from '../lib/state'
import { dataUrl, bareB64, pickSave } from '../lib/util'

const img = ref(null)
const title = ref('今日练习')
const note = ref('坚持第 1 天')
const showStats = ref(true)
const stats = ref({ total: 0, average: 0, streak: 0 })
const theme = ref('light') // 海报主题：light / dark
const posterEl = ref(null)

watch(img, (v) => {
  if (v) draw()
})

async function loadStats() {
  try {
    const [curve, pomo] = await Promise.all([api.store.learningCurve(30), api.store.pomodoroStats(30)])
    stats.value = {
      total: curve.total || 0,
      average: curve.average || 0,
      streak: pomo.streak || 0
    }
  } catch (e) {
    console.warn(e)
  }
}
loadStats()

/** 把整张海报画到 canvas 上（便于导出 PNG） */
async function draw() {
  const c = posterEl.value
  if (!c) return
  const W = 720
  const H = 900
  c.width = W
  c.height = H
  const ctx = c.getContext('2d')

  // 背景
  const dark = theme.value === 'dark'
  ctx.fillStyle = dark ? '#1e1e1e' : '#f8f9fa'
  ctx.fillRect(0, 0, W, H)
  // 装饰色块
  ctx.fillStyle = dark ? '#2d2d30' : '#ffffff'
  ctx.fillRect(40, 40, W - 80, H - 80)
  ctx.strokeStyle = '#ff8c00'
  ctx.lineWidth = 3
  ctx.strokeRect(40, 40, W - 80, H - 80)

  // 标题
  ctx.fillStyle = dark ? '#e0e0e0' : '#333333'
  ctx.font = 'bold 34px "PingFang SC", "Microsoft YaHei", sans-serif'
  ctx.fillText(title.value || '今日练习', 80, 118)

  // 日期
  ctx.fillStyle = dark ? '#888888' : '#999999'
  ctx.font = '17px "PingFang SC", "Microsoft YaHei", sans-serif'
  const d = new Date()
  ctx.fillText(`${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}-${String(d.getDate()).padStart(2, '0')}`, 80, 148)

  // 作品图
  if (img.value?.png) {
    const src = 'data:image/png;base64,' + bareB64(img.value.png)
    const im = await new Promise((res) => {
      const i = new Image()
      i.onload = () => res(i)
      i.onerror = () => res(null)
      i.src = src
    })
    if (im) {
      const boxW = W - 160
      const boxH = 440
      const scale = Math.min(boxW / im.width, boxH / im.height)
      const w = im.width * scale
      const h = im.height * scale
      ctx.imageSmoothingEnabled = false
      ctx.drawImage(im, 80 + (boxW - w) / 2, 180 + (boxH - h) / 2, w, h)
    }
  } else {
    ctx.strokeStyle = dark ? '#3e3e42' : '#e0e0e0'
    ctx.setLineDash([8, 8])
    ctx.strokeRect(80, 180, W - 160, 440)
    ctx.setLineDash([])
    ctx.fillStyle = dark ? '#666666' : '#bbbbbb'
    ctx.font = '20px sans-serif'
    ctx.textAlign = 'center'
    ctx.fillText('载入一张作品', W / 2, 408)
    ctx.textAlign = 'left'
  }

  // 备注
  ctx.fillStyle = dark ? '#aaaaaa' : '#555555'
  ctx.font = '19px "PingFang SC", "Microsoft YaHei", sans-serif'
  wrapText(ctx, note.value || '', 80, 668, W - 160, 28)

  // 统计
  if (showStats.value) {
    const items = [
      ['练习记录', String(stats.value.total)],
      ['平均准确率', `${Math.round((stats.value.average || 0) * 100)}%`],
      ['连续天数', String(stats.value.streak)]
    ]
    const cw = (W - 160) / 3
    items.forEach(([label, val], i) => {
      const x = 80 + cw * i
      ctx.fillStyle = '#ff8c00'
      ctx.font = 'bold 30px "PingFang SC", "Microsoft YaHei", sans-serif'
      ctx.fillText(val, x, 790)
      ctx.fillStyle = dark ? '#888888' : '#999999'
      ctx.font = '15px "PingFang SC", "Microsoft YaHei", sans-serif'
      ctx.fillText(label, x, 814)
    })
  }

  // 水印
  ctx.fillStyle = dark ? '#555555' : '#cccccc'
  ctx.font = '14px sans-serif'
  ctx.textAlign = 'right'
  ctx.fillText('PixelPalette', W - 80, H - 70)
  ctx.textAlign = 'left'
}

function wrapText(ctx, text, x, y, maxW, lineH) {
  const chars = String(text).split('')
  let line = ''
  let yy = y
  for (const ch of chars) {
    if (ctx.measureText(line + ch).width > maxW) {
      ctx.fillText(line, x, yy)
      line = ch
      yy += lineH
      if (yy > y + lineH * 3) return
    } else {
      line += ch
    }
  }
  if (line) ctx.fillText(line, x, yy)
}

watch([title, note, showStats, theme], () => draw())

async function save() {
  const c = posterEl.value
  if (!c) return
  const p = await pickSave('checkin.png', 'png', '打卡海报')
  if (!p) return
  try {
    const b64 = bareB64(c.toDataURL('image/png'))
    await api.image.exportImage(b64, p)
    toast('已保存 ' + p, 2600)
  } catch (e) {
    toast('保存失败：' + e, 3000)
  }
}
</script>

<template>
  <Page title="打卡海报" sub="把作品和练习数据排成一张可以分享的海报">
    <div class="grid-2">
      <div class="card">
        <div class="card-title">素材</div>
        <ImageDrop v-if="!img" label="拖入或点击选择作品" @loaded="(i) => (img = i)" />
        <div v-else class="row">
          <img :src="dataUrl(img.png)" class="thumb pixelated" />
          <span class="muted">{{ img.width }}×{{ img.height }}</span>
          <span class="spacer"></span>
          <button class="btn btn-sm" @click="img = null">换图</button>
        </div>

        <div class="hsep"></div>
        <label class="field">
          <span>标题</span>
          <input v-model="title" class="input" maxlength="20" />
        </label>
        <label class="field">
          <span>备注</span>
          <textarea v-model="note" class="textarea" rows="2" maxlength="60"></textarea>
        </label>
        <label class="check">
          <input v-model="showStats" type="checkbox" />
          <span>显示练习数据</span>
        </label>
        <div class="row" style="margin-top: 8px">
          <span class="muted">配色</span>
          <div class="segmented">
            <button :class="{ active: theme === 'light' }" @click="theme = 'light'">浅色</button>
            <button :class="{ active: theme === 'dark' }" @click="theme = 'dark'">深色</button>
          </div>
        </div>
        <button class="btn btn-primary btn-block" style="margin-top: 12px" @click="save">保存海报 PNG</button>
      </div>

      <div class="card">
        <div class="card-title">预览</div>
        <div class="poster-wrap">
          <canvas ref="posterEl" class="poster"></canvas>
        </div>
      </div>
    </div>
  </Page>
</template>

<style scoped>
.thumb {
  height: 64px;
  max-width: 120px;
  object-fit: contain;
  border: 1px solid var(--preview-border);
  border-radius: 6px;
  background: var(--preview-bg);
}
.poster-wrap {
  display: flex;
  justify-content: center;
  overflow: auto;
}
.poster {
  width: 100%;
  max-width: 420px;
  height: auto;
  border-radius: 8px;
  box-shadow: var(--shadow);
}
.field {
  display: flex;
  align-items: center;
  gap: 10px;
  margin-bottom: 8px;
}
.field > span {
  width: 44px;
  flex: none;
  color: var(--text-2);
  font-size: 0.9em;
}
</style>
