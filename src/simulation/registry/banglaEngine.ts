// Mirrors keyboard/src/registry/bangla_engine.rs 1:1.
// Reference spec: OmicronLab Avro Phonetic / OpenBangla Keyboard (open source).
import {
  BANGLA_DICTIONARY,
  BANGLA_WORDS,
  ENGLISH_DICTIONARY,
  addUserDictEntry,
  isWordInDictionary,
  loadUserDict,
  matchAsciiCasing,
  normalizeBangla,
  saveUserDict,
  type UserDictEntry,
} from "./wordDict";

export {
  addUserDictEntry,
  isWordInDictionary,
  loadUserDict,
  normalizeBangla,
  saveUserDict,
  type UserDictEntry,
};

type TokenKind = "cons" | "vowel" | "other";

const NON_JOINING_CONS = new Set(["ং", "ঃ", "ঁ", "ৎ", "ড়", "ঢ়", "য়"]);

const SPECIAL_PATTERNS: ReadonlyArray<readonly [string, string, string, TokenKind, boolean]> = [
  ["rri", "ৃ", "ঋ", "vowel", false],
  ["kkh", "ক্ষ", "ক্ষ", "cons", true],
  ["ksh", "ক্ষ", "ক্ষ", "cons", true],
  ["chh", "ছ", "ছ", "cons", true],
  ["t`", "ৎ", "ৎ", "other", false],
  ["NG", "ঙ", "ঙ", "cons", true],
  ["Ng", "ঞ", "ঞ", "cons", true],
  ["ng", "ং", "ং", "other", false],
  ["kh", "খ", "খ", "cons", true],
  ["gh", "ঘ", "ঘ", "cons", true],
  ["ch", "চ", "চ", "cons", true],
  ["Ch", "ছ", "ছ", "cons", true],
  ["jh", "ঝ", "ঝ", "cons", true],
  ["th", "থ", "থ", "cons", true],
  ["Th", "ঠ", "ঠ", "cons", true],
  ["dh", "ধ", "ধ", "cons", true],
  ["Dh", "ঢ", "ঢ", "cons", true],
  ["ph", "ফ", "ফ", "cons", true],
  ["bh", "ভ", "ভ", "cons", true],
  ["sh", "শ", "শ", "cons", true],
  ["Sh", "ষ", "ষ", "cons", true],
  ["rr", "ড়", "ড়", "cons", false],
  ["Rh", "ঢ়", "ঢ়", "cons", false],
  ["aZa", "্যা", "অ্যা", "vowel", false],
  ["AZa", "্যা", "অ্যা", "vowel", false],
  ["aZ", "্যা", "অ্যা", "vowel", false],
  ["AZ", "্যা", "অ্যা", "vowel", false],
  ["oZ", "্য", "অ্য", "vowel", false],
  ["aa", "া", "আ", "vowel", false],
  ["Aa", "া", "আ", "vowel", false],
  ["AA", "া", "আ", "vowel", false],
  ["ee", "ী", "ঈ", "vowel", false],
  ["ii", "ী", "ঈ", "vowel", false],
  ["oo", "ু", "উ", "vowel", false],
  ["uu", "ূ", "ঊ", "vowel", false],
  ["oi", "ৈ", "ঐ", "vowel", false],
  ["OI", "ৈ", "ঐ", "vowel", false],
  ["ou", "ৌ", "ঔ", "vowel", false],
  ["OU", "ৌ", "ঔ", "vowel", false],
  ["OO", "ঊ", "ঊ", "vowel", false],
  ["II", "ঈ", "ঈ", "vowel", false],
  ["..", "..", "..", "other", false],
  [",,", "্", "্", "other", false],
];

const SINGLE_CONSONANTS: Record<string, string> = {
  k: "ক", K: "ক", q: "ক", Q: "ক",
  g: "গ", G: "গ",
  c: "চ", C: "চ",
  j: "জ", J: "জ",
  t: "ত", T: "ট",
  d: "দ", D: "ড",
  n: "ন", N: "ণ",
  p: "প", P: "প",
  f: "ফ", F: "ফ",
  b: "ব", B: "ব",
  v: "ভ", V: "ভ",
  m: "ম", M: "ম",
  z: "য", Z: "য",
  r: "র",
  l: "ল", L: "ল",
  s: "স", S: "শ",
  h: "হ", H: "হ",
  x: "ক্স", X: "ক্স",
};

const SINGLE_OTHER: Record<string, string> = {
  ".": "।",
  "^": "ঁ",
  ":": "ঃ",
  "$": "৳",
  "0": "০", "1": "১", "2": "২", "3": "৩", "4": "৪",
  "5": "৫", "6": "৬", "7": "৭", "8": "৮", "9": "৯",
};

