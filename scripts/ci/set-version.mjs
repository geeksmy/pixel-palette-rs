#!/usr/bin/env node
// 把同一个版本号写进 Cargo.toml / tauri.conf.json / ui/package.json，
// 避免三处版本漂移（tauri 会以 tauri.conf.json 的 version 为准打产物名）。
import { readFileSync, writeFileSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = join(dirname(fileURLToPath(import.meta.url)), '..', '..');
const version = process.argv[2];

if (!version || !/^\d+\.\d+\.\d+$/.test(version)) {
  console.error(`用法: node set-version.mjs <x.y.z>（收到: ${version ?? '空'}）`);
  process.exit(1);
}

// Cargo.toml：只改 [package] 段的第一个 version 行
const cargoPath = join(root, 'Cargo.toml');
const cargo = readFileSync(cargoPath, 'utf8');
const cargoRe = /^(version\s*=\s*)"[^"]*"/m;
if (!cargoRe.test(cargo)) {
  console.error('Cargo.toml 里没找到可替换的 version 行');
  process.exit(1);
}
writeFileSync(cargoPath, cargo.replace(cargoRe, `$1"${version}"`));

// tauri.conf.json：保留原有缩进与字段顺序，只替换 version 值
const confPath = join(root, 'tauri.conf.json');
const confText = readFileSync(confPath, 'utf8');
const confRe = /("version"\s*:\s*)"[^"]*"/;
if (!confRe.test(confText)) {
  console.error('tauri.conf.json 里没找到可替换的 version 字段');
  process.exit(1);
}
writeFileSync(confPath, confText.replace(confRe, `$1"${version}"`));

// ui/package.json
const pkgPath = join(root, 'ui', 'package.json');
const pkg = JSON.parse(readFileSync(pkgPath, 'utf8'));
pkg.version = version;
writeFileSync(pkgPath, JSON.stringify(pkg, null, 2) + '\n');

console.log(`版本号已统一为 ${version}（Cargo.toml / tauri.conf.json / ui/package.json）`);
