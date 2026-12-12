function urlJoin(a: string, b: string): string {
  return a.replace(/\/$/, "") + "/" + b.replace(/^\//, "");
}

export interface TranslateRequest {
  word: string,
  context: string,
  translateTo: string,
  sourceUrl?: string,
}

export interface TranslationResult {
  word: string,
  sourceUrl?: string,
  context: string,
  translation: string,
  translatedLang: string,
  aiExplanation: string,
  phonetic?: string,
  meanings: {
    partOfSpeech: string,
    definitions: {
      definition: string,
      synonyms: string[],
      antonyms: string[],
      example?: string
    }[],
    synonyms: string[],
    antonyms: string[]
  }[]
}

export async function sendTranslationRequest(
  host: string, apiKey: string,
  payload: TranslateRequest
): Promise<TranslationResult> {
  return fetch(urlJoin(host, "translate"), {
    method: "POST",
    body: JSON.stringify(payload),
    headers: {
      "Content-Type": "application/json",
      "Authorization": `Bearer ${apiKey}`
    }
  })
    .then(r => r.json())
    .then(j => j["data"]);
}

export async function sendPutDictionaryRequest(
  host: string, apiKey: string,
  payload: TranslationResult
): Promise<string|null> {
  return fetch(urlJoin(host, "dictionary"), {
    method: "PUT",
    body: JSON.stringify(payload),
    headers: {
      "Content-Type": "application/json",
      "Authorization": `Bearer ${apiKey}`
    }
  })
    .then(r => r.json())
    .then(j => j["ok"] === true ? null : j["message"])
    .catch(e => String(e));
}

export async function sendGetDictionaryRequest(
  host: string, apiKey: string,
): Promise<TranslationResult[]> {
  return fetch(urlJoin(host, "dictionary"), {
    method: "GET",
    headers: {
      "Authorization": `Bearer ${apiKey}`
    }
  })
    .then(r => r.json())
    .then(j => j["data"]);
}

export async function sendDeleteDictionaryWordRequest(
  host: string, apiKey: string,
  word: string
): Promise<boolean> {
  return fetch(urlJoin(host, `dictionary/${encodeURIComponent(word)}`), {
    method: "DELETE",
    headers: {
      "Authorization": `Bearer ${apiKey}`
    }
  })
    .then(r => r.json())
    .then(j => j["ok"])
    .catch(() => false);
}
