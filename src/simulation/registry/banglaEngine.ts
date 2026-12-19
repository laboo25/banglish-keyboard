// Mirrors keyboard/src/registry/bangla_engine.rs 1:1 for browser simulation.

const BANGLA_DICTIONARY: ReadonlyArray<readonly [string, string]> = [
  ["ami", "আমি"],
  ["amra", "আমরা"],
  ["apni", "আপনি"],
  ["tumi", "তুমি"],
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
  ["amar", "আমার"],
  ["tomar", "তোমার"],
  ["apnar", "আপনার"],
  ["nomoskar", "নমস্কার"],
  ["salam", "সালাম"],
  ["assalamualaikum", "আসসালামু আলাইকুম"],
  ["kobita", "কবিতা"],
  ["gaan", "গান"],
  ["jibon", "জীবন"],
  ["choto", "ছোট"],
  ["boro", "বড়"],
  ["sundor", "সুন্দর"],
  ["shohoz", "সহজ"],
];

const DIGRAPHS: ReadonlyArray<readonly [string, string, boolean]> = [
  ["ksh", "ক্ষ", true],
  ["ng", "ং", true],
  ["kh", "খ", true],
  ["gh", "ঘ", true],
  ["ch", "চ", true],
  ["jh", "ঝ", true],
  ["th", "থ", true],
  ["dh", "ধ", true],
  ["ph", "ফ", true],
  ["bh", "ভ", true],
  ["sh", "শ", true],
  ["Sh", "ষ", true],
  ["Th", "ঠ", true],
  ["Dh", "ঢ", true],
  ["Ch", "ছ", true],
  ["Ng", "ঙ", true],
  ["rr", "ড়", true],
  ["Rh", "ঢ়", true],
  ["oi", "ৈ", false],
  ["ou", "ৌ", false],
  ["OO", "ঊ", false],
  ["II", "ঈ", false],
];

const INDEP_DIGRAPHS: Record<string, string> = {
  oi: "ঐ",
  ou: "ঔ",
  OO: "ঊ",
  II: "ঈ",
};

const CONSONANT_MAP: Record<string, string> = {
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
  r: "র", R: "ড়",
  l: "ল", L: "ল",
  s: "স", S: "শ",
  h: "হ", H: "হ",
  y: "য়", Y: "য়",
  x: "ক্স", X: "ক্স",
};

const VOWEL_KAR: Record<string, string> = {
  a: "া", i: "ি", I: "ী", u: "ু", U: "ূ", e: "ে", o: "", O: "ো", w: "ও", W: "ও",
};

const VOWEL_INDEP: Record<string, string> = {
  a: "আ", i: "ই", I: "ঈ", u: "উ", U: "ঊ", e: "এ", o: "অ", O: "ও", w: "ও", W: "ও",
};

export function transliterateBangla(input: string): string {
  if (!input) return "";
  let out = "";
  let i = 0;
  let afterConsonant = false;

  while (i < input.length) {
    const rem = input.slice(i);
    let matched = false;

    for (const [pat, glyph, isCons] of DIGRAPHS) {
      if (rem.startsWith(pat)) {
        if (!isCons && !afterConsonant && INDEP_DIGRAPHS[pat]) {
          out += INDEP_DIGRAPHS[pat];
        } else {
          out += glyph;
        }
        afterConsonant = isCons;
        i += pat.length;
        matched = true;
        break;
      }
    }
    if (matched) continue;

    const ch = input[i];
    if (ch in VOWEL_KAR) {
      out += afterConsonant ? VOWEL_KAR[ch] : VOWEL_INDEP[ch];
      afterConsonant = false;
    } else if (ch in CONSONANT_MAP) {
      out += CONSONANT_MAP[ch];
      afterConsonant = true;
    } else if (ch === ".") {
      out += "।";
      afterConsonant = false;
    } else if (ch === "^") {
      out += "ঁ";
      afterConsonant = false;
    } else if (ch === ":") {
      out += "ঃ";
      afterConsonant = false;
    } else {
      out += ch;
      afterConsonant = false;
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
