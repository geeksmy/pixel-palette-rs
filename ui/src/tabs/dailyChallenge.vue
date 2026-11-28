<script setup>
/**
 * 每日练习 —— 每天推送一张参考图，可直接跳去学习中心临摹，也可手动打卡。
 *
 * 参考图来自 learn.dailyChallenge(skill)：同一天结果稳定。
 * ref.url 是资源路径（内置图走 assets/...，用户图是绝对路径），不是 base64，
 * 所以直接用 <img :src="ref.url"> 渲染，失败时退回占位。
 */
import { ref, computed, onMounted } from 'vue'
import Page from '../components/Page.vue'
import api from '../lib/api'
import { switchTab, toast } from '../lib/state'
import { stars, today, dataUrl } from '../lib/util'

const skill = ref('') // 空字符串 = 全部技能
const refData = ref(null) // 当前参考图
const skills = ref([]) // 技能下拉
const busy = ref(false)
const imgError = ref(false)
/** 预览地址：内置图是 web 相对路径；用户图是文件系统绝对路径，要先让后端读成 base64 */
const previewUrl = ref('')

async function resolvePreview(r) {
  previewUrl.value = ''
  if (!r) return
  if (r.source === 'user') {
    try {
      const im = await api.image.loadImage(r.url)
      previewUrl.value = dataUrl(im.png)
    } catch {
      previewUrl.value = r.url // 兜底，交给 <img> 的 @error 处理
    }
  } else {
    previewUrl.value = r.url
  }
}

/* 打卡表单 */
const minutes = ref(15)
const rating = ref(3)
const saving = ref(false)

const todayKey = today() // YYYY-MM-DD
const storageKey = `pp.daily.done.${todayKey}`

/** 今天已完成打卡时记录的 ref.id（空串表示未打卡） */
const doneRefId = ref(localStorage.getItem(storageKey) || '')
/** 今天已有打卡记录（任意一张）就算完成 */
const isDone = computed(() => !!doneRefId.value)

const difficulty = computed(() => Number(refData.value?.difficulty) || 0)

const empty = computed(() => !busy.value && !refData.value)

/* ------------------------------------------------------------ 数据 */
async function loadSkills() {
  try {
    const list = await api.store.skills()
    skills.value = (list || []).map((s) => s.skill || s)
  } catch (e) {
    // 技能列表只是辅助下拉，失败不打断主流程
    console.warn('[dailyChallenge] skills', e)
  }
}

async function load() {
  busy.value = true
  imgError.value = false
  try {
    const r = await api.learn.dailyChallenge(skill.value)
    // 调试用：确认字段（id/skill/difficulty/width/height/name/url/ordinal）
    console.log('[dailyChallenge]', r)
    refData.value = r
    await resolvePreview(r)
  } catch (e) {
    refData.value = null
    toast(String(e), 3000)
  } finally {
    busy.value = false
  }
}

/** 换一张：avoid=3 表示避开最近用过的 3 张 */
async function shuffle() {
  busy.value = true
  imgError.value = false
  try {
    const r = await api.learn.refsRandom(skill.value, 3)
    if (!r) {
      toast('这个技能下还没有参考图', 2500)
      return
    }
    refData.value = r
    await resolvePreview(r)
  } catch (e) {
    toast(String(e), 3000)
  } finally {
    busy.value = false
  }
}

/* ------------------------------------------------------------ 开始练习 */
async function startPractice() {
  const r = refData.value
  if (!r) return
  // 学习中心从 sessionStorage 读取本轮参考图
  sessionStorage.setItem('pp.practice.ref', r.id)
  try {
    await api.learn.refsUse(r.id)
  } catch (e) {
    console.warn('[dailyChallenge] refsUse', e)
  }
  switchTab(60)
}

/* ------------------------------------------------------------ 打卡 */
async function checkIn() {
  const r = refData.value
  if (!r || isDone.value || saving.value) return
  saving.value = true
  try {
    await api.store.practiceAdd({
      date: todayKey,
      duration_min: Math.max(0, Math.round(Number(minutes.value) || 0)),
      width: Number(r.width) || 0,
      height: Number(r.height) || 0,
      color_count: Number(r.color_count) || 0,
      rating: Math.max(1, Math.min(5, Number(rating.value) || 3)),
      note: `每日练习：${r.name || r.id}`
    })
    doneRefId.value = r.id
    localStorage.setItem(storageKey, r.id)
    toast('已记录今天的练习 ✅', 2000)
  } catch (e) {
    toast(String(e), 3000)
  } finally {
    saving.value = false
  }
}

/** 评分用的五颗星，可点选 */
function setRating(n) {
  rating.value = n
}

onMounted(() => {
  loadSkills()
  load()
})
</script>

