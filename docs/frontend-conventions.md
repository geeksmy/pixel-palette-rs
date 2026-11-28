# 前端（Vue 3 + Vite）实现约定

> 这份文档是给「写 `ui/src/tabs/*.vue` 页面」的人看的。所有页面必须遵守，
> 否则 TabHost 的懒加载、主题切换、错误提示会不一致。

## 目录

```
ui/src/
  App.vue                 外壳：标题栏 + 侧边栏 + 面包屑 + TabHost + 状态栏
  components/
    Page.vue              页面容器（标题 + 副标题 + slot）
    TitleBar.vue          自绘无边框标题栏
    SideBar.vue           分组导航（可折叠、可搜索）
    TabHost.vue           懒加载 + 冷 Tab 回收
    ui/
      ColorField.vue      v-model 的颜色输入（色块 + 取色器 + HEX）
      ImageDrop.vue       拖入/选择图片，emit('loaded', img)
      ImagePane.vue       原图/结果并排预览 + 点击放大
      Swatch.vue          单个色块
  lib/
    api.js                164 个 Tauri 命令的封装（分组：app/color/effects/image/palette/ops/store/learn）
    state.js              全局状态 state、switchTab、toast、saveSettings
    tabs.js               71 个 Tab 的注册表 TABS / HOME_SHORTCUTS / loadTab
    useImage.js           useImage() 图片页通用逻辑、useAsync() 通用异步包装
    util.js               dataUrl / pickImage / pickSave / pct / dt / hexToHsv / hsvToHex ...
  styles/
    theme.css             CSS 变量（--bg/--card/--border/--text/--accent ...）与通用布局类
    components.css        .btn/.input/.slider/.check/.segmented/.tabs/.table/.badge/.progress/.kv ...
```

## 硬性规则

1. **一个 Tab 一个文件**，文件名必须等于 `lib/tabs.js` 里的 `key`（如 `colorWheel.vue`），
   否则 `loadTab()` 找不到，页面显示「还没有实现」。
2. 页面根节点用 `<Page title="…" sub="…">`，不要把 `<div class="page">` 再写一遍。
3. 所有后端调用走 `import api from '../lib/api'`，**不要**直接 `import { invoke }`。
   命令名与参数名在 `api.js` 里已经 camelCase 化，直接照抄。
4. 后端返回的图片是**裸 base64 PNG**（不含 `data:` 前缀）。渲染用
   `dataUrl(b64)`（`lib/util.js`）或 `<ImagePane :before="b64">`；
   回传给后端时用 `bareB64(b64)` 剥掉可能存在的 `data:` 前缀。
5. 报错统一 `toast(String(e), 3000)`（`lib/state.js`），不要 `alert()`。
6. 样式只用现有 CSS 变量（`var(--card)` 等），**不要写死颜色**，否则深色主题会坏。
   允许用 `scoped` 样式补充布局，但颜色必须走变量。
7. 不要在页面里 `import` 其它 Tab 的组件。跨 Tab 数据通过 `state` 或后端命令传。
8. 每个页面都要有「没有图片/没有数据」时的空态提示，用 `.empty` 类。

## 可复用的 CSS 类（`styles/components.css`）

| 类 | 用途 |
| --- | --- |
| `.btn` `.btn-primary` `.btn-ghost` `.btn-sm` `.btn-block` `.btn-danger` | 按钮 |
| `.input` `.input-sm` `.textarea` `.num` | 输入框 |
| `.slider` | range 滑块 |
| `.check` | checkbox / radio 行 |
| `.segmented` + `button.active` | 分段选择器 |
| `.tabs` + `button.active` | 页内选项卡 |
| `.table` | 数据表格 |
| `.badge` `.badge-accent` | 徽标 |
| `.progress` + `<i style="width:…">` | 进度条 |
| `.kv` | 键值行（左灰右亮） |
| `.hsep` | 分隔线 |
| `.swatch` | 色块 |

`styles/theme.css` 里还有：`.grid-2` / `.grid-3` / `.row` / `.row-wrap` / `.col` /
`.grow` / `.spacer` / `.muted` / `.mono` / `.card` / `.card-title` / `.value-chip` /
`.checker`（透明棋盘底）/ `.pixelated`（像素画缩放）/ `.empty` / `.page-title`。

## 图片页的标准骨架

```vue
<script setup>
import Page from '../components/Page.vue'
import ImageDrop from '../components/ui/ImageDrop.vue'
import ImagePane from '../components/ui/ImagePane.vue'
import { useImage } from '../lib/useImage'
import api from '../lib/api'

const im = useImage()          // im.image / im.result / im.busy / im.src / im.outSrc

async function run() {
  await im.run((png) => api.ops.quantize(png, 16), '量化')
}
</script>

<template>
  <Page title="…" sub="…">
    <div class="grid-2">
      <div class="card">
        <ImageDrop v-if="!im.hasImage.value" @loaded="im.set" />
        <ImagePane v-else :before="im.image.value.png"
                   :before-meta="`${im.image.value.width}×${im.image.value.height}`" />
      </div>
      <div class="card">
        <!-- 参数区 -->
        <button class="btn btn-primary" :disabled="im.busy.value" @click="run">运行</button>
      </div>
    </div>
    <div v-if="im.result.value" class="card" style="margin-top:14px">
      <ImagePane :before="im.image.value.png" :after="im.result.value.png"
                 before-label="原图" after-label="结果" />
      <button class="btn" @click="im.saveAs('out.png')">保存</button>
    </div>
  </Page>
</template>
```

