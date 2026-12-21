// Mirrors keyboard/src/registry/word_dict.rs 1:1.
import rawDict from "../../../keyboard/config/bangla_dict.json";
import rawBnWords from "../../../keyboard/config/bangla_words.txt?raw";
import rawEnWords from "../../../keyboard/config/english_words.txt?raw";

export interface UserDictEntry {
  latin: string;
  word: string;
}

const MAX_USER_DICT = 500;
const USER_DICT_STORAGE_KEY = "bornoboard_user_dict_v1";

/** Normalizes precomposed Bengali nukta letters (`ড়`/`ঢ়`/`য়`) to canonical Avro/BornoBoard forms. */
export function normalizeBangla(input: string): string {
  return input
    .replace(/\u09DC/g, "\u09A1\u09BC")
    .replace(/\u09DD/g, "\u09A2\u09BC")
    .replace(/\u09DF/g, "\u09AF\u09BC");
}

export const BANGLA_DICTIONARY: ReadonlyArray<readonly [string, string]> = (
  rawDict as unknown as ReadonlyArray<readonly [string, string]>
).map(([latin, bn]) => [latin, normalizeBangla(bn)] as const);

export const BANGLA_WORDS: string[] = [];
const BANGLA_DICT_SET = new Set<string>();
for (const line of rawBnWords.split(/\r?\n/)) {
  const trimmed = line.trim();
  if (!trimmed) continue;
  const norm = normalizeBangla(trimmed);
  if (!BANGLA_DICT_SET.has(norm)) {
    BANGLA_DICT_SET.add(norm);
    BANGLA_WORDS.push(norm);
  }
}
for (const [, bn] of BANGLA_DICTIONARY) {
  BANGLA_DICT_SET.add(bn);
}

export const ENGLISH_DICTIONARY: string[] = [];
const ENGLISH_DICT_SET = new Set<string>();
for (const line of rawEnWords.split(/\r?\n/)) {
  const lower = line.trim().toLowerCase();
  if (lower && !ENGLISH_DICT_SET.has(lower)) {
    ENGLISH_DICT_SET.add(lower);
    ENGLISH_DICTIONARY.push(lower);
  }
}

export function loadUserDict(): UserDictEntry[] {
  try {
    const raw = window.localStorage.getItem(USER_DICT_STORAGE_KEY);
    if (!raw) return [];
    const parsed = JSON.parse(raw);
    if (!Array.isArray(parsed)) return [];
    return parsed.filter(
      (item): item is UserDictEntry =>
        typeof item?.latin === "string" && typeof item?.word === "string"
    );
  } catch {
    return [];
  }
}

export function saveUserDict(entries: UserDictEntry[]): void {
  try {
    window.localStorage.setItem(USER_DICT_STORAGE_KEY, JSON.stringify(entries));
  } catch {
    // Ignore storage quota or sandbox restrictions
  }
}

export function isWordInDictionary(word: string, userDict: UserDictEntry[] = []): boolean {
  const trimmed = word.trim();
  if (!trimmed) return true;
  const isAscii = /^[\x00-\x7F]+$/.test(trimmed);
  const lower = isAscii ? trimmed.toLowerCase() : "";
  if (isAscii && ENGLISH_DICT_SET.has(lower)) return true;
  const normBn = isAscii ? "" : normalizeBangla(trimmed);
  if (!isAscii && BANGLA_DICT_SET.has(normBn)) return true;
  return userDict.some((entry) =>
    isAscii && /^[\x00-\x7F]+$/.test(entry.word)
      ? entry.word.toLowerCase() === lower
      : normalizeBangla(entry.word) === normBn
  );
}

export function addUserDictEntry(
  entries: UserDictEntry[],
  rawLatin: string,
  rawWord: string
): UserDictEntry[] {
  const isRawAscii = /^[\x00-\x7F]+$/.test(rawWord.trim());
  const word = isRawAscii ? rawWord.trim() : normalizeBangla(rawWord.trim());
  if ([...word].length < 2) return entries;
  const latin = rawLatin.trim().toLowerCase();
  const lower = isRawAscii ? word.toLowerCase() : "";
  const exists = entries.some((entry) => {
    const sameWord =
      isRawAscii && /^[\x00-\x7F]+$/.test(entry.word)
        ? entry.word.toLowerCase() === lower
        : normalizeBangla(entry.word) === word;
    return sameWord && (!latin || entry.latin === latin);
  });
  if (exists) return entries;
  const next = [...entries, { latin, word }];
  return next.length > MAX_USER_DICT ? next.slice(next.length - MAX_USER_DICT) : next;
}

export function matchAsciiCasing(typed: string, candidate: string): string {
  if (!/^[\x00-\x7F]+$/.test(typed) || !/^[\x00-\x7F]+$/.test(candidate) || !typed) {
    return candidate;
  }
  if (typed.length >= 2 && typed === typed.toUpperCase() && /[A-Z]/.test(typed)) {
    return candidate.toUpperCase();
  }
  if (typed[0] === typed[0].toUpperCase() && /[A-Z]/.test(typed[0])) {
    return candidate[0].toUpperCase() + candidate.slice(1);
  }
  return candidate;
}
