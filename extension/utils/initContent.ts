import { showTranslationCard } from "@/components/translationCard";
import type { ContentScriptContext } from "wxt/utils/content-script-context";

type windowRef = { __langsafe?: boolean };

export function getLangSafeState(): boolean|undefined {
  return (window as unknown as windowRef).__langsafe;
}

export function setLangSafeState(newState: boolean) {
  (window as unknown as windowRef).__langsafe = newState;
  alert(newState ? "LangSafe activated!" : "LangSafe disactivated");
}

export function toggleLangSafeState() {
  (window as unknown as windowRef).__langsafe = !(window as unknown as windowRef).__langsafe;
  alert(getLangSafeState() ? "LangSafe activated!" : "LangSafe disactivated");
}

export async function initContent(ctx: ContentScriptContext) {
  browser.runtime.onMessage.addListener((msg: {
    target: string
  }) => {
    if (msg.target === "toggle") {
      toggleLangSafeState();
    }
  });

  const ui = await createShadowRootUi(ctx, {
    name: "langsafe-tooltip",
    position: "inline",
    anchor: "body",
    onMount(uiContainer, _shadow, _shadowHost) {
      const element = document.createElement("div");
      element.className = "tooltip";
      uiContainer.appendChild(element);
      return element;
    },
  });

  ui.mount();

  addSelectionListener(() => {
    const tooltip = ui.uiContainer.querySelector(".tooltip");
    if (!tooltip) return;

    const selectionData = getSelectionData();
    const selectionPosition = window.getSelection()?.getRangeAt(0).getBoundingClientRect();

    if (getLangSafeState() && selectionData && selectionPosition && selectionData.word.length > 0) {
      const yOffset = selectionPosition.y < 100 ? 25 : -25;
      const x = window.scrollX + selectionPosition.x;
      const y = window.scrollY + selectionPosition.y + yOffset;
      tooltip.innerHTML = `<button style="position:absolute;left:${x}px;top:${y}px">Translate</button>`;
      const button = tooltip.querySelector("button");
      button?.addEventListener("click", async () => {
        button.remove();
        const response = await browser.runtime.sendMessage({
          target: "translate",
          data: selectionData
        });
        if (response) {
          showTranslationCard(response, ui.uiContainer);
        }
      });
    } else {
      tooltip.innerHTML = "";
    }
  });
}