export function transliterateBangla(input: string): string {
  if (!input) return "";
  let out = "";
  let i = 0;
  let prev: TokenKind = "other";
  let prevCanJoin = false;

  while (i < input.length) {
    const rem = input.slice(i);
    if (rem.startsWith("`")) {
      prev = "other";
      prevCanJoin = false;
      i += 1;
      continue;
    }

    const afterCons = prev === "cons";
    let matched = false;

    for (const [pat, dep, indep, kind, joins] of SPECIAL_PATTERNS) {
      if (rem.startsWith(pat)) {
        const glyph = afterCons ? dep : indep;
        if (afterCons && joins && prevCanJoin) out += "্";
        out += glyph;
        prev = kind;
        prevCanJoin = kind === "cons" && !NON_JOINING_CONS.has(glyph);
        i += pat.length;
        matched = true;
        break;
      }
    }
    if (matched) continue;

    const ch = input[i];
    if (ch === "a" || ch === "A") {
      out += afterCons ? "া" : "আ";
      prev = "vowel"; prevCanJoin = false;
    } else if (ch === "i") {
      out += afterCons ? "ি" : "ই";
      prev = "vowel"; prevCanJoin = false;
    } else if (ch === "I") {
      out += afterCons ? "ী" : "ঈ";
      prev = "vowel"; prevCanJoin = false;
    } else if (ch === "u") {
      out += afterCons ? "ু" : "উ";
      prev = "vowel"; prevCanJoin = false;
    } else if (ch === "U") {
      out += afterCons ? "ূ" : "ঊ";
      prev = "vowel"; prevCanJoin = false;
    } else if (ch === "e" || ch === "E") {
      out += afterCons ? "ে" : "এ";
      prev = "vowel"; prevCanJoin = false;
    } else if (ch === "o") {
      out += afterCons ? "" : "অ";
      prev = "vowel"; prevCanJoin = false;
    } else if (ch === "O") {
      out += afterCons ? "ো" : "ও";
      prev = "vowel"; prevCanJoin = false;
    } else if (ch === "y") {
      if (afterCons && prevCanJoin) out += "্";
      out += afterCons ? "য" : "য়";
      prev = "cons"; prevCanJoin = afterCons;
    } else if (ch === "Y") {
      out += "য়";
      prev = "cons"; prevCanJoin = false;
    } else if (ch === "w" || ch === "W") {
      if (afterCons) {
        if (prevCanJoin) out += "্";
        out += "ব";
        prev = "cons"; prevCanJoin = true;
      } else {
        out += "ও";
        prev = "vowel"; prevCanJoin = false;
      }
    } else if (ch === "R") {
      out += "ড়";
      prev = "cons"; prevCanJoin = false;
    } else if (ch in SINGLE_CONSONANTS) {
      if (afterCons && prevCanJoin) out += "্";
      const glyph = SINGLE_CONSONANTS[ch];
      out += glyph;
      prev = "cons";
      prevCanJoin = !NON_JOINING_CONS.has(glyph);
    } else if (ch in SINGLE_OTHER) {
      out += SINGLE_OTHER[ch];
      prev = "other";
      prevCanJoin = false;
    } else {
      out += ch;
      prev = "other";
      prevCanJoin = false;
    }
    i += 1;
  }

  return out;
}

/** Computes minimal (backspaces, insert) diff in Unicode code points for live phonetic typing. */
export function computeLiveDiff(prev: string, next: string): { backspaces: number; insert: string } {
  const prevChars = Array.from(prev);
  const nextChars = Array.from(next);
  let matched = 0;
  while (
    matched < prevChars.length &&
    matched < nextChars.length &&
    prevChars[matched] === nextChars[matched]
  ) {
    matched += 1;
  }
  return {
    backspaces: prevChars.length - matched,
    insert: nextChars.slice(matched).join(""),
  };
}

export interface RecentWordEntry {
  word: string;
  count: number;
  lastUsed: number;
}

const MAX_RECENT_WORDS = 64;
const RECENT_STORAGE_KEY = "bornoboard_recent_words_v1";

export function loadRecentWords(): RecentWordEntry[] {
  try {
    const raw = window.localStorage.getItem(RECENT_STORAGE_KEY);
    if (!raw) return [];
    const parsed = JSON.parse(raw);
    if (!Array.isArray(parsed)) return [];
    return parsed.filter(
      (item): item is RecentWordEntry =>
        typeof item?.word === "string" &&
        typeof item?.count === "number" &&
        typeof item?.lastUsed === "number"
    );
  } catch {
    return [];
  }
}

