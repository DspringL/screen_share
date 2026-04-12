// 图标生成脚本
// 将 SVG 转换为 Tauri 所需的所有尺寸图标

import sharp from 'sharp';
import { writeFileSync, mkdirSync } from 'fs';
import { join, dirname } from 'path';
import { fileURLToPath } from 'url';

const __dirname = dirname(fileURLToPath(import.meta.url));
const iconsDir = join(__dirname, '../src-tauri/icons');

// 深色背景 + 孤独的红色终端光标 + 数字雨
const svg = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 512 512" width="512" height="512">
  <defs>
    <!-- 深空背景渐变 -->
    <radialGradient id="bg" cx="50%" cy="50%" r="50%">
      <stop offset="0%" stop-color="#0a0a0f"/>
      <stop offset="100%" stop-color="#000005"/>
    </radialGradient>

    <!-- 红色核心光晕 -->
    <radialGradient id="glow" cx="50%" cy="58%" r="35%">
      <stop offset="0%" stop-color="#ff2020" stop-opacity="0.25"/>
      <stop offset="100%" stop-color="#ff0000" stop-opacity="0"/>
    </radialGradient>

    <!-- 光标红色渐变 -->
    <linearGradient id="cursorGrad" x1="0%" y1="0%" x2="0%" y2="100%">
      <stop offset="0%" stop-color="#ff4444"/>
      <stop offset="100%" stop-color="#cc0000"/>
    </linearGradient>

    <!-- 数字雨文字滤镜（模糊发光） -->
    <filter id="rainGlow" x="-20%" y="-20%" width="140%" height="140%">
      <feGaussianBlur stdDeviation="1.2" result="blur"/>
      <feMerge><feMergeNode in="blur"/><feMergeNode in="SourceGraphic"/></feMerge>
    </filter>

    <!-- 光标发光滤镜 -->
    <filter id="cursorGlow" x="-60%" y="-60%" width="220%" height="220%">
      <feGaussianBlur stdDeviation="6" result="blur"/>
      <feMerge><feMergeNode in="blur"/><feMergeNode in="blur"/><feMergeNode in="SourceGraphic"/></feMerge>
    </filter>

    <!-- 圆角裁剪 -->
    <clipPath id="roundRect">
      <rect width="512" height="512" rx="96" ry="96"/>
    </clipPath>
  </defs>

  <g clip-path="url(#roundRect)">
    <!-- 背景 -->
    <rect width="512" height="512" fill="url(#bg)"/>

    <!-- 红色光晕底层 -->
    <rect width="512" height="512" fill="url(#glow)"/>

    <!-- 数字雨：暗淡的列，营造孤独感 -->
    <!-- 每列：顶部亮，向下渐暗，只有零星几列，稀疏而冷清 -->
    <g filter="url(#rainGlow)" font-family="'Courier New', monospace" font-size="13" fill="#8b0000" opacity="0.5">
      <!-- 第1列 -->
      <text x="38" y="48">1</text>
      <text x="38" y="64">0</text>
      <text x="38" y="80">1</text>
      <text x="38" y="96">1</text>
      <text x="38" y="112">0</text>
      <text x="38" y="128" opacity="0.3">0</text>
      <text x="38" y="144" opacity="0.15">1</text>

      <!-- 第2列 -->
      <text x="78" y="120">0</text>
      <text x="78" y="136">1</text>
      <text x="78" y="152">0</text>
      <text x="78" y="168" opacity="0.4">1</text>
      <text x="78" y="184" opacity="0.2">0</text>

      <!-- 第3列 -->
      <text x="118" y="60">1</text>
      <text x="118" y="76">1</text>
      <text x="118" y="92">0</text>
      <text x="118" y="108">1</text>
      <text x="118" y="124" opacity="0.35">0</text>
      <text x="118" y="140" opacity="0.15">1</text>

      <!-- 第4列（右侧） -->
      <text x="390" y="90">0</text>
      <text x="390" y="106">1</text>
      <text x="390" y="122">1</text>
      <text x="390" y="138" opacity="0.4">0</text>
      <text x="390" y="154" opacity="0.2">1</text>

      <!-- 第5列 -->
      <text x="430" y="50">1</text>
      <text x="430" y="66">0</text>
      <text x="430" y="82">0</text>
      <text x="430" y="98">1</text>
      <text x="430" y="114" opacity="0.3">1</text>

      <!-- 第6列 -->
      <text x="468" y="130">0</text>
      <text x="468" y="146">1</text>
      <text x="468" y="162" opacity="0.35">0</text>

      <!-- 底部稀疏数字 -->
      <text x="55"  y="420" opacity="0.2">1</text>
      <text x="95"  y="440" opacity="0.15">0</text>
      <text x="400" y="430" opacity="0.2">1</text>
      <text x="445" y="415" opacity="0.15">0</text>
    </g>

    <!-- 稍亮的数字雨头部（最新落下的字符） -->
    <g font-family="'Courier New', monospace" font-size="13" fill="#ff3333" opacity="0.7">
      <text x="38"  y="32">0</text>
      <text x="78"  y="104">1</text>
      <text x="118" y="44">0</text>
      <text x="390" y="74">1</text>
      <text x="430" y="34">0</text>
      <text x="468" y="114">1</text>
    </g>

    <!-- 终端屏幕框（孤独的窗口） -->
    <rect x="96" y="148" width="320" height="220" rx="8" ry="8"
          fill="none" stroke="#cc0000" stroke-width="2" opacity="0.6"/>
    <!-- 终端顶栏 -->
    <rect x="96" y="148" width="320" height="28" rx="8" ry="8"
          fill="#1a0000" opacity="0.8"/>
    <rect x="96" y="162" width="320" height="14"
          fill="#1a0000" opacity="0.8"/>
    <!-- 顶栏按钮（三个点，只有红色亮着） -->
    <circle cx="120" cy="162" r="5" fill="#cc0000" opacity="0.9"/>
    <circle cx="138" cy="162" r="5" fill="#2a0000" opacity="0.6"/>
    <circle cx="156" cy="162" r="5" fill="#2a0000" opacity="0.6"/>
    <!-- 终端内容区 -->
    <rect x="96" y="176" width="320" height="192" fill="#050005" opacity="0.85"/>

    <!-- 终端内文字：孤独的命令行 -->
    <g font-family="'Courier New', monospace" font-size="14" fill="#cc2222" opacity="0.5">
      <text x="112" y="202">$ whoami</text>
      <text x="112" y="222" fill="#660000">root</text>
      <text x="112" y="250">$ ls -la /world</text>
      <text x="112" y="270" fill="#550000">total 0</text>
      <text x="112" y="290" fill="#440000">drwx------ 1 me alone</text>
      <text x="112" y="318">$ _</text>
    </g>

    <!-- 孤独的光标（主角，居中偏下，红色发光） -->
    <g filter="url(#cursorGlow)">
      <rect x="228" y="318" width="14" height="22" rx="2"
            fill="url(#cursorGrad)" opacity="0.95"/>
    </g>
    <!-- 光标实体（叠加，更清晰） -->
    <rect x="228" y="318" width="14" height="22" rx="2"
          fill="#ff2222" opacity="0.9"/>

    <!-- 底部文字：孤独感 -->
    <text x="256" y="415"
          font-family="'Courier New', monospace"
          font-size="11"
          fill="#660000"
          opacity="0.6"
          text-anchor="middle"
          letter-spacing="3">ALONE · ONLINE</text>

    <!-- 外边框微光 -->
    <rect width="512" height="512" rx="96" ry="96"
          fill="none" stroke="#cc0000" stroke-width="1.5" opacity="0.15"/>
  </g>
