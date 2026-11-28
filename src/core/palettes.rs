// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 像素鸦 <zjwnbdbx@users.noreply.github.com>

//! 配色灵感库：内置 100+ 套经典像素画配色。
//! 静态部分与 Qt 版 `core/palettelibrary.cpp` 的条目一一对应；
//! 单色渐变 / 双色渐变由程序化生成，参数与 Qt 版一致。

use std::sync::LazyLock;
use serde::Serialize;

use super::color::Rgb;
use super::colorscheme::Swatch;

#[derive(Clone, Debug, Serialize)]
pub struct PixelPalette {
    pub id: String,
    pub name: String,
    pub name_en: String,
    pub category: String,
    pub author: String,
    pub desc: String,
    pub colors: Vec<String>,
}

pub const CATEGORIES: &[&str] = &["经典硬件", "现代像素画", "风格配色", "单色渐变", "双色渐变"];

fn p(id: &str, name: &str, name_en: &str, cat: &str, author: &str, desc: &str, colors: &[&str]) -> PixelPalette {
    PixelPalette {
        id: id.into(),
        name: name.into(),
        name_en: name_en.into(),
        category: cat.into(),
        author: author.into(),
        desc: desc.into(),
        colors: colors.iter().map(|s| s.to_string()).collect(),
    }
}

