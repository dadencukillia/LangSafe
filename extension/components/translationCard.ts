import type { TranslationResult } from "@/utils/api";

export function showTranslationCard(translationResult: TranslationResult, parent: HTMLElement) {
  const html = `
<div style="position:fixed;left:10px;top:10px;padding:10px;display:flex;flex-direction:column;gap:5px;min-width:300px;font-family:sans-serif;background:white;border:1px solid black;user-select:none;-webkit-user-select:none;">
  <div class="topbar" style="display:flex;align-items:center;padding-bottom:5px;justify-content:space-between;gap:20px;">
    <h3 id="title" style="margin:0;padding:0;"></h3>
    <button style="aspect-ratio:1/1;" id="close">x</button>
  </div>
  <div style="display:flex;gap:10px;align-items:center;">
    <p id="translation" style="margin:0;padding:0;"></p>
    <i><small id="phonetic" style="margin:0;padding:0;"></small></i>
  </div>
  <div style="padding-top:10px;min-width:100%;width:0;overflow-wrap:break-word;">
    <small style="margin:0;padding:0;" id="ai"></small>
  </div>
  <div class="actionbar">
    <button style="aspect-ratio:1/1;" id="adddictionary">+</button>
  </div>
</div>
  `;

  const element = document.createElement("div");
  element.innerHTML = html;

  let isDragging = false;
  let posX = 10;
  let posY = 10;

  const popup = element.children[0] as HTMLDivElement;
  popup.addEventListener("pointerdown", e => {
    if ((e.target as HTMLElement).closest("button, input, textarea, a")) return;

    isDragging = true
    popup.setPointerCapture(e.pointerId);
  });
  popup.addEventListener("pointerup", e => {
    isDragging = false;
    popup.releasePointerCapture(e.pointerId);
  });

  popup.addEventListener("pointermove", e => {
    if (!isDragging) return;
    posX += e.movementX;
    posY += e.movementY;
    popup.style.left = `${posX}px`;
    popup.style.top = `${posY}px`;
  });

  (element.querySelector("#title") as HTMLHeadingElement).innerText = translationResult.word;

  element.querySelector("#close")?.addEventListener("click", () => {
    element.remove();
  });

  (element.querySelector("#translation") as HTMLParagraphElement).innerText = translationResult.translation;
  (element.querySelector("#phonetic") as HTMLHeadingElement).innerText = translationResult.phonetic ?? "";
  (element.querySelector("#ai") as HTMLHeadingElement).innerText = translationResult.aiExplanation ?? "";

  const addDictionaryButton = element.querySelector("#adddictionary") as HTMLButtonElement;
  addDictionaryButton.addEventListener("click", () => {
    addDictionaryButton.disabled = true;
    browser.runtime.sendMessage({
      target: "addDictionary",
      data: translationResult
    }).then(r => {
      if (r === null) {
        addDictionaryButton.innerText = "✔";
        return;
      }
      alert(r);
      addDictionaryButton.disabled = false;
    }).catch(e => {
      alert(e);
      addDictionaryButton.disabled = false;
    });
  });

  parent.appendChild(element);
}
