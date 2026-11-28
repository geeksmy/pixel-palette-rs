<script setup>
/**
 * 学习资源 —— 收藏的外部教程/素材/工具/社区链接。
 * 分类筛选 + 卡片网格 + 收藏星标 + 系统浏览器打开 + 用户资源增删。
 */
import { ref, computed, onMounted } from 'vue'
import Page from '../components/Page.vue'
import api from '../lib/api'
import { toast } from '../lib/state'
import { dt } from '../lib/util'

const list = ref([])
const cats = ref([])
const loading = ref(true)
const cat = ref('')
const keyword = ref('')

/* 新增表单 */
const adding = ref(false)
const form = ref({ name: '', url: '', category: '教程', description: '' })

const filtered = computed(() =>
  list.value.filter((r) => {
    if (cat.value && r.category !== cat.value) return false
    const k = keyword.value.trim().toLowerCase()
    if (!k) return true
    return (
      (r.name || '').toLowerCase().includes(k) ||
      (r.url || '').toLowerCase().includes(k) ||
      (r.description || '').toLowerCase().includes(k)
    )
  })
)

const favorites = computed(() => filtered.value.filter((r) => r.is_favorite))

async function load() {
  loading.value = true
  try {
    const [all, cs] = await Promise.all([
      api.learn.resourcesAll(),
      api.learn.resourcesCategories().catch(() => [])
    ])
    list.value = all || []
    cats.value = cs && cs.length ? cs : [...new Set(list.value.map((r) => r.category).filter(Boolean))]
  } catch (e) {
    toast('读取资源失败：' + e, 3000)
  } finally {
    loading.value = false
  }
}

/** 打开链接：优先走后端 open_path（Tauri 环境更稳），失败退回 window.open */
async function open(url) {
  if (!url) {
    toast('这条资源没有链接')
    return
  }
  try {
    await api.app.openPath(url)
  } catch (e) {
    try {
      window.open(url, '_blank', 'noopener')
    } catch {
      toast('打开失败：' + e, 3000)
    }
  }
}

async function toggleFav(r) {
  try {
    const fav = await api.learn.resourceFavorite(r.id)
    r.is_favorite = typeof fav === 'boolean' ? fav : !r.is_favorite
    toast(r.is_favorite ? '已收藏' : '已取消收藏')
  } catch (e) {
    toast('操作失败：' + e, 3000)
  }
}

async function addResource() {
  const f = form.value
  if (!f.name.trim() || !f.url.trim()) {
    toast('名称和 URL 都要填')
    return
  }
  try {
    await api.learn.resourceAdd(f.name.trim(), f.url.trim(), f.category || '其他', f.description.trim())
    toast('已添加')
    form.value = { name: '', url: '', category: '教程', description: '' }
    adding.value = false
    await load()
  } catch (e) {
    toast('添加失败：' + e, 3000)
  }
}

async function remove(r) {
  if (r.is_built_in) {
    toast('内置资源不能删除')
    return
  }
  if (!window.confirm(`确定删除「${r.name}」？`)) return
  try {
    await api.learn.resourceRemove(r.id)
    list.value = list.value.filter((x) => x.id !== r.id)
    toast('已删除')
  } catch (e) {
    toast('删除失败：' + e, 3000)
  }
}

onMounted(load)
</script>