fn static_palettes() -> Vec<PixelPalette> {
    vec![
        p("gb4", "Game Boy 4 色", "Game Boy", "经典硬件", "Nintendo", "任天堂 Game Boy 的原生 4 级绿色调色板，复古感拉满。", &["#0F380F", "#306230", "#8BAC0F", "#9BBC0F"]),
        p("gbpocket", "Game Boy Pocket", "Game Boy Pocket", "经典硬件", "Nintendo", "Game Boy Pocket 的灰度调色板，4 阶中性灰。", &["#000000", "#555555", "#AAAAAA", "#FFFFFF"]),
        p("gblight", "Game Boy Light", "Game Boy Light", "经典硬件", "Nintendo", "Game Boy Light 的青蓝色 4 色，比 GB 稍冷。", &["#001F2E", "#005E6E", "#3BA6B8", "#CAFFFF"]),
        p("gbc", "Game Boy Color", "Game Boy Color", "经典硬件", "Nintendo", "GBC 时代的经典 8 色，色彩更丰富。", &["#000000", "#FFFFFF", "#FF0000", "#00FF00", "#0000FF", "#FFFF00", "#FF00FF", "#00FFFF"]),
        p("nes16", "NES 经典 16 色", "NES Classic 16", "经典硬件", "Nintendo", "NES 调色板中常用的 16 色，红黄蓝绿一应俱全。", &["#000000", "#FCFCFC", "#BCBCBC", "#7C7C7C", "#A4E4FC", "#3CBCFC", "#0078F8", "#0000FC", "#B8B8F8", "#6888FC", "#D8B8F8", "#9878F8", "#F8B8F8", "#F878F8", "#F8B8B8", "#F87858"]),
        p("snes16", "SNES 经典 16 色", "SNES Classic 16", "经典硬件", "Nintendo", "SNES 时代的经典配色，比 NES 更柔和。", &["#000000", "#FFFFFF", "#7C7C7C", "#BCBCBC", "#F8B800", "#F87800", "#D80000", "#980000", "#F8F8B8", "#F8D878", "#D8A858", "#A87838", "#F8B8F8", "#D878D8", "#9858A8", "#582858"]),
        p("sms", "Sega Master System", "Sega Master System", "经典硬件", "Sega", "Sega SMS 的 16 色，色彩更饱和。", &["#000000", "#FFFFFF", "#00A800", "#00F800", "#A80000", "#F80000", "#0000A8", "#0000F8", "#A8A800", "#F8F800", "#A800A8", "#F800F8", "#00A8A8", "#00F8F8", "#A8A8A8", "#F8F8F8"]),
        p("c64", "Commodore 64", "Commodore 64", "经典硬件", "Commodore", "C64 的 16 色，80 年代家用电脑的代表色板。", &["#000000", "#FFFFFF", "#880000", "#AAFFEE", "#CC44CC", "#00CC55", "#0000AA", "#EEEE77", "#DD8855", "#664400", "#FF7777", "#333333", "#777777", "#AAFF66", "#0088FF", "#BBBBBB"]),
        p("cga", "CGA", "CGA", "经典硬件", "IBM", "IBM CGA 的 16 色，80 年代 PC 的标配。", &["#000000", "#0000AA", "#00AA00", "#00AAAA", "#AA0000", "#AA00AA", "#AA5500", "#AAAAAA", "#555555", "#5555FF", "#55FF55", "#55FFFF", "#FF5555", "#FF55FF", "#FFFF55", "#FFFFFF"]),
        p("ega", "EGA", "EGA", "经典硬件", "IBM", "EGA 的 16 色，比 CGA 更鲜亮。", &["#000000", "#0000A8", "#00A800", "#00A8A8", "#A80000", "#A800A8", "#A85400", "#A8A8A8", "#545454", "#5454FC", "#54FC54", "#54FCFC", "#FC5454", "#FC54FC", "#FCFC54", "#FCFCFC"]),
        p("zxspectrum", "ZX Spectrum", "ZX Spectrum", "经典硬件", "Sinclair", "ZX Spectrum 的 15 色，英国 80 年代经典。", &["#000000", "#0000D7", "#D70000", "#D700D7", "#00D700", "#00D7D7", "#D7D700", "#D7D7D7", "#0000FF", "#FF0000", "#FF00FF", "#00FF00", "#00FFFF", "#FFFF00", "#FFFFFF"]),
        p("apple2", "Apple II", "Apple II", "经典硬件", "Apple", "Apple II 的 16 色，早期家用电脑风格。", &["#000000", "#FFFFFF", "#FF0000", "#00FF00", "#0000FF", "#FFFF00", "#FF00FF", "#00FFFF", "#804000", "#FF8000", "#008000", "#8080FF", "#FF8080", "#80FF80", "#808080", "#C0C0C0"]),
        p("pico8", "PICO-8", "PICO-8", "经典硬件", "Lexaloffle", "PICO-8 幻想主机的 16 色，现代像素画最常用的色板之一。", &["#000000", "#1D2B53", "#7E2553", "#008751", "#AB5236", "#5F574F", "#C2C3C7", "#FFF1E8", "#FF004D", "#FFA300", "#FFEC27", "#00E436", "#29ADFF", "#83769C", "#FF77A8", "#FFCCAA"]),
        p("tic80", "TIC-80", "TIC-80", "经典硬件", "Nesbox", "TIC-80 的 16 色，与 PICO-8 相似的幻想主机色板。", &["#000000", "#1D2B53", "#7E2553", "#008751", "#AB5236", "#5F574F", "#C2C3C7", "#FFF1E8", "#FF004D", "#FFA300", "#FFEC27", "#00E436", "#29ADFF", "#83769C", "#FF77A8", "#FFCCAA"]),
        p("virtualboy", "Virtual Boy", "Virtual Boy", "经典硬件", "Nintendo", "Virtual Boy 的经典红色 4 色，极具辨识度。", &["#000000", "#550000", "#AA0000", "#FF0000"]),
        p("msx", "MSX", "MSX", "经典硬件", "ASCII", "MSX 标准 16 色，日本 80 年代家用电脑风格。", &["#000000", "#FFFFFF", "#FF0000", "#00FF00", "#0000FF", "#FFFF00", "#FF00FF", "#00FFFF", "#808080", "#FF8000", "#80FF00", "#00FF80", "#0080FF", "#8000FF", "#FF0080", "#C0C0C0"]),
        p("tg16", "TurboGrafx-16", "TurboGrafx-16", "经典硬件", "NEC", "PCE 的 16 色，色彩浓郁。", &["#000000", "#FFFFFF", "#B80000", "#F80000", "#00B800", "#00F800", "#0000B8", "#0000F8", "#B8B800", "#F8F800", "#B800B8", "#F800F8", "#00B8B8", "#00F8F8", "#B8B8B8", "#F8F8F8"]),
        p("ngp", "Neo Geo Pocket", "Neo Geo Pocket", "经典硬件", "SNK", "NGP 的 8 色，介于 GB 和 GBC 之间。", &["#000000", "#FFFFFF", "#FF0000", "#00FF00", "#0000FF", "#FFFF00", "#FF00FF", "#00FFFF"]),
        p("gray8", "灰阶 8 阶", "Grayscale 8", "经典硬件", "Common", "8 阶中性灰，练习明暗关系和剪影时最实用。", &["#000000", "#242424", "#484848", "#6C6C6C", "#909090", "#B4B4B4", "#D8D8D8", "#FFFFFF"]),
        p("color8", "基础 8 色", "Basic 8", "经典硬件", "Common", "最基础的 8 色，红黄蓝绿青紫黑白，练习配色第一步。", &["#000000", "#FFFFFF", "#FF0000", "#00FF00", "#0000FF", "#FFFF00", "#00FFFF", "#FF00FF"]),
        p("sweetie16", "Sweetie 16", "Sweetie 16", "现代像素画", "GrafxKid", "现代像素画最经典的 16 色，冷色调为主，万能配色。", &["#1a1c2c", "#5d275d", "#b13e53", "#ef7d57", "#ffcd75", "#a7f070", "#38b764", "#257179", "#29366f", "#3b5dc9", "#41a6f6", "#73eff7", "#f4f4f4", "#94b0c2", "#566c86", "#333c57"]),
        p("endesga32", "Endesga 32", "Endesga 32", "现代像素画", "Endesga", "32 色大色板，色彩覆盖广泛，适合有细节的场景图。", &["#be4a2f", "#d77643", "#ead4aa", "#e4a672", "#b86f50", "#733e39", "#3e2731", "#a22633", "#e43b44", "#f77622", "#feae34", "#fee761", "#63c74d", "#3e8948", "#265c42", "#193c3e", "#124e89", "#0099db", "#2ce8f5", "#ffffff", "#c0cbdc", "#8b9bb4", "#5a6988", "#3a4466", "#262b44", "#181425", "#ff0044", "#68386c", "#b55088", "#f6757a", "#e8b796", "#c28569"]),
        p("apollo", "Apollo", "Apollo", "现代像素画", "AdamCYounis", "44 色，暖色调为主，适合角色和场景。", &["#172038", "#253a5e", "#3c5e8b", "#4f8fba", "#73bed3", "#a4dddb", "#19332d", "#25562e", "#468232", "#75a743", "#a8ca58", "#d0da91", "#4d2b32", "#7a4841", "#ad7757", "#c09473", "#d7b594", "#e7d5b3", "#341c27", "#602c2c", "#884b2b", "#be772b", "#de9e41", "#e8c170", "#241527", "#411d31", "#752438", "#a53030", "#cf573c", "#da863e", "#1e1d39", "#402751", "#7a367b", "#a23e8c", "#c65197", "#df84a5", "#090a14", "#10141f", "#151d28", "#202e37", "#394a50", "#577277", "#819796", "#a8b5b2"]),
        p("journey", "Journey", "Journey", "现代像素画", "PineTreePizza", "64 色大地色系，温暖沉稳，适合场景。", &["#fffff0", "#ebdfc8", "#d0bda0", "#af9a7b", "#866d5a", "#5a473c", "#2d2422", "#131010", "#FFEDD4", "#F5BC8E", "#D48350", "#A85B3D", "#753929", "#4A2118", "#F7DCA5", "#E8B77A", "#C38A4C", "#8E5E2C", "#593A18", "#33200B", "#CADA9A", "#9DBA6A", "#6E8E42", "#4A6628", "#2C4016", "#16220A", "#A0D3C5", "#6EAAA0", "#457E78", "#295550", "#153230", "#0A1A19", "#9EB7C6", "#6A8A9E", "#435F76", "#273A4D", "#141F2A", "#090D13", "#C2A8D8", "#9372B3", "#664A88", "#3F2C57", "#201629", "#0D0810", "#E0B0C0", "#B77D94", "#8C5068", "#5C2F43", "#331620", "#1A0A10", "#F0C0A0", "#D09470", "#A66A48", "#76442A", "#4A2814", "#251106", "#F0E0A0", "#D8B870", "#AC9048", "#7A622C", "#4C3C16", "#251E08", "#C0C0C0", "#808080"]),
        p("vinik24", "Vinik 24", "Vinik 24", "现代像素画", "Vinik", "24 色，明快活泼，适合角色和 UI。", &["#000000", "#6b6b6b", "#b8b8b8", "#ffffff", "#1e1d4d", "#4a3d7c", "#7d5aa8", "#b87dc4", "#7c1f3a", "#c94148", "#f76e56", "#ffaa76", "#6d4a1e", "#b87834", "#e9b45c", "#fce6a0", "#1a401a", "#3e7b3e", "#7ac74f", "#c1e88a", "#1c4254", "#3788a0", "#7dcfdb", "#c2f0e8"]),
        p("islandjoy16", "Island Joy 16", "Island Joy 16", "现代像素画", "Kerrie Lake", "16 色，柔和明亮，适合温馨小场景。", &["#ffffff", "#6df7c1", "#11adc1", "#606c81", "#393457", "#1e8875", "#5bb361", "#a1e55a", "#f7e476", "#f99252", "#cb4d68", "#6a3771", "#c92444", "#9a3a5a", "#2c1e3c", "#1a1325"]),
        p("nanner16", "Nanner 16", "Nanner 16", "现代像素画", "Nanner", "16 色，柔和暖调，带复古游戏味道。", &["#2c1f26", "#5f3e4a", "#a06a72", "#e6a08c", "#f5d9b0", "#fff5e1", "#1b2e2e", "#3e5752", "#6d8a76", "#a8b18f", "#e6c896", "#8a4a3a", "#c5654a", "#e8a06a", "#6b3f2c", "#3a2119"]),
        p("steamlords", "Steam Lords", "Steam Lords", "现代像素画", "Slynyrd", "16 色蒸汽朋克风，暗金铜锈色系。", &["#0e1319", "#1f282e", "#3b4b52", "#5f7275", "#879588", "#b0a786", "#d6bc79", "#f5d98a", "#3d1b10", "#68301a", "#a04c28", "#d4763e", "#0d1e29", "#1f3f4c", "#3c7a7a", "#6fc2b4"]),
        p("icecreamgb", "Ice Cream GB", "Ice Cream GB", "现代像素画", "Veggie Studio", "Game Boy 4 色的少女心变体，粉紫调。", &["#2e1a47", "#a05eb5", "#f0c4d8", "#fce4ec"]),
        p("zughy32", "Zughy 32", "Zughy 32", "现代像素画", "Zughy", "32 色，色彩均衡，接近 NES 但更现代。", &["#000000", "#222034", "#45283c", "#663931", "#8f563b", "#df7126", "#d9a066", "#eec39a", "#fbf236", "#99e550", "#6abe30", "#37946e", "#4b692f", "#524b24", "#323c39", "#3f3f74", "#306082", "#5b6ee1", "#639bff", "#5fcde4", "#cbdbfc", "#ffffff", "#9badb7", "#847e87", "#696a6a", "#595652", "#76428a", "#ac3232", "#d95763", "#d77bba", "#8f974a", "#8a6f30"]),
        p("na16", "NA16", "NA16", "现代像素画", "Nauris", "16 色，新艺术风格色板，优雅温和。", &["#11111a", "#2e2e44", "#454579", "#5e5ea8", "#7a77c9", "#a99bdd", "#c7b3df", "#ebdde3", "#6b2323", "#ae3b3b", "#e55e5e", "#f3a76c", "#f7d17f", "#a5d86a", "#6eaa7c", "#3a6b5e"]),
        p("lostcentury", "Lost Century", "Lost Century", "现代像素画", "Buch", "16 色，复古紫棕调，带 90 年代游戏味道。", &["#0b0a12", "#2d1e2f", "#5a3748", "#8a5459", "#b8806e", "#dbb98c", "#f0dcb0", "#fff5d6", "#1a2d34", "#2e4e54", "#4a7a7a", "#7ea89e", "#b8cbb0", "#8e3a3a", "#c45a4a", "#e88b5c"]),
        p("ammo8", "Ammo 8", "Ammo 8", "现代像素画", "RHL Pixels", "8 色极简，红黑为主，适合暗色角色。", &["#000000", "#2c1f1f", "#5a2c2c", "#8c3a2a", "#c25632", "#e88b45", "#f3c66e", "#faf0c8"]),
        p("pico8ext", "PICO-8 扩展 32 色", "PICO-8 Extended", "现代像素画", "Community", "PICO-8 官方 16 色 + 隐藏 16 色，共 32 色。", &["#000000", "#1D2B53", "#7E2553", "#008751", "#AB5236", "#5F574F", "#C2C3C7", "#FFF1E8", "#FF004D", "#FFA300", "#FFEC27", "#00E436", "#29ADFF", "#83769C", "#FF77A8", "#FFCCAA", "#291814", "#111D35", "#422136", "#125359", "#742F29", "#49333B", "#A28879", "#F3EF7D", "#BE1250", "#FF6C24", "#A8E72E", "#00B543", "#065AB5", "#754665", "#FF6E59", "#FF9D81"]),
        p("slso8", "SLSO8", "SLSO8", "现代像素画", "Slynyrd", "8 色冷暖兼备，适合小尺寸图标。", &["#0d2b45", "#203c56", "#544e68", "#8d697a", "#d08159", "#ffaa5e", "#ffd4a3", "#ffecd6"]),
        p("battery24", "Battery 24", "Battery 24", "现代像素画", "Battery Studio", "24 色，均衡克制，适合各种场景。", &["#1a1c2c", "#333c57", "#566c86", "#94b0c2", "#c2c3c7", "#f4f4f4", "#5d275d", "#b13e53", "#ef7d57", "#ffcd75", "#a7f070", "#38b764", "#257179", "#29366f", "#3b5dc9", "#41a6f6", "#73eff7", "#7e2553", "#ff004d", "#ffa300", "#ffec27", "#00e436", "#29adff", "#ff77a8"]),
        p("dracula", "Dracula", "Dracula", "现代像素画", "Zeno Rocha", "暗黑紫调 8 色，现代编辑器经典主题的像素化版本。", &["#282a36", "#44475a", "#6272a4", "#8be9fd", "#50fa7b", "#f1fa8c", "#ffb86c", "#ff79c6"]),
        p("lunar16", "Lunar 16", "Lunar 16", "现代像素画", "Community", "16 色，冷月色调，适合夜间场景。", &["#0d0c1d", "#1e1a3c", "#3a3568", "#5b5599", "#857dc2", "#b1a8e3", "#d7d3f3", "#ffffff", "#3d2b47", "#6b3e75", "#a058a0", "#d17db8", "#f5c2e0", "#2c4a5e", "#4a7c99", "#84c1c9"]),
        p("slso8cool", "SLSO8 冷色", "SLSO8 Cool", "现代像素画", "Slynyrd", "SLSO8 的冷色调变体，更适合冰雪 / 夜晚。", &["#0a1a2f", "#1e3a5c", "#3a5c8c", "#5f88bd", "#8fb4dc", "#b8d4ec", "#dbe8f5", "#f0f6fc"]),
        p("cyberpunk", "赛博朋克", "Cyberpunk", "风格配色", "Community", "霓虹紫 + 青绿 + 洋红，未来都市感。", &["#0d0221", "#0f084b", "#26408b", "#4a73c4", "#a1c9f4", "#ff4d6d", "#ff758f", "#ffb3c1", "#00f5d4", "#06ffa5", "#ffd166", "#ff9a00"]),
        p("vaporwave", "蒸汽波", "Vaporwave", "风格配色", "Community", "粉紫青的 80 年代霓虹感，复古未来风。", &["#2d1b69", "#6a2c70", "#b83b5e", "#f08a5d", "#f9ed69", "#bdd2b6", "#6db3f2", "#f6416c", "#432c7a", "#ff8fa3", "#00d9ff", "#ffb4a2"]),
        p("gothic", "暗黑 Gothic", "Dark Gothic", "风格配色", "Community", "低饱和暗色系，适合城堡、地牢、恐怖场景。", &["#0d0d0d", "#1a1a1a", "#2d2d2d", "#404040", "#595959", "#737373", "#8c8c8c", "#6b2737", "#3d1e2c", "#4a5c4a"]),
        p("forest", "森林绿", "Forest", "风格配色", "Community", "深绿到浅绿的 8 阶，适合森林、草地场景。", &["#0d2818", "#1a4d2e", "#2d5a3d", "#4a7856", "#6b9b70", "#8fbc8f", "#b8d4b8", "#e8f5e9"]),
        p("ocean", "海洋蓝", "Ocean", "风格配色", "Community", "从深海到浅滩，8 阶蓝色，适合水体。", &["#001f3f", "#003366", "#004488", "#005599", "#1e88e5", "#42a5f5", "#7ec8e3", "#cce7f5"]),
        p("lava", "熔岩红", "Lava", "风格配色", "Community", "从暗红到亮粉的 8 阶，适合火焰、岩浆。", &["#1a0000", "#4d0000", "#800000", "#b30000", "#e60000", "#ff3333", "#ff6666", "#ffcccc"]),
        p("sakura", "樱花粉", "Sakura", "风格配色", "Community", "淡粉色调 8 阶，适合日系、少女心风格。", &["#5c2a3e", "#8f4e65", "#c77d97", "#e8b4c4", "#f5d5dd", "#fae5eb", "#fff0f5", "#ffe4ec"]),
        p("desert", "沙漠黄", "Desert", "风格配色", "Community", "暖棕黄 8 阶，适合沙漠、荒野场景。", &["#3d2817", "#6b4423", "#9b6b3d", "#c89860", "#dbc495", "#ede1c1", "#f5ecd5", "#faf5e8"]),
        p("aurora", "极光紫", "Aurora", "风格配色", "Community", "梦幻紫 8 阶，适合魔法、夜晚场景。", &["#1a0b2e", "#2d1b4e", "#4a2c6d", "#6b4590", "#9370b8", "#b8a0d0", "#d5c8e8", "#f0e8f8"]),
        p("morandi", "莫兰迪", "Morandi", "风格配色", "Community", "低饱和灰调 12 色，柔和高级。", &["#b8b0a0", "#c5bdb0", "#d3cbc0", "#e0d8d0", "#a8a0a0", "#b0b8c0", "#c0c8d0", "#d0d8e0", "#a0a8b0", "#9098a0", "#b0c0b0", "#c0d0c0"]),
        p("neon", "霓虹", "Neon", "风格配色", "Community", "高饱和亮色 12 色，适合科幻、赛博场景。", &["#000000", "#ff006e", "#ff7f00", "#ffbe0b", "#8ac926", "#00f5d4", "#00bbf9", "#4361ee", "#7209b7", "#b5179e", "#f72585", "#ffffff"]),
        p("vintagewarm", "复古暖色", "Vintage Warm", "风格配色", "Community", "棕橙黄暖调 12 色，怀旧感。", &["#2b1d14", "#5c3a21", "#8f5e3a", "#c48f5a", "#dab07c", "#e8cfa0", "#f5e4c3", "#faf0dd", "#d94e37", "#f08250", "#f7b267", "#f9d77e"]),
        p("coldnight", "冷夜", "Cold Night", "风格配色", "Community", "深蓝紫 8 阶，适合夜晚、太空场景。", &["#0a0e1a", "#141a2e", "#1e2842", "#2d3a56", "#4a5a7a", "#7080a0", "#a0b0c8", "#d0dae8"]),
        p("sunset", "黄昏", "Sunset", "风格配色", "Community", "橙紫渐变 12 色，日落天空感。", &["#2b1055", "#4a2a7a", "#854798", "#b85c9e", "#dc7a9e", "#f59e9c", "#fbc18f", "#fdde9b", "#ffe8c0", "#fff4e0", "#ff6b6b", "#ffb347"]),
        p("morning", "清晨", "Morning", "风格配色", "Community", "淡蓝 + 淡黄，清晨第一缕阳光。", &["#7da7d9", "#9fc2e0", "#c4d9e8", "#e0ecf5", "#f0f6fb", "#fff5d0", "#ffecaa", "#ffd980", "#c8dc9c", "#a8c87a"]),
        p("deepsea", "深海", "Deep Sea", "风格配色", "Community", "深青 + 荧光蓝，海底世界感。", &["#0a1a2e", "#0d2b45", "#123c5e", "#1e5c7a", "#2e8b99", "#45c8b8", "#7ee8d8", "#c8f5ec", "#ff6b9d", "#ffb347"]),
        p("volcano", "火山", "Volcano", "风格配色", "Community", "深黑 + 岩浆橙，火山场景专用。", &["#0a0505", "#1f0e08", "#3d1a0e", "#6b2c17", "#a04c1e", "#d97525", "#f5a52e", "#ffd166"]),
        p("icefield", "冰原", "Ice Field", "风格配色", "Community", "淡蓝白 8 阶，冰雪场景专用。", &["#2c3e50", "#4a6a8c", "#7ea3c4", "#a8c8e0", "#cce4f0", "#e8f4fa", "#f5fbff", "#ffffff"]),
        p("moss", "苔藓", "Moss", "风格配色", "Community", "暗绿 + 黄绿，苔藓覆盖感。", &["#1a2e1a", "#2d4a2a", "#4a7a3a", "#6ba64a", "#8fc85c", "#b5e07c", "#d8ec9c", "#eef5c0", "#8a5a3a", "#a87a5c"]),
        p("ferriswheel", "游乐园", "Amusement Park", "风格配色", "Community", "高饱和撞色 12 色，游乐园风格。", &["#ff5c5c", "#ff9c3c", "#ffd93c", "#8fd93c", "#3cd9a8", "#3cb8ff", "#7c5cff", "#c85cff", "#ff5c9c", "#ffffff", "#3a3a5c", "#1a1a2e"]),
        p("inkwash", "水墨", "Ink Wash", "风格配色", "Community", "黑白灰 + 一点红，中式水墨风。", &["#0a0a0a", "#2a2a2a", "#4a4a4a", "#6a6a6a", "#8a8a8a", "#aaaaaa", "#cccccc", "#eeeeee", "#c0392b", "#e74c3c"]),
        p("fairytale", "童话", "Fairy Tale", "风格配色", "Community", "粉紫蓝绿柔和配色，童话插画风。", &["#f5e6f8", "#e0c4ec", "#c8a0dc", "#a880c8", "#8870b0", "#f8d4d4", "#f0a8a8", "#e88888", "#a8dcc8", "#78c8a8", "#58a898", "#f8f0c0"]),
        p("campus", "青春校园", "Campus", "风格配色", "Community", "清爽蓝白 + 樱粉，日系校园风。", &["#ffffff", "#f0f5fa", "#cce0f0", "#88b8dc", "#4a88c0", "#2c5c94", "#f8d4e0", "#f0a8c0", "#e880a0", "#c05880"]),
    ]
}