export function saveRecentWords(entries: RecentWordEntry[]): void {
  try {
    window.localStorage.setItem(RECENT_STORAGE_KEY, JSON.stringify(entries));
  } catch {
    // Ignore storage quota or sandbox restrictions
  }
}

export function recordRecentWord(
  entries: RecentWordEntry[],
  rawWord: string
): RecentWordEntry[] {
  const cleaned = rawWord
    .trim()
    .replace(/^[^\p{L}\p{N}\u0980-\u09FF]+|[^\p{L}\p{N}\u0980-\u09FF]+$/gu, "");
  if ([...cleaned].length < 2) return entries;

  const isAscii = /^[\x00-\x7F]+$/.test(cleaned);
  const lower = isAscii ? cleaned.toLowerCase() : "";
  const now = Date.now();
  const existing = entries.find((e) =>
    isAscii && /^[\x00-\x7F]+$/.test(e.word)
      ? e.word.toLowerCase() === lower
      : e.word === cleaned
  );
  let next: RecentWordEntry[];
  if (existing) {
    next = entries.map((e) =>
      e === existing ? { word: cleaned, count: e.count + 1, lastUsed: now } : e
    );
  } else {
    next = [...entries, { word: cleaned, count: 1, lastUsed: now }];
    if (next.length > MAX_RECENT_WORDS) {
      next.sort((a, b) => a.count - b.count || a.lastUsed - b.lastUsed);
      next = next.slice(1);
    }
  }
  return next;
}

function rankRecentWords(entries: RecentWordEntry[]): RecentWordEntry[] {
  return [...entries].sort((a, b) => b.count - a.count || b.lastUsed - a.lastUsed);
}

/** Normalizes common phonetic variants (`aap`/`app` -> `ap`, `bhasha`/`bhasa` -> `vasa`). */
export function phoneticSkeleton(input: string): string {
  const replaced = input
    .toLowerCase()
    .replaceAll("ph", "f")
    .replaceAll("bh", "v")
    .replaceAll("sh", "s")
    .replaceAll("kh", "k")
    .replaceAll("gh", "g")
    .replaceAll("th", "t")
    .replaceAll("dh", "d")
    .replaceAll("ch", "c")
    .replaceAll("ck", "k")
    .replaceAll("ee", "i")
    .replaceAll("oo", "u")
    .replaceAll("aa", "a")
    .replaceAll("q", "k")
    .replaceAll("z", "j")
    .replaceAll("w", "u");
  let out = "";
  let last = "";
  for (const ch of replaced) {
    if (ch !== last) {
      out += ch;
      last = ch;
    }
  }
  return out;
}

/**
 * Suggestions for Fixed Bangla (`bn-fixed`) and English (`en-qwerty`) while typing `plainWord`.
 * Always prioritizes most-used recent words -> user custom dict -> embedded BN or EN dictionary.
 */
export function getPlainSuggestions(
  plainWord: string,
  recentWords: RecentWordEntry[] = [],
  includeBnDictOrMode: boolean | "bn" | "en" | "none" = false,
  userDict: UserDictEntry[] = []
): string[] {
  const mode =
    includeBnDictOrMode === true ? "bn" : includeBnDictOrMode === false ? "none" : includeBnDictOrMode;
  const rankedRecent = rankRecentWords(recentWords);
  if (!plainWord) {
    return [];
  }
  const MAX_TYPING_SUGGESTIONS = 18;
  const lower = plainWord.toLowerCase();
  const isPlainAscii = /^[\x00-\x7F]+$/.test(plainWord);
  const isBangla = (w: string): boolean => /[\u0980-\u09FF]/.test(w);
  const isAscii = (w: string): boolean => /^[\x00-\x7F]+$/.test(w);
  const normPlain = isPlainAscii ? "" : normalizeBangla(plainWord);
  const results: string[] = [];

  const pushUnique = (raw: string): boolean => {
    const candidate = matchAsciiCasing(plainWord, raw);
    const dup = results.some((r) =>
      isPlainAscii && isAscii(r) && isAscii(candidate)
        ? r.toLowerCase() === candidate.toLowerCase()
        : r === candidate
    );
    if (!dup) results.push(candidate);
    return results.length >= MAX_TYPING_SUGGESTIONS;
  };

  if (mode === "en" && isPlainAscii) {
    for (const entry of rankedRecent) {
      if (isAscii(entry.word) && entry.word.toLowerCase().startsWith(lower) && pushUnique(entry.word)) {
        return results;
      }
    }
    for (const entry of userDict) {
      if (isAscii(entry.word) && entry.word.toLowerCase().startsWith(lower) && pushUnique(entry.word)) {
        return results;
      }
    }
    for (const en of ENGLISH_DICTIONARY) {
      if (en.startsWith(lower) && pushUnique(en)) break;
    }
  } else if (mode === "bn" && !isPlainAscii && normPlain) {
    for (const entry of rankedRecent) {
      if (isBangla(entry.word) && normalizeBangla(entry.word).startsWith(normPlain) && pushUnique(entry.word)) {
        return results;
      }
    }
    for (const entry of userDict) {
      if (isBangla(entry.word) && normalizeBangla(entry.word).startsWith(normPlain) && pushUnique(entry.word)) {
        return results;
      }
    }
    for (const bn of BANGLA_WORDS) {
      if (bn.startsWith(normPlain) && pushUnique(bn)) break;
    }
  }
  return results;
}

