/// <reference types="vite/client" />

interface ImportMetaEnv {
  readonly VITE_DEBUG_BUILD: string;
}

interface ImportMeta {
  readonly env: ImportMetaEnv;
}