/// 单色渐变：V 从 30 均匀铺到 255
fn mono_ramp(hue: i32, sat: i32, steps: i32) -> Vec<String> {
    let steps = steps.max(2);
    let mut out = Vec::with_capacity(steps as usize);
    for i in 0..steps {
        let v = 30 + i * (225 / (steps - 1));
        out.push(super::color::Hsv::from_hsv(hue, sat, v.min(255)).to_rgb().hex());
    }
    out
}

/// 双色渐变：HSV 空间沿最短色相路径插值
fn dual_ramp(hue1: i32, hue2: i32, sat: i32, steps: i32, reverse_value: bool) -> Vec<String> {
    let steps = steps.max(2);
    let mut dh = hue2 - hue1;
    if dh > 180 { dh -= 360; }
    if dh < -180 { dh += 360; }
    let mut out = Vec::with_capacity(steps as usize);
    for i in 0..steps {
        let t = i as f64 / (steps - 1) as f64;
        let h = (hue1 + (dh as f64 * t) as i32 + 360) % 360;
        let v = if reverse_value {
            255 - (t * 200.0) as i32
        } else {
            40 + (t * 200.0) as i32
        };
        out.push(super::color::Hsv::from_hsv(h, sat, v.clamp(20, 255)).to_rgb().hex());
    }
    out
}

