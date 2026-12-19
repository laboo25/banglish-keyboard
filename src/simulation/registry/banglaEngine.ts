// Mirrors keyboard/src/registry/bangla_engine.rs 1:1.
// Reference spec: OmicronLab Avro Phonetic / OpenBangla Keyboard (open source).

const BANGLA_DICTIONARY: ReadonlyArray<readonly [string, string]> = [
  ["ami", "আমি"],
  ["amra", "আমরা"],
  ["amar", "আমার"],
  ["apni", "আপনি"],
  ["apnar", "আপনার"],
  ["tumi", "তুমি"],
  ["tomar", "তোমার"],
  ["bangla", "বাংলা"],
  ["bangladesh", "বাংলাদেশ"],
  ["bhasha", "ভাষা"],
  ["likhi", "লিখি"],
  ["likhte", "লিখতে"],
  ["bhalo", "ভালো"],
  ["dhonnobad", "ধন্যবাদ"],
  ["shuvo", "শুভ"],
  ["shokal", "সকাল"],
  ["raat", "রাত"],
  ["kemon", "কেমন"],
  ["achen", "আছেন"],
  ["achi", "আছি"],
  ["kotha", "কথা"],
  ["boi", "বই"],
  ["desh", "দেশ"],
  ["sonar", "সোনার"],
  ["computer", "কম্পিউটার"],
  ["keyboard", "কীবোর্ড"],
  ["windows", "উইন্ডোজ"],
  ["prem", "প্রেম"],
  ["shanti", "শান্তি"],
  ["shopno", "স্বপ্ন"],
  ["manush", "মানুষ"],
  ["bondhu", "বন্ধু"],
  ["shomoy", "সময়"],
  ["shobdo", "শব্দ"],
  ["kintu", "কিন্তু"],
  ["nomoskar", "নমস্কার"],
  ["salam", "সালাম"],
  ["kobita", "কবিতা"],
  ["gaan", "গান"],
  ["jibon", "জীবন"],
  ["choto", "ছোট"],
  ["boro", "বড়"],
  ["sundor", "সুন্দর"],
  ["shohoz", "সহজ"],
  ["bishwo", "বিশ্ব"],
  ["borno", "বর্ণ"],
  ["gram", "গ্রাম"],
  ["sotyo", "সত্য"],
];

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

export function getBanglaSuggestions(buffer: string): string[] {
  if (!buffer) {
    return ["আমি", "বাংলা", "ধন্যবাদ", "ভালো", "কেমন"];
  }
  const lower = buffer.toLowerCase();
  const primary = transliterateBangla(buffer);
  const results = [primary];

  for (const [latin, bn] of BANGLA_DICTIONARY) {
    if (latin.startsWith(lower) && !results.includes(bn)) {
      results.push(bn);
      if (results.length >= 5) break;
    }
  }
  return results;
}
