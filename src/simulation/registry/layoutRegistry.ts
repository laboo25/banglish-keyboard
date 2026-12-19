export type LayoutId = "bn-phonetic" | "bn-fixed" | "en-qwerty" | "bn-symbols" | "emoji";

export type KeyKind =
  | "char"
  | "shift"
  | "backspace"
  | "space"
  | "enter"
  | "symbols"
  | "lang"
  | "emoji";

export interface KeySpec {
  id: string;
  label: string;
  shiftLabel?: string;
  hint?: string;
  alts?: string[];
  kind: KeyKind;
  weight?: number;
}

export interface LayoutSpec {
  id: LayoutId;
  label: string;
  shortLabel: string;
  rows: KeySpec[][];
}

const k = (
  label: string,
  opts?: { shiftLabel?: string; hint?: string; alts?: string[]; weight?: number; id?: string }
): KeySpec => ({
  id: opts?.id ?? `k-${label}`,
  label,
  shiftLabel: opts?.shiftLabel,
  hint: opts?.hint,
  alts: opts?.alts,
  kind: "char",
  weight: opts?.weight ?? 1,
});

const action = (id: string, label: string, kind: KeyKind, weight = 1.35): KeySpec => ({
  id,
  label,
  kind,
  weight,
});

export const KEYBOARD_LAYOUTS: Record<Exclude<LayoutId, "emoji">, LayoutSpec> = {
  "bn-phonetic": {
    id: "bn-phonetic",
    label: "বাংলা ফোনেটিক (অভ্র)",
    shortLabel: "অভ্র",
    rows: [
      [
        k("q", { hint: "ক", alts: ["ক", "ক্ষ", "১"] }),
        k("w", { hint: "ও", alts: ["ও", "ঔ", "২"] }),
        k("e", { hint: "ে", alts: ["এ", "ৈ", "৩"] }),
        k("r", { hint: "র", alts: ["র", "ড়", "ঢ়", "৪"] }),
        k("t", { hint: "ত", shiftLabel: "T", alts: ["ত", "ট", "থ", "ঠ", "৫"] }),
        k("y", { hint: "য়", alts: ["য়", "য", "৬"] }),
        k("u", { hint: "ু", shiftLabel: "U", alts: ["ু", "ূ", "উ", "ঊ", "৭"] }),
        k("i", { hint: "ি", shiftLabel: "I", alts: ["ি", "ী", "ই", "ঈ", "৮"] }),
        k("o", { hint: "ো", shiftLabel: "O", alts: ["অ", "ও", "ৌ", "৯"] }),
        k("p", { hint: "প", alts: ["প", "ফ", "০"] }),
      ],
      [
        k("a", { hint: "া", alts: ["া", "আ", "অ্যা"] }),
        k("s", { hint: "স", shiftLabel: "S", alts: ["স", "শ", "ষ"] }),
        k("d", { hint: "দ", shiftLabel: "D", alts: ["দ", "ড", "ধ", "ঢ"] }),
        k("f", { hint: "ফ", alts: ["ফ", "প"] }),
        k("g", { hint: "গ", alts: ["গ", "ঘ", "ঙ"] }),
        k("h", { hint: "হ", alts: ["হ", "ঃ", "্"] }),
        k("j", { hint: "জ", alts: ["জ", "ঝ", "জ্ঞ"] }),
        k("k", { hint: "ক", alts: ["ক", "খ", "ক্ষ"] }),
        k("l", { hint: "ল", alts: ["ল", "ৃ"] }),
      ],
      [
        action("shift", "⇧", "shift", 1.38),
        k("z", { hint: "য", alts: ["য", "্য", "ৎ"] }),
        k("x", { hint: "ক্স", alts: ["ক্স", "ক্ষ"] }),
        k("c", { hint: "চ", shiftLabel: "C", alts: ["চ", "ছ"] }),
        k("v", { hint: "ভ", alts: ["ভ", "ব"] }),
        k("b", { hint: "ব", alts: ["ব", "ভ"] }),
        k("n", { hint: "ন", shiftLabel: "N", alts: ["ন", "ণ", "ং", "ঁ"] }),
        k("m", { hint: "ম", alts: ["ম", "ং"] }),
        action("backspace", "⌫", "backspace", 1.48),
      ],
      [
        action("symbols", "?১২৩", "symbols", 1.38),
        action("emoji", "☺", "emoji", 0.95),
        action("lang", "কখ", "lang", 0.95),
        action("space", "বাংলা (অভ্র)", "space", 4.1),
        k("।", { hint: ".", alts: [".", ",", "?", "!", "৳"] }),
        action("enter", "↵", "enter", 1.48),
      ],
    ],
  },
  "bn-fixed": {
    id: "bn-fixed",
    label: "বাংলা বোর্ড (কখ)",
    shortLabel: "কখ",
    rows: [
      [
        k("ক", { shiftLabel: "খ", hint: "খ", alts: ["ক", "খ", "ক্ষ", "১"] }),
        k("গ", { shiftLabel: "ঘ", hint: "ঘ", alts: ["গ", "ঘ", "ঙ", "২"] }),
        k("চ", { shiftLabel: "ছ", hint: "ছ", alts: ["চ", "ছ", "৩"] }),
        k("জ", { shiftLabel: "ঝ", hint: "ঝ", alts: ["জ", "ঝ", "জ্ঞ", "৪"] }),
        k("ট", { shiftLabel: "ঠ", hint: "ঠ", alts: ["ট", "ঠ", "৫"] }),
        k("ড", { shiftLabel: "ঢ", hint: "ঢ", alts: ["ড", "ঢ", "ড়", "ঢ়", "৬"] }),
        k("ত", { shiftLabel: "থ", hint: "থ", alts: ["ত", "থ", "ৎ", "৭"] }),
        k("দ", { shiftLabel: "ধ", hint: "ধ", alts: ["দ", "ধ", "৮"] }),
        k("ন", { shiftLabel: "ণ", hint: "ণ", alts: ["ন", "ণ", "ঙ", "৯"] }),
        k("প", { shiftLabel: "ফ", hint: "ফ", alts: ["প", "ফ", "০"] }),
      ],
      [
        k("ব", { shiftLabel: "ভ", hint: "ভ", alts: ["ব", "ভ"] }),
        k("ম", { shiftLabel: "ং", hint: "ং", alts: ["ম", "ং", "ঁ"] }),
        k("য", { shiftLabel: "য়", hint: "য়", alts: ["য", "য়", "্য"] }),
        k("র", { shiftLabel: "ড়", hint: "ড়", alts: ["র", "ড়", "ঢ়", "ৃ"] }),
        k("ল", { shiftLabel: "ঃ", hint: "ঃ", alts: ["ল", "ঃ"] }),
        k("শ", { shiftLabel: "ষ", hint: "ষ", alts: ["শ", "ষ", "স"] }),
        k("স", { shiftLabel: "হ", hint: "হ", alts: ["স", "হ", "শ"] }),
        k("হ", { shiftLabel: "ঁ", hint: "ঁ", alts: ["হ", "ঁ", "ঃ"] }),
        k("্", { shiftLabel: "ৎ", hint: "হসন্ত", alts: ["্", "ঁ", "ং", "ঃ", "ৎ"] }),
      ],
      [
        action("shift", "⇧", "shift", 1.25),
        k("া", { shiftLabel: "আ", hint: "আ", alts: ["া", "আ", "অ"] }),
        k("ি", { shiftLabel: "ই", hint: "ই", alts: ["ি", "ই"] }),
        k("ী", { shiftLabel: "ঈ", hint: "ঈ", alts: ["ী", "ঈ"] }),
        k("ু", { shiftLabel: "উ", hint: "উ", alts: ["ু", "উ"] }),
        k("ূ", { shiftLabel: "ঊ", hint: "ঊ", alts: ["ূ", "ঊ"] }),
        k("ে", { shiftLabel: "এ", hint: "এ", alts: ["ে", "এ", "ৈ", "ঐ"] }),
        k("ো", { shiftLabel: "ও", hint: "ও", alts: ["ো", "ও", "ৌ", "ঔ"] }),
        action("backspace", "⌫", "backspace", 1.38),
      ],
      [
        action("symbols", "?১২৩", "symbols", 1.38),
        action("emoji", "☺", "emoji", 0.95),
        action("lang", "EN", "lang", 0.95),
        action("space", "বাংলা (কখ)", "space", 4.1),
        k("।", { hint: ".", alts: [".", ",", "?", "!", "৳"] }),
        action("enter", "↵", "enter", 1.48),
      ],
    ],
  },
  "en-qwerty": {
    id: "en-qwerty",
    label: "English (QWERTY)",
    shortLabel: "EN",
    rows: [
      ["q", "w", "e", "r", "t", "y", "u", "i", "o", "p"].map((ch, idx) =>
        k(ch, { shiftLabel: ch.toUpperCase(), hint: String((idx + 1) % 10) })
      ),
      ["a", "s", "d", "f", "g", "h", "j", "k", "l"].map((ch) =>
        k(ch, { shiftLabel: ch.toUpperCase() })
      ),
      [
        action("shift", "⇧", "shift", 1.38),
        ...["z", "x", "c", "v", "b", "n", "m"].map((ch) =>
          k(ch, { shiftLabel: ch.toUpperCase() })
        ),
        action("backspace", "⌫", "backspace", 1.48),
      ],
      [
        action("symbols", "?123", "symbols", 1.38),
        action("emoji", "☺", "emoji", 0.95),
        action("lang", "অভ্র", "lang", 0.95),
        action("space", "English", "space", 4.1),
        k(".", { hint: ",", alts: [",", "?", "!", "-", "_"] }),
        action("enter", "↵", "enter", 1.48),
      ],
    ],
  },
  "bn-symbols": {
    id: "bn-symbols",
    label: "সংখ্যা ও চিহ্ন",
    shortLabel: "?১২৩",
    rows: [
      ["১", "২", "৩", "৪", "৫", "৬", "৭", "৮", "৯", "০"].map((d, idx) =>
        k(d, { hint: String((idx + 1) % 10), alts: [d, String((idx + 1) % 10)] })
      ),
      ["@", "#", "৳", "$", "%", "&", "-", "+", "(", ")"].map((s) => k(s)),
      [
        k("=", { weight: 1.38, alts: ["=", "±", "×", "÷"] }),
        ...["*", "\"", "'", ":", ";", "!", "?", "/"].map((s) => k(s)),
        action("backspace", "⌫", "backspace", 1.48),
      ],
      [
        action("symbols", "কখ", "symbols", 1.38),
        k(","),
        action("space", "স্পেস", "space", 4.3),
        k("।", { hint: ".", alts: [".", "…", "—"] }),
        action("enter", "↵", "enter", 1.48),
      ],
    ],
  },
};

export const EMOJI_REGISTRY: readonly string[] = [
  "😊", "❤️", "🙏", "👍", "🎉", "😂", "🥰", "🌟",
  "✨", "🔥", "🇧🇩", "🌸", "☕", "📚", "💻", "⌨️",
  "🎶", "🌈", "😎", "🤝", "💡", "🚀", "🕊️", "🌺",
];

export const QUICK_BANGLA_PHRASES: readonly string[] = [
  "ধন্যবাদ!",
  "কেমন আছেন?",
  "আমি ভালো আছি।",
  "শুভ সকাল!",
  "বাংলা আমার ভাষা।",
];