fn build_mono_gradients() -> Vec<PixelPalette> {
    let hues: [(i32, &str, &str); 8] = [
        (0, "红调渐变", "Red Ramp"),
        (30, "橙调渐变", "Orange Ramp"),
        (60, "黄调渐变", "Yellow Ramp"),
        (120, "绿调渐变", "Green Ramp"),
        (180, "青调渐变", "Cyan Ramp"),
        (210, "蓝调渐变", "Blue Ramp"),
        (270, "紫调渐变", "Purple Ramp"),
        (330, "粉调渐变", "Pink Ramp"),
    ];
    let mut out = Vec::new();
    for (hue, name, name_en) in hues {
        for steps in [4, 8, 16] {
            let desc = match steps {
                4 => "同色相 4 阶明暗，适合单色练习。",
                8 => "同色相 8 阶明暗，像素画常用。",
                _ => "同色相 16 阶，接近连续渐变。",
            };
            out.push(PixelPalette {
                id: format!("mono_{}_{}", hue, steps),
                name: format!("{} {} 阶", name, steps),
                name_en: format!("{} {}", name_en, steps),
                category: "单色渐变".into(),
                author: "Generated".into(),
                desc: desc.into(),
                colors: mono_ramp(hue, 200, steps),
            });
        }
    }
    out.push(PixelPalette {
        id: "mono_gray_4".into(),
        name: "灰阶 4 阶".into(),
        name_en: "Gray 4".into(),
        category: "单色渐变".into(),
        author: "Generated".into(),
        desc: "4 阶中性灰，最简练的明暗分层。".into(),
        colors: mono_ramp(0, 0, 4),
    });
    out.push(PixelPalette {
        id: "mono_gray_16".into(),
        name: "灰阶 16 阶".into(),
        name_en: "Gray 16".into(),
        category: "单色渐变".into(),
        author: "Generated".into(),
        desc: "16 阶中性灰，用于灰度检查。".into(),
        colors: mono_ramp(0, 0, 16),
    });
    out
}

