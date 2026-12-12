import { defineConfig } from 'wxt';

// See https://wxt.dev/api/reference/wxt/interfaces/inlineconfig.html
// wxt.config.ts
export default defineConfig({
  vite: () => ({
    server: {
      cors: true,
    },
  }),
  manifestVersion: 3,
  manifest: {
    name: "LangSafe",
    permissions: ["activeTab", "scripting", "storage", "permissions", "contextMenus"],
    optional_host_permissions: ["https://*/*"],
    action: {},
    browser_specific_settings: { gecko: { id: 'git@dadencukillia.langsafe' } },
  },
  hooks: {
    "build:manifestGenerated": (_wxt, manifest) => {
      delete manifest.host_permissions;
    },
  },
});