> 注意 `useImage()` 返回的是 `ref`，在 `<script>` 里读写要 `.value`；
> 在模板里 Vue 会自动解包，所以模板写 `im.image.value.png` 反而更好读一致 —— 两种都行，
> 但同一个文件里请保持一致（建议模板里也写 `.value`，避免和普通 ref 混淆）。

## 后端返回的数据形状（重要）

```
api.image.loadImage(path)   -> { png, width, height, colors, hasAlpha, name, path, sizeBytes }
api.ops.quantize(png,n)     -> { palette:[hex], usage:[int], png, width, height }
api.ops.extractColors(p,n)  -> [hex]
api.ops.deconstructImage(p,n,t) -> { palette:[hex], base:hex, steps:[{id,name,desc,image}] }
api.ops.compareDraw(u,r,ct,vt)  -> { total,same,extra,missing,color_off,accuracy,stars,
                                     ref_centroid:[x,y], usr_centroid:[x,y],
                                     ref_value, usr_value, suggestions:[str], diff_image }
api.ops.symmetryCheck(p)    -> { horizontal, vertical, best, note }
api.ops.gridAnalysis(p)     -> { width,height,colors,fills,suggested_scale,is_pixel_perfect,note }
api.ops.heatmap(p,gw,gh)    -> { grid_w,grid_h,cells:[f64],max,image }
api.ops.makeBeadPattern(p,n,peg) -> { cols,rows,palette:[hex],counts:[int],cells:[{x,y,color}],preview,total }
api.ops.eraseModes()        -> [{id,name,desc}]
api.effects.colorBlindTypes()-> [{id,name,desc}]
api.effects.ditherPattern(c1,c2,size,ratio) -> ImagePayload { png,width,height,colors,has_alpha }
api.color.colorInfo(hex)    -> { hex, rgb:[3], hsv:[3], hue, gray, temperature:{name,short_label,badge_text,badge_color,hint,hue,achromatic} }
api.color.harmonyRules()    -> [{id,title,note,labels:[str]}]
api.color.harmonyPalette(hex,rule) -> [{label,hex}]
api.color.shadingRamp(hex,steps,endHex,strength) -> [{label,hex,v}]
api.color.valueReading(hex) -> { hex,gray,hsv_v,level,band,advice }
api.color.contrastScore(a,b) -> { stars,delta_v,delta_h,delta_s,comment }
api.color.colorRelation(a,b) -> { delta_h,delta_s,delta_v,relation,advice }
api.color.imageValueHistogram(png) -> { buckets:[int], total, labels:[str] }
api.palette.paletteAll()    -> [{id,name,name_en,category,author,desc,colors:[hex]}]
api.palette.paletteCategories() -> [str]
api.palette.paletteHealth(colors) -> { score,grade,count,unique,duplicate_pairs:[[a,b]],
                                       muddy_colors:[hex],value_spread,hue_spread,issues:[str],tips:[str] }
api.palette.paletteTraps(colors) -> [{level,title,detail,colors:[hex]}]
api.palette.snapshotList()  -> [{name,created_at,colors:[hex]}]（snake_case）
api.store.skills()          -> [{id,name,category,level,prereq,pass_threshold,hint,  // SkillView 用
                                  progress:{...}, unlocked, is_skipped, requirement}] // #[serde(flatten)]
                                                                                    // 技能字段在顶层，没有 skill 包一层
                                                                                    // prereq 是数组 not 字符串
                                                                                    // pass_threshold 是 0~1 小数
api.store.records()         -> [DrawRecord]（字段 snake_case：accuracy, canvas_w, time, skill_id ...）
api.store.learningCurve(n)  -> { points:[{date,accuracy,count}], total, average }
api.store.pomodoroStats(n)  -> { daily_minutes, daily_pomodoros, labels, total_minutes,
                                  total_pomodoros, streak, by_task:[{name,minutes}] } // by_task 可能是数组元组
api.store.practiceLog()     -> [{date,duration_min,width,height,color_count,rating,note}]
api.store.artworks()        -> [{id,time,image_path,thumbnail_path,title,note,width,height,
                                 color_count,source,reference_id,skill_id,accuracy,stage_index}]
api.learn.refsAll()         -> [{id,path,skill,difficulty,width,height,name,source,last_used,use_count,url}]
api.learn.resourcesAll()    -> [{id,name,url,category,description,is_built_in,is_favorite,added_at}]
api.learn.customThemes()    -> [{icon,name,difficulty,image_path,icon_path,condition}]
api.learn.weeklyReview()    -> { days:[{date,count,accuracy}], totalRecords, ... }
api.learn.dailyChallenge(skill) -> 单个参考图对象或 null
```

> 不确定字段名时，可以在页面里先 `console.log(await api.xxx())` 跑一次再写渲染，
> 也可以用 `v-for` 配 `Object.entries` 兜底显示。

## 主题 / 字体

- 主题由 `document.documentElement.dataset.theme = 'light' | 'dark'` 切换，
  `state.js` 的 `applyTheme()` 已经处理好系统主题跟随。
- 字号由 `--font-size` 控制（small/medium/large → 12/13/15px），别在页面里写死 `font-size: 13px`，
  需要相对大小就用 `em` 或 `0.92em`。
