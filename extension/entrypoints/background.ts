export default defineBackground(() => {
  browser.runtime.onInstalled.addListener(async () => {
    await browser.contextMenus.removeAll();
    browser.contextMenus.create({
      id: CONTEXT_MENU_ID,
      title: "Open stored dictionary",
      contexts: ["action"]
    });
  });

  browser.contextMenus.onClicked.addListener((info) => {
    if (info.menuItemId === CONTEXT_MENU_ID) {
      browser.tabs.create({
        active: true,
        url: browser.runtime.getURL("/dictionary.html")
      });
    }
  });

  browser.action.onClicked.addListener(async (tab) => {
    const clientCredentials = await storage.getItem(STORAGE_CREDENTIALS_KEY);
    if (!clientCredentials) {
      await browser.tabs.create({
        active: true,
        url: browser.runtime.getURL("/options.html"),
      });
      return;
    }

    try {
      await browser.tabs.sendMessage(tab.id!, {
        target: "toggle"
      });
    } catch {
      await browser.scripting.executeScript({
        target: { tabId: tab.id! },
        files: [ "/content-scripts/content.js" ]
      });
    }
  });

  browser.runtime.onMessage.addListener(async (message, _sender) => {
    const { target } = message;
    if (target === "translate") {
      const [apiUrl, apiKey] = (await storage.getItem<[string, string]>(STORAGE_CREDENTIALS_KEY)) ?? ["", ""];
      const translateTo = (await storage.getItem<string>(STORAGE_TRANSLATE_TO_KEY)) ?? "en";

      try {
        return await sendTranslationRequest(apiUrl, apiKey, {
          translateTo,
          ...message.data
        });
      } catch(e) {
        return e;
      }
    } else if (target === "addDictionary") {
      const [apiUrl, apiKey] = (await storage.getItem<[string, string]>(STORAGE_CREDENTIALS_KEY)) ?? ["", ""];
      return await sendPutDictionaryRequest(apiUrl, apiKey, message.data);
    }
  });
});
