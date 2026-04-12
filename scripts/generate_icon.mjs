// 图标生成脚本
// 从 icon.svg 生成 Tauri macOS/Windows 所需的所有图标格式
// 不生成 android/ios（当前不支持移动端）

import sharp from 'sharp';
import { readFileSync, writeFileSync, rmSync, existsSync } from 'fs';
import { join, dirname } from 'path';
import { fileURLToPath } from 'url';
import { execSync } from 'child_process';

const __dirname = dirname(fileURLToPath(import.meta.url));
const iconsDir = join(__dirname, '../src-tauri/icons');
const svgPath = join(iconsDir, 'icon.svg');
const svgBuf = readFileSync(svgPath);

// 生成 PNG 的辅助函数
async function genPng(size, filename) {
  await sharp(svgBuf).resize(size, size).png().toFile(join(iconsDir, filename));
  console.log(`✅ ${filename} (${size}x${size})`);
}

// 1. 标准 PNG 尺寸
await genPng(512, 'icon.png');
await genPng(32,  '32x32.png');
await genPng(64,  '64x64.png');
await genPng(128, '128x128.png');
await genPng(256, '128x128@2x.png');

// 2. Windows Square 图标（UWP/Store 规范）
await genPng(30,  'Square30x30Logo.png');
await genPng(44,  'Square44x44Logo.png');
await genPng(71,  'Square71x71Logo.png');
await genPng(89,  'Square89x89Logo.png');
await genPng(107, 'Square107x107Logo.png');
await genPng(142, 'Square142x142Logo.png');
await genPng(150, 'Square150x150Logo.png');
await genPng(284, 'Square284x284Logo.png');
await genPng(310, 'Square310x310Logo.png');
await genPng(50,  'StoreLogo.png');

// 3. icon.ico（Windows 多尺寸合并）
// 生成各尺寸临时 PNG 再合并
const icoSizes = [16, 24, 32, 48, 64, 128, 256];
const tmpFiles = [];
for (const s of icoSizes) {
  const tmp = join(iconsDir, `_tmp_${s}.png`);
  await sharp(svgBuf).resize(s, s).png().toFile(tmp);
  tmpFiles.push(tmp);
}
// 用 sips（macOS 内置）或 ImageMagick 合并 ico
try {
  // 优先用 ImageMagick convert
  const args = tmpFiles.join(' ');
  execSync(`convert ${args} ${join(iconsDir, 'icon.ico')}`, { stdio: 'pipe' });
  console.log('✅ icon.ico (via ImageMagick)');
} catch {
  // 降级：直接用 256px PNG 重命名为 ico（不是真正的多尺寸 ico，但 Tauri 可接受）
  await sharp(svgBuf).resize(256, 256).png().toFile(join(iconsDir, 'icon.ico'));
  console.log('✅ icon.ico (单尺寸降级，建议安装 ImageMagick 生成标准 ico)');
}
// 清理临时文件
tmpFiles.forEach(f => { try { rmSync(f); } catch {} });

// 4. icon.icns（macOS）
// 用 iconutil（macOS 内置）生成
const icnsDir = join(iconsDir, '_iconset.iconset');
try {
  execSync(`mkdir -p "${icnsDir}"`);
  const icnsSizes = [
    [16, 'icon_16x16.png'],
    [32, 'icon_16x16@2x.png'],
    [32, 'icon_32x32.png'],
    [64, 'icon_32x32@2x.png'],
    [128, 'icon_128x128.png'],
    [256, 'icon_128x128@2x.png'],
    [256, 'icon_256x256.png'],
    [512, 'icon_256x256@2x.png'],
    [512, 'icon_512x512.png'],
    [1024, 'icon_512x512@2x.png'],
  ];
  for (const [s, name] of icnsSizes) {
    await sharp(svgBuf).resize(s, s).png().toFile(join(icnsDir, name));
  }
  execSync(`iconutil -c icns "${icnsDir}" -o "${join(iconsDir, 'icon.icns')}"`, { stdio: 'pipe' });
  console.log('✅ icon.icns (via iconutil)');
} catch (e) {
  console.warn('⚠️  icon.icns 生成失败（需要 macOS iconutil）:', e.message);
}
// 清理 iconset 目录
try { rmSync(icnsDir, { recursive: true }); } catch {}

// 5. 删除 android / ios 目录（不支持移动端）
for (const dir of ['android', 'ios']) {
  const p = join(iconsDir, dir);
  if (existsSync(p)) {
    rmSync(p, { recursive: true });
    console.log(`🗑  已删除 icons/${dir}/`);
  }
}

console.log('\n🎉 所有图标生成完成！');
