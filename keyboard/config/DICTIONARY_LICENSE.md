# BornoBoard Dictionary Sources & Licenses

BornoBoard embeds 100% free, open-source dictionaries for offline Bangla and English suggestions and spell-status checks:

1. **`bangla_words.txt`** (34,093 verified, frequency-ordered Bangla words)
   - Frequency ordering sourced from **hermitdave/FrequencyWords** (`content/2018/bn/bn_50k.txt`, derived from OpenSubtitles 2018).
     - License: **CC-BY-SA-4.0** (content) / **MIT** (generator code).
     - URL: https://github.com/hermitdave/FrequencyWords
   - Cross-verified against **tahmid02016/bangla-wordlist** (`words.txt`, 454,650 Unicode Bangla words) to remove subtitle artifacts and typos.
     - License: **The Unlicense** (Public Domain).
     - URL: https://github.com/tahmid02016/bangla-wordlist
   - Merged with BornoBoard's curated phonetic vocabulary (`bangla_dict.json`) and normalized to standard Bengali Unicode (`ড়`, `ঢ়`, `য়`).

2. **`english_words.txt`** (12,061 frequency-ordered English words)
   - Sourced from **hermitdave/FrequencyWords** (`content/2018/en/en_50k.txt`, **CC-BY-SA-4.0**) merged with BornoBoard's curated tech and Bangladesh-context vocabulary.

3. **`bangla_dict.json`** (793 curated Avro phonetic Latin-to-Bangla pairs)
   - Maintained inside this repository for exact loanwords, chat shorthand, and phonetic shortcuts (e.g. `aap` → `অ্যাপ`, `dhonnobad` → `ধন্যবাদ`, `kmn` → `কেমন`).