<template>
  <Page title="每日练习" sub="每天一张参考图，练完顺手记一笔">
    <!-- 技能筛选 -->
    <div class="card">
      <div class="row-wrap">
        <span class="muted">技能</span>
        <select v-model="skill" class="input" style="max-width: 220px" @change="load">
          <option value="">全部技能</option>
          <option v-for="s in skills" :key="s.id" :value="s.id">{{ s.name }}（{{ s.category }}）</option>
        </select>
        <span class="spacer"></span>
        <button class="btn btn-sm" :disabled="busy" @click="load">今天的</button>
        <button class="btn btn-sm" :disabled="busy" @click="shuffle">🎲 换一张</button>
      </div>
    </div>

    <div v-if="busy" class="card" style="margin-top: 14px">
      <span class="muted">加载中…</span>
    </div>

    <div v-else-if="empty" class="empty" style="margin-top: 14px">
      <div class="big">🎲</div>
      <div>这个技能暂时没有参考图，换一个技能或点「换一张」试试</div>
    </div>

    <div v-else class="grid-2" style="margin-top: 14px; align-items: start">
      <!-- 参考图 -->
      <div class="card">
        <div class="card-title">🖼 今日参考</div>
        <div class="preview checker">
          <img
            v-if="!imgError"
            :src="previewUrl"
            :alt="refData.name"
            class="pixelated"
            @error="imgError = true"
          />
          <div v-else class="img-fallback muted">
            <div style="font-size: 2em">🖼</div>
            <div>图片加载失败</div>
            <div class="mono path">{{ refData.url }}</div>
          </div>
        </div>
        <div class="row-wrap" style="margin-top: 10px">
          <span class="badge badge-accent">{{ refData.skill || '综合' }}</span>
          <span class="badge">难度 {{ difficulty }}</span>
          <span class="muted">{{ stars(difficulty) }}</span>
          <span class="spacer"></span>
          <span class="muted mono">{{ refData.width }} × {{ refData.height }}</span>
        </div>
      </div>

      <!-- 信息 + 操作 -->
      <div class="col" style="gap: 14px">
        <div class="card">
          <div class="card-title">📋 作品信息</div>
          <div class="kv"><span>名称</span><span>{{ refData.name || refData.id }}</span></div>
          <div class="kv">
            <span>来源</span>
            <span>{{ refData.source === 'built_in' ? '内置' : '我的图' }}</span>
          </div>
          <div class="kv"><span>被练过</span><span class="mono">{{ refData.useCount ?? 0 }} 次</span></div>
          <div class="kv"><span>日期</span><span class="mono">{{ todayKey }}</span></div>
        </div>

        <div class="card">
          <div class="card-title">✅ 完成打卡</div>
          <div class="row-wrap">
            <span class="muted">用时</span>
            <input v-model.number="minutes" type="number" min="0" max="600" class="input num" style="width: 84px" />
            <span class="muted">分钟</span>
          </div>
          <div class="row-wrap" style="margin-top: 10px">
            <span class="muted">自评</span>
            <button
              v-for="n in 5"
              :key="n"
              class="star"
              :class="{ on: n <= rating }"
              :title="`${n} 星`"
              @click="setRating(n)"
            >
              ★
            </button>
            <span class="muted">{{ rating }} / 5</span>
          </div>
          <div class="row-wrap" style="margin-top: 14px">
            <button class="btn btn-primary" @click="startPractice">🎓 开始练习</button>
            <button class="btn" :disabled="isDone || saving" @click="checkIn">
              {{ isDone ? '今天已完成 ✅' : saving ? '记录中…' : '已完成打卡' }}
            </button>
          </div>
          <div class="muted" style="margin-top: 8px; font-size: 0.86em">
            打卡会写入一条练习记录（今天的日期），学习中心的进度不会因打卡而改变。
          </div>
        </div>
      </div>
    </div>
  </Page>
</template>

<style scoped>
.preview {
  display: flex;
  align-items: center;
  justify-content: center;
  min-height: 260px;
  padding: 12px;
  border: 1px solid var(--preview-border);
  border-radius: var(--radius-card);
  background: var(--preview-bg);
  overflow: auto;
}
.preview img {
  max-width: 100%;
  max-height: 420px;
  image-rendering: pixelated;
}
.img-fallback {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 6px;
  text-align: center;
}
.img-fallback .path {
  font-size: 0.78em;
  word-break: break-all;
  max-width: 260px;
}
.star {
  border: none;
  background: none;
  cursor: pointer;
  font-size: 1.35em;
  line-height: 1;
  padding: 0 2px;
  color: var(--border);
}
.star.on {
  color: var(--accent);
}
</style>