<template>
  <Page title="学习资源" sub="收集像素画教程、素材与工具，收藏常用的那几个">
    <div class="card">
      <div class="row-wrap">
        <div class="segmented">
          <button :class="{ active: cat === '' }" @click="cat = ''">全部</button>
          <button v-for="c in cats" :key="c" :class="{ active: cat === c }" @click="cat = c">{{ c }}</button>
        </div>
        <input v-model="keyword" class="input input-sm" style="width: 180px" placeholder="搜索名称 / 描述" />
        <span class="spacer"></span>
        <button class="btn btn-primary btn-sm" @click="adding = !adding">
          {{ adding ? '收起' : '＋ 添加资源' }}
        </button>
      </div>

      <!-- 添加表单 -->
      <div v-if="adding" class="add-form">
        <div class="row-wrap">
          <input v-model="form.name" class="input input-sm" style="width: 170px" placeholder="名称" />
          <input v-model="form.url" class="input input-sm grow" placeholder="https://…" />
          <input v-model="form.category" class="input input-sm" style="width: 110px" placeholder="分类" />
        </div>
        <textarea v-model="form.description" class="textarea" rows="2" placeholder="一句话描述（可选）"></textarea>
        <div class="row" style="justify-content: flex-end">
          <button class="btn btn-primary btn-sm" @click="addResource">保存</button>
        </div>
      </div>
    </div>

    <div v-if="loading" class="muted" style="margin-top: 14px">读取中…</div>
    <div v-else-if="!filtered.length" class="empty" style="margin-top: 14px">
      <span class="big">🔗</span>
      <span>没有匹配的资源，换个分类或关键词试试。</span>
    </div>

    <template v-else>
      <div v-if="favorites.length" class="muted tiny" style="margin: 12px 0 4px">
        ⭐ 收藏 {{ favorites.length }} 条
      </div>

      <div class="res-grid">
        <div v-for="r in filtered" :key="r.id" class="res" :class="{ fav: r.is_favorite }">
          <div class="res-head">
            <span class="res-name" :title="r.name">{{ r.name }}</span>
            <button class="star" :title="r.is_favorite ? '取消收藏' : '收藏'" @click="toggleFav(r)">
              {{ r.is_favorite ? '★' : '☆' }}
            </button>
          </div>
          <div class="row" style="gap: 5px; margin-top: 5px">
            <span class="badge badge-accent">{{ r.category || '其他' }}</span>
            <span v-if="r.is_built_in" class="badge">内置</span>
          </div>
          <p class="res-desc">{{ r.description || '（暂无描述）' }}</p>
          <div class="res-url mono" :title="r.url">{{ r.url }}</div>
          <div class="row" style="margin-top: auto; padding-top: 8px; gap: 6px">
            <span class="muted tiny grow">{{ dt(r.added_at) }}</span>
            <button class="btn btn-sm" @click="open(r.url)">打开</button>
            <button v-if="!r.is_built_in" class="btn btn-sm btn-danger" @click="remove(r)">删除</button>
          </div>
        </div>
      </div>
    </template>
  </Page>
</template>

<style scoped>
.tiny {
  font-size: 0.85em;
}
.add-form {
  margin-top: 10px;
  padding-top: 10px;
  border-top: 1px dashed var(--border-soft);
  display: flex;
  flex-direction: column;
  gap: 8px;
}
.add-form .textarea {
  width: 100%;
  resize: vertical;
}
.res-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(258px, 1fr));
  gap: 10px;
  margin-top: 8px;
}
.res {
  display: flex;
  flex-direction: column;
  border: 1px solid var(--border-soft);
  border-radius: var(--radius-card);
  background: var(--card);
  padding: 10px 12px;
  min-height: 158px;
  transition: border-color 0.12s, transform 0.12s;
}
.res:hover {
  border-color: var(--accent);
  transform: translateY(-1px);
}
.res.fav {
  border-color: hsl(42 85% 55%);
}
.res-head {
  display: flex;
  align-items: center;
  gap: 6px;
}
.res-name {
  font-weight: 600;
  flex: 1;
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.star {
  border: none;
  background: transparent;
  cursor: pointer;
  color: hsl(42 90% 50%);
  font-size: 1.05em;
  line-height: 1;
  padding: 0 2px;
}
.res-desc {
  margin: 6px 0 0;
  color: var(--text-2);
  font-size: 0.9em;
  line-height: 1.5;
  display: -webkit-box;
  -webkit-line-clamp: 3;
  -webkit-box-orient: vertical;
  overflow: hidden;
}
.res-url {
  margin-top: 6px;
  font-size: 0.8em;
  color: var(--text-dim);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
</style>
