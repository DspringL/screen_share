// 依赖项加载单元测试 - 任务 1.1
// 测试依赖项正确加载和版本兼容性
// 相关需求：9.1-9.4

import { describe, it, expect } from 'vitest';
import fs from 'fs';
import path from 'path';

describe('依赖项加载测试', () => {
  const projectRoot = process.cwd();

  describe('前端依赖项验证', () => {
    let packageJson: Record<string, Record<string, string>>;

    beforeAll(() => {
      const packagePath = path.join(projectRoot, 'package.json');
      packageJson = JSON.parse(fs.readFileSync(packagePath, 'utf-8')) as Record<string, Record<string, string>>;
    });

    it('应该包含核心 React 依赖', () => {
      const reactDeps = ['react', 'react-dom'];
      
      reactDeps.forEach(dep => {
        expect(packageJson.dependencies[dep], `React 依赖 ${dep} 应该存在`).toBeDefined();
        expect(packageJson.dependencies[dep], `${dep} 版本应该是有效的`).toMatch(/^\^?\d+\.\d+\.\d+/);
      });
    });

    it('应该包含 Tauri 相关依赖', () => {
      const tauriDeps = ['@tauri-apps/api'];
      
      tauriDeps.forEach(dep => {
        expect(packageJson.dependencies[dep], `Tauri 依赖 ${dep} 应该存在`).toBeDefined();
        expect(packageJson.dependencies[dep], `${dep} 版本应该是 v2.x`).toMatch(/^\^?2\./);
      });
    });

    it('应该包含状态管理依赖', () => {
      const stateDeps = ['zustand'];
      
      stateDeps.forEach(dep => {
        expect(packageJson.dependencies[dep], `状态管理依赖 ${dep} 应该存在`).toBeDefined();
      });
    });

    it('应该包含开发工具依赖', () => {
      const devDeps = [
        'typescript',
        'vite',
        '@vitejs/plugin-react',
        'eslint',
        'prettier',
        'vitest',
        '@types/node',
        '@types/react',
        '@types/react-dom',
      ];
      
      devDeps.forEach(dep => {
        expect(packageJson.devDependencies[dep], `开发依赖 ${dep} 应该存在`).toBeDefined();
      });
    });

    it('应该包含样式相关依赖', () => {
      const styleDeps = ['tailwindcss', 'autoprefixer', 'postcss'];
      
      styleDeps.forEach(dep => {
        expect(packageJson.devDependencies[dep], `样式依赖 ${dep} 应该存在`).toBeDefined();
      });
    });

    it('应该有正确的 TypeScript 版本', () => {
      const tsVersion = packageJson.devDependencies.typescript;
      expect(tsVersion).toBeDefined();
      expect(tsVersion).toMatch(/^\^?5\./); // 应该是 TypeScript 5.x
    });

    it('应该有正确的 Vite 版本', () => {
      const viteVersion = packageJson.devDependencies.vite;
      expect(viteVersion).toBeDefined();
      expect(viteVersion).toMatch(/^\^?5\./); // 应该是 Vite 5.x
    });
  });

  describe('Rust 依赖项验证', () => {
    let cargoContent: string;

    beforeAll(() => {
      const cargoPath = path.join(projectRoot, 'src-tauri/Cargo.toml');
      cargoContent = fs.readFileSync(cargoPath, 'utf-8');
    });

    it('应该包含核心 Tauri 依赖', () => {
      const tauriDeps = ['tauri'];
      
      tauriDeps.forEach(dep => {
        expect(cargoContent, `Tauri 依赖 ${dep} 应该存在`).toContain(dep);
        expect(cargoContent, `${dep} 应该是 v2.x 版本`).toMatch(new RegExp(`${dep}.*=.*"2\\.`));
      });
    });

    it('应该包含异步运行时依赖', () => {
      const asyncDeps = ['tokio'];
      
      asyncDeps.forEach(dep => {
        expect(cargoContent, `异步依赖 ${dep} 应该存在`).toContain(dep);
      });
    });

    it('应该包含序列化依赖', () => {
      const serializationDeps = ['serde', 'serde_json'];
      
      serializationDeps.forEach(dep => {
        expect(cargoContent, `序列化依赖 ${dep} 应该存在`).toContain(dep);
      });
    });

    it('应该包含日志记录依赖', () => {
      const loggingDeps = ['tracing'];
      
      loggingDeps.forEach(dep => {
        expect(cargoContent, `日志依赖 ${dep} 应该存在`).toContain(dep);
      });
    });

    it('应该包含错误处理依赖', () => {
      const errorDeps = ['anyhow', 'thiserror'];
      
      errorDeps.forEach(dep => {
        expect(cargoContent, `错误处理依赖 ${dep} 应该存在`).toContain(dep);
      });
    });

    it('应该有正确的 Rust 版本配置', () => {
      expect(cargoContent).toContain('edition = "2021"');
    });

    it('应该有正确的包信息', () => {
      expect(cargoContent).toContain('name = "screenshare"');
      expect(cargoContent).toContain('version = "1.0.0"');
    });
  });

  describe('构建配置验证', () => {
    it('应该有正确的 Vite 配置', () => {
      const viteConfigPath = path.join(projectRoot, 'vite.config.ts');
      const viteConfig = fs.readFileSync(viteConfigPath, 'utf-8');
      
      expect(viteConfig).toContain('@vitejs/plugin-react');
      expect(viteConfig).toContain('defineConfig');
      expect(viteConfig).toContain('test:');
      expect(viteConfig).toContain('globals: true');
    });

    it('应该有正确的 TypeScript 配置', () => {
      const tsconfigPath = path.join(projectRoot, 'tsconfig.json');
      // tsconfig.json 可能包含注释（JSONC 格式），需要去掉注释后解析
      const raw = fs.readFileSync(tsconfigPath, 'utf-8');
      const stripped = raw.replace(/\/\/[^\n]*/g, '').replace(/\/\*[\s\S]*?\*\//g, '');
      const tsconfig = JSON.parse(stripped) as {
        compilerOptions: Record<string, unknown>;
      };
      
      expect(tsconfig.compilerOptions.target).toBeDefined();
      expect(tsconfig.compilerOptions.lib).toBeDefined();
      expect(tsconfig.compilerOptions.resolveJsonModule).toBe(true);
      expect(tsconfig.compilerOptions.isolatedModules).toBe(true);
      expect(tsconfig.compilerOptions.noEmit).toBe(true);
      expect(tsconfig.compilerOptions.jsx).toBe('react-jsx');
      expect(tsconfig.compilerOptions.strict).toBe(true);
    });

    it('应该有正确的 Tauri 配置', () => {
      const tauriConfigPath = path.join(projectRoot, 'src-tauri/tauri.conf.json');
      const tauriConfig = JSON.parse(fs.readFileSync(tauriConfigPath, 'utf-8')) as {
        productName?: string;
        version?: string;
        build: Record<string, string>;
      };
      
      // Tauri 2.0 将 productName/version 放在顶层
      expect(tauriConfig.productName).toBeDefined();
      expect(tauriConfig.version).toBeDefined();
      expect(tauriConfig.build.beforeDevCommand).toBeDefined();
      expect(tauriConfig.build.beforeBuildCommand).toBeDefined();
      expect(tauriConfig.build.devUrl).toBeDefined();
      expect(tauriConfig.build.frontendDist).toBeDefined();
    });

    it('应该有正确的 ESLint 配置', () => {
      const eslintConfigPath = path.join(projectRoot, '.eslintrc.cjs');
      const eslintConfig = fs.readFileSync(eslintConfigPath, 'utf-8');
      
      expect(eslintConfig).toContain('@typescript-eslint');
      expect(eslintConfig).toContain('react-hooks');
      expect(eslintConfig).toContain('react-refresh');
    });

    it('应该有正确的 Prettier 配置', () => {
      const prettierConfigPath = path.join(projectRoot, '.prettierrc');
      expect(fs.existsSync(prettierConfigPath)).toBe(true);
    });

    it('应该有正确的 TailwindCSS 配置', () => {
      const tailwindConfigPath = path.join(projectRoot, 'tailwind.config.js');
      const tailwindConfig = fs.readFileSync(tailwindConfigPath, 'utf-8');
      
      expect(tailwindConfig).toContain('content:');
      expect(tailwindConfig).toContain('./src/**/*.{js,ts,jsx,tsx}');
    });
  });

  describe('脚本命令验证', () => {
    let packageJson: Record<string, Record<string, string>>;

    beforeAll(() => {
      const packagePath = path.join(projectRoot, 'package.json');
      packageJson = JSON.parse(fs.readFileSync(packagePath, 'utf-8')) as Record<string, Record<string, string>>;
    });

    it('应该有开发相关脚本', () => {
      const devScripts = ['dev', 'tauri:dev'];
      
      devScripts.forEach(script => {
        expect(packageJson.scripts[script], `开发脚本 ${script} 应该存在`).toBeDefined();
      });
    });

    it('应该有构建相关脚本', () => {
      const buildScripts = ['build', 'tauri:build', 'build:all'];
      
      buildScripts.forEach(script => {
        expect(packageJson.scripts[script], `构建脚本 ${script} 应该存在`).toBeDefined();
      });
    });

    it('应该有测试相关脚本', () => {
      const testScripts = ['test', 'test:watch'];
      
      testScripts.forEach(script => {
        expect(packageJson.scripts[script], `测试脚本 ${script} 应该存在`).toBeDefined();
      });
    });

    it('应该有代码质量相关脚本', () => {
      const qualityScripts = ['lint', 'format', 'format:check'];
      
      qualityScripts.forEach(script => {
        expect(packageJson.scripts[script], `代码质量脚本 ${script} 应该存在`).toBeDefined();
      });
    });

    it('应该有多平台构建脚本', () => {
      const platformScripts = ['build:macos-intel', 'build:macos-arm', 'build:windows'];
      
      platformScripts.forEach(script => {
        expect(packageJson.scripts[script], `平台构建脚本 ${script} 应该存在`).toBeDefined();
      });
    });
  });

  describe('模块导入验证', () => {
    it('应该能够正确导入 React', async () => {
      // 这个测试验证 React 模块可以被正确导入
      const { createElement } = await import('react');
      expect(typeof createElement).toBe('function');
    });

    it('应该能够正确导入 Vitest', async () => {
      // 这个测试验证 Vitest 模块可以被正确导入
      const { describe, it, expect } = await import('vitest');
      expect(typeof describe).toBe('function');
      expect(typeof it).toBe('function');
      expect(typeof expect).toBe('function');
    });
  });

  describe('环境变量和配置验证', () => {
    it('应该有正确的项目类型配置', () => {
      const packagePath = path.join(projectRoot, 'package.json');
      const packageJson = JSON.parse(fs.readFileSync(packagePath, 'utf-8'));
      
      expect(packageJson.type).toBe('module');
    });

    it('应该有正确的项目名称和版本', () => {
      const packagePath = path.join(projectRoot, 'package.json');
      const packageJson = JSON.parse(fs.readFileSync(packagePath, 'utf-8'));
      
      expect(packageJson.name).toBe('screenshare');
      expect(packageJson.version).toBe('1.0.0');
      expect(packageJson.description).toContain('屏幕共享');
    });
  });
});