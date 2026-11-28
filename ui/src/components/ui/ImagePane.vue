<script setup>
/**
 * 图片预览面板：原图 / 结果图并排，带尺寸与色数标注、棋盘透明底、点击放大。
 * 有 `before` 无 `after` 时只显示一张。
 */
import { computed, ref } from 'vue'
import { dataUrl } from '../../lib/util'

const props = defineProps({
  before: { type: String, default: '' },
  after: { type: String, default: '' },
  beforeLabel: { type: String, default: '原图' },
  afterLabel: { type: String, default: '结果' },
  beforeMeta: { type: String, default: '' },
  afterMeta: { type: String, default: '' },
  maxHeight: { type: Number, default: 320 },
  zoom: { type: Number, default: 0 } // 0 = 自适应（contain）
})

const big = ref('')

const bSrc = computed(() => dataUrl(props.before))
const aSrc = computed(() => dataUrl(props.after))

const style = computed(() =>
  props.zoom > 0
    ? { height: props.maxHeight + 'px' }
    : { maxHeight: props.maxHeight + 'px' }
)
</script>

<template>
  <div class="pane" :class="{ dual: !!after }">
    <div v-if="before" class="pane-item">
      <div class="pane-label">
        <span>{{ beforeLabel }}</span>
        <span v-if="beforeMeta" class="muted">{{ beforeMeta }}</span>
      </div>
      <div class="pane-box checker" :style="style" @click="big = bSrc">
        <img :src="bSrc" class="pixelated" :style="zoom > 0 ? { transform: `scale(${zoom})` } : {}" alt="" />
      </div>
    </div>
    <div v-if="after" class="pane-item">
      <div class="pane-label">
        <span>{{ afterLabel }}</span>
        <span v-if="afterMeta" class="muted">{{ afterMeta }}</span>
      </div>
      <div class="pane-box checker" :style="style" @click="big = aSrc">
        <img :src="aSrc" class="pixelated" :style="zoom > 0 ? { transform: `scale(${zoom})` } : {}" alt="" />
      </div>
    </div>

    <div v-if="big" class="lightbox" @click="big = ''">
      <img :src="big" class="pixelated" alt="" />
    </div>
  </div>
</template>

<style scoped>
.pane {
  display: grid;
  grid-template-columns: 1fr;
  gap: 12px;
}
.pane.dual {
  grid-template-columns: 1fr 1fr;
}
.pane-item {
  min-width: 0;
}
.pane-label {
  display: flex;
  justify-content: space-between;
  gap: 8px;
  font-size: 11.5px;
  color: var(--text-2);
  margin-bottom: 4px;
}
.pane-box {
  display: flex;
  align-items: center;
  justify-content: center;
  border: 1px solid var(--preview-border);
  border-radius: var(--radius-input);
  background: var(--preview-bg);
  overflow: hidden;
  cursor: zoom-in;
  padding: 8px;
}
.pane-box img {
  max-width: 100%;
  max-height: 100%;
  object-fit: contain;
  display: block;
}
.lightbox {
  position: fixed;
  inset: 0;
  background: rgba(0, 0, 0, 0.78);
  display: flex;
  align-items: center;
  justify-content: center;
  z-index: 9999;
  cursor: zoom-out;
  padding: 40px;
}
.lightbox img {
  max-width: 92vw;
  max-height: 88vh;
  object-fit: contain;
}
</style>