</svg>`;

// 写入 SVG 源文件
writeFileSync(join(iconsDir, 'icon.svg'), svg);
console.log('✅ SVG 已生成');

// 生成各尺寸 PNG
const sizes = [
  { file: 'icon.png',       size: 512 },
  { file: '128x128.png',    size: 128 },
  { file: '128x128@2x.png', size: 256 },
  { file: '64x64.png',      size: 64  },
  { file: '32x32.png',      size: 32  },
];

for (const { file, size } of sizes) {
  await sharp(Buffer.from(svg))
    .resize(size, size)
    .png()
    .toFile(join(iconsDir, file));
  console.log(`✅ ${file} (${size}x${size})`);
}

// 生成 Android 各密度图标
const androidSizes = [
  { dir: 'mipmap-mdpi',    size: 48  },
  { dir: 'mipmap-hdpi',    size: 72  },
  { dir: 'mipmap-xhdpi',   size: 96  },
  { dir: 'mipmap-xxhdpi',  size: 144 },
  { dir: 'mipmap-xxxhdpi', size: 192 },
];

for (const { dir, size } of androidSizes) {
  const outDir = join(iconsDir, 'android', dir);
  mkdirSync(outDir, { recursive: true });
  await sharp(Buffer.from(svg))
    .resize(size, size)
    .png()
    .toFile(join(outDir, 'ic_launcher.png'));
  console.log(`✅ android/${dir}/ic_launcher.png (${size}x${size})`);
}

console.log('\n🎉 所有图标生成完成！');
