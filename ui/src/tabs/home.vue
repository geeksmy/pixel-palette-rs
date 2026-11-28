<script setup>
import { ref, onMounted } from 'vue'
import Page from '../components/Page.vue'
import { HOME_SHORTCUTS, TABS } from '../lib/tabs'
import { state, switchTab } from '../lib/state'
import api from '../lib/api'

const recent = ref([])
const favorites = ref([])
const skills = ref([])
const stats = ref({ total: 0, average: 0, streak: 0 })

onMounted(async () => {
  try {
    const [r, f, s, curve, pomo] = await Promise.all([
      api.store.usageRecent(),
      api.store.usageFavorites(),
      api.store.skills(),
      api.store.learningCurve(30),
      api.store.pomodoroStats(30)
    ])
    recent.value = r
      .map((id) => TABS.find((t) => t.id === id))
      .filter(Boolean)
      .slice(0, 5)
    favorites.value = f.map((id) => TABS.find((t) => t.id === id)).filter(Boolean).slice(0, 6)
    skills.value = s
    stats.value = {
      total: curve.total || 0,
      average: curve.average || 0,
      streak: pomo.streak || 0
    }
  } catch (e) {
    console.warn(e)
  }
})

const doneSkills = () => skills.value.filter((s) => s.passed).length
</script>

<template>
  <Page title="PixelPalette" sub="像素画辅助工具 · 71 个练习与工具箱">
    <div class="hero card">
      <div class="hero-main">
        <div class="hero-kicker">像素画学习工作台</div>
        <div class="hero-title">从调色、造型到动画，一步一步练</div>
        <div class="hero-sub">
          所有工具离线可用，练习记录保存在本机数据目录里。
        </div>
        <div class="row-wrap" style="margin-top: 12px">
          <button class="btn btn-primary" @click="switchTab(60)">🎓 进入学习中心</button>
          <button class="btn" @click="switchTab(1)">🎨 打开调色轮</button>
          <button class="btn" @click="switchTab(7)">🖼 参考图简化</button>
        </div>
      </div>
      <div class="hero-stats">
        <div class="hs">
          <b>{{ stats.total }}</b><span>练习记录</span>
        </div>
        <div class="hs">
          <b>{{ (stats.average * 100).toFixed(0) }}%</b><span>平均准确率</span>
        </div>
        <div class="hs">
          <b>{{ doneSkills() }}/{{ skills.length }}</b><span>技能通过</span>
        </div>
        <div class="hs">
          <b>{{ stats.streak }}</b><span>连续天数</span>
        </div>
      </div>
    </div>

    <h2 class="sec-title">快捷入口</h2>
    <div class="shortcuts">
      <button
        v-for="s in HOME_SHORTCUTS"
        :key="s.id"
        class="sc card"
        @click="switchTab(s.id)"
      >
        <span class="sc-emoji">{{ s.emoji }}</span>
        <span class="sc-name">{{ s.name }}</span>
        <span class="sc-desc">{{ s.desc }}</span>
      </button>
    </div>

    <div class="grid-2" style="margin-top: 18px">
      <div class="card">
        <div class="card-title">🕘 最近使用</div>
        <div v-if="recent.length === 0" class="muted">还没有使用记录，从左侧任选一个工具开始吧。</div>
        <div v-else class="chips">
          <button v-for="t in recent" :key="t.id" class="chip" @click="switchTab(t.id)">
            {{ t.title }}
          </button>
        </div>
      </div>
      <div class="card">
        <div class="card-title">⭐ 收藏</div>
        <div v-if="favorites.length === 0" class="muted">在功能页点右上角的 ☆ 可以收藏常用工具。</div>
        <div v-else class="chips">
          <button v-for="t in favorites" :key="t.id" class="chip" @click="switchTab(t.id)">
            {{ t.title }}
          </button>
        </div>
      </div>
    </div>
  </Page>
</template>

<style scoped>
.hero {
  display: flex;
  gap: 24px;
  align-items: center;
  background: linear-gradient(120deg, var(--card) 0%, var(--bg-alt) 100%);
  border-color: var(--border);
  padding: 20px 22px;
  margin-bottom: 20px;
}
.hero-main {
  flex: 1;
  min-width: 0;
}
.hero-kicker {
  font-size: 11.5px;
  letter-spacing: 1px;
  color: var(--accent);
  text-transform: uppercase;
}
.hero-title {
  font-size: 1.5em;
  font-weight: 700;
  margin: 4px 0 6px;
}
.hero-sub {
  color: var(--text-dim);
  font-size: 12.5px;
}
.hero-stats {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 10px 18px;
  flex: 0 0 auto;
}
.hs {
  display: flex;
  flex-direction: column;
  align-items: center;
  padding: 8px 14px;
  background: var(--card);
  border: 1px solid var(--border-soft);
  border-radius: 8px;
  min-width: 88px;
}
.hs b {
  font-size: 1.25em;
  color: var(--accent);
}
.hs span {
  font-size: 11px;
  color: var(--text-dim);
}
.sec-title {
  font-size: 1em;
  font-weight: 600;
  margin: 0 0 10px;
}
.shortcuts {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(158px, 1fr));
  gap: 12px;
}
.sc {
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  gap: 3px;
  cursor: pointer;
  text-align: left;
  padding: 12px 14px;
  transition: border-color 0.12s, transform 0.12s;
}
.sc:hover {
  border-color: var(--accent);
  transform: translateY(-1px);
}
.sc-emoji {
  font-size: 1.4em;
}
.sc-name {
  font-weight: 600;
  font-size: 13px;
  color: var(--text);
}
.sc-desc {
  font-size: 11.5px;
  color: var(--text-dim);
}
.chips {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
}
.chip {
  border: 1px solid var(--border-soft);
  background: var(--bg-alt);
  color: var(--text-2);
  border-radius: 20px;
  padding: 4px 12px;
  font-size: 12.5px;
  cursor: pointer;
}
.chip:hover {
  border-color: var(--accent);
  color: var(--accent);
  background: var(--hover-bg);
}
</style>