fn build_dual_gradients() -> Vec<PixelPalette> {
    let duals: [(i32, i32, &str, &str); 16] = [
        (0, 60, "日落橙黄", "Sunset Orange-Yellow"),
        (30, 210, "沙漠天空", "Desert Sky"),
        (180, 240, "海洋到午夜", "Ocean to Midnight"),
        (60, 180, "日光到深海", "Sun to Deep Sea"),
        (120, 60, "森林到阳光", "Forest to Sun"),
        (240, 300, "午夜到紫罗兰", "Midnight to Violet"),
        (0, 300, "红到品红", "Red to Magenta"),
        (180, 60, "青到黄", "Cyan to Yellow"),
        (120, 0, "绿到红", "Green to Red"),
        (210, 30, "蓝到橙", "Blue to Orange"),
        (60, 300, "黄到紫", "Yellow to Purple"),
        (0, 180, "红到青", "Red to Cyan"),
        (270, 60, "紫到黄", "Purple to Yellow"),
        (30, 270, "橙到紫", "Orange to Purple"),
        (150, 330, "青绿到粉红", "Teal to Pink"),
        (90, 270, "黄绿到紫蓝", "Lime to Violet"),
    ];
    duals
        .iter()
        .map(|(h1, h2, name, name_en)| PixelPalette {
            id: format!("dual_{}_{}", h1, h2),
            name: name.to_string(),
            name_en: name_en.to_string(),
            category: "双色渐变".into(),
            author: "Generated".into(),
            desc: format!("色相 {}° 到 {}° 的 8 阶渐变。", h1, h2),
            colors: dual_ramp(*h1, *h2, 200, 8, false),
        })
        .collect()
}