/**
 * Returns live phonetic + matching recent/dictionary Bangla candidates while typing.
 * Stays empty when idle until typing begins (Gboard behavior).
 */
export function getBanglaSuggestions(
  buffer: string,
  recentWords: RecentWordEntry[] = [],
  userDict: UserDictEntry[] = []
): string[] {
  const rankedRecent = rankRecentWords(recentWords);
  if (!buffer) {
    return [];
  }

  const lower = buffer.toLowerCase();
  const skel = phoneticSkeleton(lower);
  const primary = transliterateBangla(buffer);
  const results = [primary];

  const MAX_TYPING_SUGGESTIONS = 18;
  const allDict: ReadonlyArray<readonly [string, string]> = [
    ...userDict.map((e) => [e.latin, e.word] as const),
    ...BANGLA_DICTIONARY,
  ];

  // Match dictionary entries for this phonetic input so user's MOST-USED words jump straight up
  const dictMatch = (bn: string): boolean =>
    allDict.some(([latin, word]) => {
      if (word !== bn) return false;
      return (
        (latin.length > 0 && latin === lower) ||
        (skel.length > 0 && latin.length > 0 && phoneticSkeleton(latin) === skel) ||
        (latin.length > 0 && latin.startsWith(lower)) ||
        word.startsWith(primary) ||
        (skel.length >= 2 && latin.length > 0 && phoneticSkeleton(latin).startsWith(skel))
      );
    });

  const isBangla = (w: string): boolean => /[\u0980-\u09FF]/.test(w);

  // 1. Most-used recent Bangla words matching prefix OR matching this phonetic dictionary input
  for (const entry of rankedRecent) {
    if (!isBangla(entry.word)) continue;
    const matchesRecent = entry.word.startsWith(primary) || dictMatch(entry.word);
    if (matchesRecent && !results.includes(entry.word)) {
      results.push(entry.word);
      if (results.length >= MAX_TYPING_SUGGESTIONS) return results;
    }
  }

  // 2. Exact Latin dictionary hits first (user custom + built-in)
  for (const [latin, bn] of allDict) {
    if (latin && latin === lower && !results.includes(bn)) {
      results.push(bn);
      if (results.length >= MAX_TYPING_SUGGESTIONS) return results;
    }
  }

  // 3. Exact phonetic-skeleton hits (e.g. "aap"/"Aap"/"app" -> "অ্যাপ", "dhonobad" -> "ধন্যবাদ")
  if (skel) {
    for (const [latin, bn] of allDict) {
      if (latin && phoneticSkeleton(latin) === skel && !results.includes(bn)) {
        results.push(bn);
        if (results.length >= MAX_TYPING_SUGGESTIONS) return results;
      }
    }
  }

  // 4. Prefix matches in curated Avro pairs (Latin or Bangla prefix)
  for (const [latin, bn] of allDict) {
    if (((latin && latin.startsWith(lower)) || bn.startsWith(primary)) && !results.includes(bn)) {
      results.push(bn);
      if (results.length >= MAX_TYPING_SUGGESTIONS) return results;
    }
  }

  // 5. Prefix matches across full 34k frequency-ordered Bangla dictionary
  for (const bn of BANGLA_WORDS) {
    if (bn.startsWith(primary) && !results.includes(bn)) {
      results.push(bn);
      if (results.length >= MAX_TYPING_SUGGESTIONS) return results;
    }
  }

  // 6. Phonetic-skeleton prefix matches for relaxed spelling variants
  if (skel.length >= 2) {
    for (const [latin, bn] of allDict) {
      if (latin && phoneticSkeleton(latin).startsWith(skel) && !results.includes(bn)) {
        results.push(bn);
        if (results.length >= MAX_TYPING_SUGGESTIONS) break;
      }
    }
  }
  return results;
}
