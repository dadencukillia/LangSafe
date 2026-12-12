import { STORAGE_CREDENTIALS_KEY, STORAGE_TRANSLATE_TO_KEY } from "@/utils/config";

const langsFilter = ["ru","en"];
const supportLangs = ["af","sq","am","ar","hy","az","eu","be","bn","bs","bg","ca","ceb","zh-CN","zh-TW","co","hr","cs","da","nl","en","eo","et","fi","fr","fy","gl","ka","de","el","gu","ht","ha","haw","iw","hi","hmn","hu","is","ig","id","ga","it","ja","jw","kn","kk","km","ko","ku","ky","lo","la","lv","lt","lb","mk","mg","ms","ml","mt","mi","mr","mn","my","ne","no","ny","or","ps","fa","pl","pt","pa","ro","ru","sm","gd","sr","st","sn","sd","si","sk","sl","so","es","su","sw","sv","tl","tg","ta","te","th","tr","uk","ur","uz","vi","cy","xh","yi","yo","zu"]
  .filter(lang => !langsFilter.includes(lang));

document.getElementById("credentialsForm")?.addEventListener("submit", async (e) => {
  e.preventDefault();
  let apiUrl = (document.getElementById("apiUrl") as HTMLInputElement).value ?? "";
  const apiKey = (document.getElementById("apiKey") as HTMLInputElement).value ?? "";
  let translateTo = (document.getElementById("translateTo") as HTMLSelectElement).value ?? "en";

  try {
    const url = new URL(apiUrl);
    if (url.protocol !== "https:") {
      alert("HTTPS only allowed");
      return;
    }
    apiUrl = url.toString();
  } catch {
    alert("Invalid URL");
    return;
  }

  const granted = await browser.permissions.request({
    origins: [ apiUrl ]
  });
  if (!granted) {
    alert("Permission denied");
    return;
  }

  await storage.setItem(STORAGE_CREDENTIALS_KEY, [ apiUrl, apiKey ]);
  await storage.setItem(STORAGE_TRANSLATE_TO_KEY, translateTo);
  alert("Saved");
  console.log("saved");
});

document.addEventListener("DOMContentLoaded", async () => {
  let apiUrlInput = document.getElementById("apiUrl") as HTMLInputElement;
  let translateToSelect = document.getElementById("translateTo") as HTMLSelectElement;

  const [apiUrl, _] = (await storage.getItem<[string, string]>(STORAGE_CREDENTIALS_KEY)) ?? ["", ""];
  const translateTo = (await storage.getItem<string>(STORAGE_TRANSLATE_TO_KEY)) ?? "en";
  apiUrlInput.value = apiUrl;

  for (const lang of supportLangs) {
    const option = document.createElement("option");
    option.innerText = lang;
    option.value = lang;
    option.selected = translateTo == lang;
    translateToSelect.appendChild(option);
  }

  console.log("loaded");
});
