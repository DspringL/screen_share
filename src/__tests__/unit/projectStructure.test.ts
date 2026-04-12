// 项目初始化单元测试 - 任务 1.1
// 测试项目结构完整性和依赖项正确加载
// 相关需求：9.1-9.4

import { describe, it, expect } from 'vitest';
import fs from 'fs';
import path from 'path';

describe('项目初始化单元测试', () => {
  const projectRoot = process.cwd();

  describe('项目结构完整性测试', () => {
    it('应该包含所有必需的前端目录', () => {
      const requiredFrontendDirs = [
        'src',
        'src/components',
        'src/components/agent',
        'src/components/controller',
        'src/pages',
        'src/types',
        'src/utils',
        'src/__tests__',
        'src/__tests__/unit',
        'src/__tests__/integration',
      ];

      requiredFrontendDirs.forEach(dir => {
        const dirPath = path.join(projectRoot, dir);
        expect(fs.existsSync(dirPath), `前端目录 ${dir} 应该存在`).toBe(true);
        expect(fs.statSync(dirPath).isDirectory(), `${dir} 应该是一个目录`).toBe(true);
      });
    });

    it('应该包含所有必需的后端目录', () => {
      const requiredBackendDirs = [
        'src-tauri',
        'src-tauri/src',
        'src-tauri/src/agent',
        'src-tauri/src/capture',
        'src-tauri/src/codec',
        'src-tauri/src/controller',
        'src-tauri/src/network',
        'src-tauri/src/config',
        'src-tauri/src/error',
        'src-tauri/src/session',
        'src-tauri/src/commands',
      ];

      requiredBackendDirs.forEach(dir => {
        const dirPath = path.join(projectRoot, dir);
        expect(fs.existsSync(dirPath), `后端目录 ${dir} 应该存在`).toBe(true);
        expect(fs.statSync(dirPath).isDirectory(), `${dir} 应该是一个目录`).toBe(true);
      });
    });

    it('应该包含所有必需的配置文件', () => {
      const requiredConfigFiles = [
        'package.json',
        'tsconfig.json',
        'vite.config.ts',
        'tailwind.config.js',
        '.eslintrc.cjs',
        '.prettierrc',
        'src-tauri/Cargo.toml',
        'src-tauri/tauri.conf.json',
      ];

      requiredConfigFiles.forEach(file => {
        const filePath = path.join(projectRoot, file);
        expect(fs.existsSync(filePath), `配置文件 ${file} 应该存在`).toBe(true);
        expect(fs.statSync(filePath).isFile(), `${file} 应该是一个文件`).toBe(true);
      });
    });

    it('应该包含所有必需的核心文件', () => {
      const requiredCoreFiles = [
        'src/main.tsx',
        'src/App.tsx',
        'src/index.css',
        'src/vite-env.d.ts',
        'src-tauri/src/main.rs',
        'src-tauri/src/lib.rs',
        'src-tauri/src/cli.rs',
        'src-tauri/src/commands.rs',
        'src-tauri/src/error.rs',
        'src-tauri/src/logging.rs',
      ];

      requiredCoreFiles.forEach(file => {
        const filePath = path.join(projectRoot, file);
        expect(fs.existsSync(filePath), `核心文件 ${file} 应该存在`).toBe(true);
        expect(fs.statSync(filePath).isFile(), `${file} 应该是一个文件`).toBe(true);
      });
    });

    it('应该有正确的 TypeScript 配置', () => {
      const tsconfigPath = path.join(projectRoot, 'tsconfig.json');
      // tsconfig.json 可能包含注释（JSONC 格式），需要去掉注释后解析
      const raw = fs.readFileSync(tsconfigPath, 'utf-8');
      const stripped = raw.replace(/\/\/[^\n]*/g, '').replace(/\/\*[\s\S]*?\*\//g, '');
      const tsconfig = JSON.parse(stripped) as { compilerOptions: Record<string, unknown> };
      
      expect(tsconfig.compilerOptions).toBeDefined();
      expect(tsconfig.compilerOptions.target).toBeDefined();
      expect(tsconfig.compilerOptions.strict).toBe(true);
    });

    it('应该有正确的 Tauri 配置', () => {
      const tauriConfigPath = path.join(projectRoot, 'src-tauri/tauri.conf.json');
      const tauriConfig = JSON.parse(fs.readFileSync(tauriConfigPath, 'utf-8')) as {
        productName?: string;
        identifier?: string;
        version?: string;
        build: Record<string, string>;
        bundle: Record<string, unknown>;
        app: Record<string, unknown>;
      };
      
      // Tauri 2.0 将 productName/identifier/version 放在顶层
      expect(tauriConfig.productName).toBeDefined();
      expect(tauriConfig.identifier).toBeDefined();
      expect(tauriConfig.build).toBeDefined();
      expect(tauriConfig.app).toBeDefined();
      expect(tauriConfig.bundle).toBeDefined();
    });
  });

  describe('依赖项正确加载测试', () => {
    it('应该包含所有必需的前端依赖', () => {
      const packagePath = path.join(projectRoot, 'package.json');
      const packageJson = JSON.parse(fs.readFileSync(packagePath, 'utf-8'));
      
      const requiredDeps = [
        'react',
        'react-dom',
        '@tauri-apps/api',
        'zustand',
      ];

      const allDeps = {
        ...packageJson.dependencies,
        ...packageJson.devDependencies,
      };

      requiredDeps.forEach(dep => {
        expect(allDeps[dep], `前端依赖 ${dep} 应该存在`).toBeDefined();
      });
    });

    it('应该包含所有必需的开发依赖', () => {
      const packagePath = path.join(projectRoot, 'package.json');
      const packageJson = JSON.parse(fs.readFileSync(packagePath, 'utf-8'));
      
      const requiredDevDeps = [
        'typescript',
        'vite',
        '@vitejs/plugin-react',
        'tailwindcss',
        'eslint',
        'prettier',
        'vitest',
        '@types/node',
      ];

      const devDeps = packageJson.devDependencies || {};

      requiredDevDeps.forEach(dep => {
        expect(devDeps[dep], `开发依赖 ${dep} 应该存在`).toBeDefined();
      });
    });

    it('应该包含所有必需的 Rust 依赖', () => {
      const cargoPath = path.join(projectRoot, 'src-tauri/Cargo.toml');
      const cargoContent = fs.readFileSync(cargoPath, 'utf-8');
      
      const requiredRustDeps = [
        'tauri',
        'tokio',
        'serde',
        'serde_json',
        'tracing',
        'anyhow',
        'thiserror',
      ];

      requiredRustDeps.forEach(dep => {
        expect(cargoContent, `Rust 依赖 ${dep} 应该存在`).toContain(dep);
      });
    });

    it('应该有正确的构建脚本', () => {
      const packagePath = path.join(projectRoot, 'package.json');
      const packageJson = JSON.parse(fs.readFileSync(packagePath, 'utf-8'));
      
      expect(packageJson.scripts).toBeDefined();
      expect(packageJson.scripts.dev).toBeDefined();
      expect(packageJson.scripts.build).toBeDefined();
      expect(packageJson.scripts.tauri).toBeDefined();
      expect(packageJson.scripts['tauri:dev']).toBeDefined();
      expect(packageJson.scripts['tauri:build']).toBeDefined();
      expect(packageJson.scripts.test).toBeDefined();
    });

    it('应该有正确的测试配置', () => {
      const viteConfigPath = path.join(projectRoot, 'vite.config.ts');
      const viteConfigContent = fs.readFileSync(viteConfigPath, 'utf-8');
      
      expect(viteConfigContent).toContain('test:');
      expect(viteConfigContent).toContain('globals: true');
      expect(viteConfigContent).toContain('environment:');
    });
  });

  describe('模块结构测试', () => {
    it('应该有正确的组件导出', () => {
      const agentIndexPath = path.join(projectRoot, 'src/components/agent/index.ts');
      const controllerIndexPath = path.join(projectRoot, 'src/components/controller/index.ts');
      
      if (fs.existsSync(agentIndexPath)) {
        const agentIndex = fs.readFileSync(agentIndexPath, 'utf-8');
        expect(agentIndex).toContain('export');
      }
      
      if (fs.existsSync(controllerIndexPath)) {
        const controllerIndex = fs.readFileSync(controllerIndexPath, 'utf-8');
        expect(controllerIndex).toContain('export');
      }
    });

    it('应该有正确的类型定义', () => {
      const typesDir = path.join(projectRoot, 'src/types');
      if (fs.existsSync(typesDir)) {
        const typeFiles = fs.readdirSync(typesDir).filter(f => f.endsWith('.ts'));
        expect(typeFiles.length).toBeGreaterThan(0);
        
        // 检查类型文件是否包含必要的类型定义
        typeFiles.forEach(file => {
          const filePath = path.join(typesDir, file);
          const content = fs.readFileSync(filePath, 'utf-8');
          expect(content.length).toBeGreaterThan(0);
        });
      }
    });

    it('应该有正确的工具函数模块', () => {
      const utilsDir = path.join(projectRoot, 'src/utils');
      if (fs.existsSync(utilsDir)) {
        const utilFiles = fs.readdirSync(utilsDir).filter(f => f.endsWith('.ts'));
        expect(utilFiles.length).toBeGreaterThan(0);
      }
    });

    it('应该有正确的页面组件', () => {
      const pagesDir = path.join(projectRoot, 'src/pages');
      if (fs.existsSync(pagesDir)) {
        const pageFiles = fs.readdirSync(pagesDir).filter(f => f.endsWith('.tsx'));
        expect(pageFiles.length).toBeGreaterThan(0);
        
        // 检查是否包含必要的页面
        const pageNames = pageFiles.map(f => f.replace('.tsx', ''));
        expect(pageNames).toContain('AgentPage');
        expect(pageNames).toContain('ControllerPage');
      }
    });
  });

  describe('项目初始化组件设置验证', () => {
    it('应该正确设置主应用组件', () => {
      const appPath = path.join(projectRoot, 'src/App.tsx');
      if (fs.existsSync(appPath)) {
        const appContent = fs.readFileSync(appPath, 'utf-8');
        expect(appContent).toContain('function App');
        expect(appContent).toContain('export default App');
      }
    });

    it('应该正确设置主入口文件', () => {
      const mainPath = path.join(projectRoot, 'src/main.tsx');
      if (fs.existsSync(mainPath)) {
        const mainContent = fs.readFileSync(mainPath, 'utf-8');
        expect(mainContent).toContain('ReactDOM');
        expect(mainContent).toContain('App');
      }
    });

    it('应该正确设置 Rust 主入口', () => {
      const rustMainPath = path.join(projectRoot, 'src-tauri/src/main.rs');
      if (fs.existsSync(rustMainPath)) {
        const rustMainContent = fs.readFileSync(rustMainPath, 'utf-8');
        expect(rustMainContent).toContain('fn main()');
        expect(rustMainContent).toContain('tauri::Builder');
      }
    });

    it('应该正确设置 Rust 库文件', () => {
      const rustLibPath = path.join(projectRoot, 'src-tauri/src/lib.rs');
      if (fs.existsSync(rustLibPath)) {
        const rustLibContent = fs.readFileSync(rustLibPath, 'utf-8');
        expect(rustLibContent.length).toBeGreaterThan(0);
      }
    });
  });

  describe('构建系统验证', () => {
    it('应该支持多平台构建', () => {
      const packagePath = path.join(projectRoot, 'package.json');
      const packageJson = JSON.parse(fs.readFileSync(packagePath, 'utf-8'));
      
      const buildScripts = packageJson.scripts;
      expect(buildScripts['build:all']).toBeDefined();
      expect(buildScripts['build:macos-intel']).toBeDefined();
      expect(buildScripts['build:macos-arm']).toBeDefined();
      expect(buildScripts['build:windows']).toBeDefined();
    });

    it('应该有正确的 Tauri 构建目标配置', () => {
      const tauriConfigPath = path.join(projectRoot, 'src-tauri/tauri.conf.json');
      const tauriConfig = JSON.parse(fs.readFileSync(tauriConfigPath, 'utf-8'));
      
      expect(tauriConfig.bundle).toBeDefined();
      expect(tauriConfig.bundle.targets).toBeDefined();
      expect(Array.isArray(tauriConfig.bundle.targets)).toBe(true);
    });
  });
});