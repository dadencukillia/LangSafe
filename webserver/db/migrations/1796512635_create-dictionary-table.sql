CREATE TABLE IF NOT EXISTS dictionary (
  word TEXT PRIMARY KEY NOT NULL,
  source_url TEXT,
  context TEXT NOT NULL,
  translation TEXT NOT NULL,
  translated_lang TEXT NOT NULL,
  ai_explanation TEXT NOT NULL,
  phonetic TEXT,
  meanings TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_dictionary_word ON dictionary(word);
CREATE INDEX IF NOT EXISTS idx_dictionary_translated_lang ON dictionary(translated_lang);
