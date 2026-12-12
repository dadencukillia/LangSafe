interface SelectionData {
  word: string,
  context: string,
  sourceUrl: string
}

export function getSelectionData(): SelectionData|null {
  const selection = window.getSelection();
  if (!selection) return null;

  return {
    word: selection.toString(),
    context: selection.focusNode?.textContent ?? selection.toString(),
    sourceUrl: location.href.toString()
  }
}

export const addSelectionListener = (callback: () => void) => {
  document.addEventListener("selectionchange", callback);
}
