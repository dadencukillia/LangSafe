import { getLangSafeState } from "@/utils/initContent";

export default defineContentScript({
  matches: ['<all_urls>'],
  registration: "runtime",
  cssInjectionMode: "ui",
  async main(ctx) {
    if (getLangSafeState() === undefined) {
      setLangSafeState(true);
      initContent(ctx);
    }
  },
});
