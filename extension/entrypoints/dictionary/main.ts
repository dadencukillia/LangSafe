document.addEventListener("DOMContentLoaded", async () => {
  const [apiUrl, apiKey] = (await storage.getItem<[string, string]>(STORAGE_CREDENTIALS_KEY)) ?? ["", ""];
  if (!apiUrl) {
    browser.tabs.getCurrent().then(tab => {
      browser.tabs.update(tab?.id, {
        url: browser.runtime.getURL("/options.html")
      });
    });
    return;
  }

  const dictionary = await sendGetDictionaryRequest(apiUrl, apiKey);
  const main = document.getElementById("main")!;

  for (const word of dictionary) {
    const html = `
<div style="width:100%;padding:10px;display:flex;flex-direction:column;gap:5px;border:1px solid black;background-color:white;font-family:sans-serif;">
  <div style="display:flex;align-items:center;gap:10px;">
    <h3 id="word" style="padding:0;margin:0;"></h3>
    <i><small id="phonetic" style="padding:0;margin:0;"></small></i>
    <a style="margin-left:auto;font-size:0.75em;color:blue;" id="source" target="_blank">url</a>
  </div>
  <div style="display:flex;align-items:center;gap:10px;color:#333;">
    <b><small id="translatedLang"></small></b>
    <small id="translation" style="padding:0;margin:0;"></small>
  </div>
  <details>
    <summary style="cursor:pointer;"><small>AI explanation</small></summary>
    <p id="ai" style="padding:0;padding-top:5px;margin:0;"></p>
  </details>
  <details id="meanings" style="display:flex;flex-direction:column;gap:10px;">
    <summary style="cursor:pointer;"><small>Meanings</small></summary>
  </details>
  <div>
    <button style="aspect-ratio:1/1;" id="remove">-</button>
  </div>
</div>
    `;
    const element = document.createElement("div");
    element.innerHTML = html;

    (element.querySelector("#word") as HTMLHeadingElement).innerText = word.word;
    (element.querySelector("#phonetic") as HTMLHeadingElement).innerText = word.phonetic ?? "";
    (element.querySelector("#source") as HTMLAnchorElement).href = word.sourceUrl ?? "";
    (element.querySelector("#translation") as HTMLParagraphElement).innerText = word.translation;
    (element.querySelector("#translatedLang") as HTMLParagraphElement).innerText = word.translatedLang.split("-")[0]?.toUpperCase() ?? "";

    const ai = element.querySelector("#ai") as HTMLParagraphElement;
    ai.innerText = word.aiExplanation;
    if (!word.aiExplanation) ai.remove();

    const meanings = element.querySelector("#meanings") as HTMLDetailsElement;
    if (word.meanings.length == 0) meanings.remove();

    for (const meaning of word.meanings) {
      const mel = document.createElement("div");
      mel.setAttribute("style", "padding:0;padding-bottom:10px;");
      mel.innerHTML = `
<h4 id="partOfSpeech" style="margin:0;padding:0;"></h4>
      `;
      (mel.querySelector("#partOfSpeech") as HTMLParagraphElement).innerText = meaning.partOfSpeech + ":";
      if (meaning.synonyms.length > 0) {
        const h6 = document.createElement("p");
        h6.setAttribute("style", "padding:0;margin:0;font-size:0.6em;")
        h6.innerText += meaning.synonyms.join(", ");
        h6.innerHTML = "<i>synonyms</i>: " + h6.innerHTML;
        mel.appendChild(h6);
      }

      if (meaning.antonyms.length > 0) {
        const h6 = document.createElement("p");
        h6.setAttribute("style", "padding:0;margin:0;font-size:0.6em;")
        h6.innerText += meaning.synonyms.join(", ");
        h6.innerHTML = "<i>synonyms</i>: " + h6.innerHTML;
        mel.appendChild(h6);
      }

      mel.innerHTML += `<div style="height:5px;"></div>`;

      for (const definition of meaning.definitions) {
        const h4 = document.createElement("h5");
        h4.setAttribute("style", "padding:0;margin:0;margin-top:10px;")
        h4.innerText = definition.definition;
        mel.appendChild(h4);

        if (definition.example) {
          const h6 = document.createElement("p");
          h6.setAttribute("style", "padding:0;margin:0;font-size:0.6em;")
          h6.innerText = definition.example;
          mel.appendChild(h6);
        }

        if (definition.synonyms.length > 0) {
          const h6 = document.createElement("p");
          h6.setAttribute("style", "padding:0;margin:0;font-size:0.6em;")
          h6.innerText += definition.synonyms.join(", ");
          h6.innerHTML = "<i>synonyms</i>: " + h6.innerHTML;
          mel.appendChild(h6);
        }

        if (definition.antonyms.length > 0) {
          const h6 = document.createElement("p");
          h6.setAttribute("style", "padding:0;margin:0;font-size:0.6em;")
          h6.innerText += definition.synonyms.join(", ");
          h6.innerHTML = "<i>synonyms</i>: " + h6.innerHTML;
          mel.appendChild(h6);
        }
      }

      meanings.appendChild(mel);
    }

    const removeButton = element.querySelector("#remove") as HTMLButtonElement;
    removeButton.addEventListener("click", async () => {
      removeButton.disabled = true;

      try {
        const result = await sendDeleteDictionaryWordRequest(apiUrl, apiKey, word.word);
        if (result) element.remove();
        else removeButton.disabled = false;
      } catch(e) {
        alert(e);
        removeButton.disabled = false;
      }
    });

    main.appendChild(element);
  }
});
