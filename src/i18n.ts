import { english } from "./locales/en";
import { indonesian } from "./locales/id";

export type AppLanguage = "zh-CN" | "en" | "id";

const LANGUAGE_STORAGE_KEY = "maam_language";
const translations: Readonly<Record<AppLanguage, Readonly<Record<string, string>>>> = {
  "zh-CN": {} as Readonly<Record<string, string>>,
  en: english,
  id: indonesian,
};

function loadLanguage(): AppLanguage {
  try {
    const saved = localStorage.getItem(LANGUAGE_STORAGE_KEY);
    if (saved === "zh-CN" || saved === "en" || saved === "id") return saved;
  } catch {
  }
  const navLang = navigator.language.toLowerCase();
  if (navLang.startsWith("zh")) return "zh-CN";
  if (navLang.startsWith("id") || navLang.startsWith("in")) return "id";
  return "en";
}

let language = loadLanguage();
document.documentElement.lang = language;

export function getLanguage(): AppLanguage {
  return language;
}

export function setLanguage(next: AppLanguage): void {
  language = next;
  document.documentElement.lang = next;
  try {
    localStorage.setItem(LANGUAGE_STORAGE_KEY, next);
  } catch {
  }
}

export function escapeHtml(value: string): string {
  return value
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;")
    .replace(/'/g, "&#39;");
}

type MessageValue = string | number | boolean | null | undefined;

function interpolate(message: string, values: MessageValue[]): string {
  if (values.length === 0) return message;
  return message.replace(/\{(\d+)\}/g, (placeholder, index) =>
    Number(index) < values.length ? String(values[Number(index)]) : placeholder
  );
}

export function t(source: string, ...values: MessageValue[]): string {
  const dict = translations[language];
  const message = dict && Object.hasOwn(dict, source) ? dict[source] : source;
  return interpolate(message, values);
}

export function tHtml(source: string, ...values: MessageValue[]): string {
  const dict = translations[language];
  const message = dict && Object.hasOwn(dict, source) ? escapeHtml(dict[source]) : source;
  return interpolate(message, values);
}