pub static LIBRARY: LazyLock<Vec<PixelPalette>> = LazyLock::new(|| {
    let mut all = static_palettes();
    all.extend(build_mono_gradients());
    all.extend(build_dual_gradients());
    all
});

pub fn all() -> &'static [PixelPalette] {
    &LIBRARY
}

/// 按分类筛选，"全部" / 空字符串返回全部
pub fn filter(category: &str) -> Vec<PixelPalette> {
    if category.is_empty() || category == "全部" {
        return LIBRARY.clone();
    }
    LIBRARY
        .iter()
        .filter(|p| p.category == category)
        .cloned()
        .collect()
}

/// 关键词搜索（名称 / 英文名 / 描述 / 作者，忽略大小写）
pub fn search(keyword: &str) -> Vec<PixelPalette> {
    let k = keyword.trim().to_lowercase();
    if k.is_empty() {
        return LIBRARY.clone();
    }
    LIBRARY
        .iter()
        .filter(|p| {
            p.name.to_lowercase().contains(&k)
                || p.name_en.to_lowercase().contains(&k)
                || p.desc.to_lowercase().contains(&k)
                || p.author.to_lowercase().contains(&k)
        })
        .cloned()
        .collect()
}

/// 把某套配色转成色块（给前端统一渲染）
pub fn swatches(palette: &PixelPalette) -> Vec<Swatch> {
    palette
        .colors
        .iter()
        .enumerate()
        .map(|(i, hex)| Swatch {
            label: format!("{} {}", i + 1, hex),
            hex: hex.clone(),
        })
        .collect()
}

/// 用调色板生成 ASeprite 色板文本
pub fn to_hex_list(palette: &PixelPalette) -> String {
    palette.colors.join(", ")
}

/// 校验：静态条目里出现的所有色值都能解析
pub fn validate() -> Result<(), String> {
    for p in LIBRARY.iter() {
        if p.colors.is_empty() {
            return Err(format!("配色 {} 没有颜色", p.id));
        }
        for c in &p.colors {
            Rgb::from_hex(c).ok_or_else(|| format!("配色 {} 的色值 {} 无效", p.id, c))?;
        }
    }
    Ok(())
}
