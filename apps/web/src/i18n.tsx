import {
  createContext,
  useContext,
  useEffect,
  useMemo,
  useState,
  type ReactNode,
} from "react";
import en from "./locales/en";
import zhCN from "./locales/zh-CN";
import zhTW from "./locales/zh-TW";

export type Locale = "en" | "zh-TW" | "zh-CN";

const LOCALE_KEY = "althea.locale";

const resources = {
  en,
  "zh-TW": zhTW,
  "zh-CN": zhCN,
} as const;

type Messages = Record<string, unknown>;

type I18nContextValue = {
  locale: Locale;
  setLocale: (locale: Locale) => void;
  t: (key: string, vars?: Record<string, string | number>) => string;
  formatDate: (value: string | number | Date) => string;
  formatDateTime: (value: string | number | Date) => string;
  messages: Messages;
};

const I18nContext = createContext<I18nContextValue | null>(null);

function getNestedValue(messages: Messages, key: string): string {
  const result = key.split(".").reduce<unknown>((current, part) => {
    if (current && typeof current === "object" && part in current) {
      return (current as Record<string, unknown>)[part];
    }
    return undefined;
  }, messages);

  return typeof result === "string" ? result : key;
}

function interpolate(template: string, vars?: Record<string, string | number>) {
  if (!vars) {
    return template;
  }

  return template.replace(/\{(\w+)\}/g, (_, key: string) => {
    const value = vars[key];
    return value === undefined ? `{${key}}` : String(value);
  });
}

function resolveInitialLocale() {
  const stored = window.localStorage.getItem(LOCALE_KEY) as Locale | null;
  if (stored && stored in resources) {
    return stored;
  }

  const browser = window.navigator.language;
  if (browser.startsWith("zh-TW") || browser.startsWith("zh-HK")) {
    return "zh-TW" as const;
  }
  if (browser.startsWith("zh")) {
    return "zh-CN" as const;
  }
  return "en" as const;
}

export function I18nProvider({ children }: { children: ReactNode }) {
  const [locale, setLocaleState] = useState<Locale>(() => resolveInitialLocale());

  useEffect(() => {
    window.localStorage.setItem(LOCALE_KEY, locale);
    document.documentElement.lang = locale;
  }, [locale]);

  const value = useMemo<I18nContextValue>(() => {
    const messages = resources[locale] as Messages;

    return {
      locale,
      setLocale: (nextLocale) => setLocaleState(nextLocale),
      t: (key, vars) => interpolate(getNestedValue(messages, key), vars),
      formatDate: (value) =>
        new Intl.DateTimeFormat(locale, {
          year: "numeric",
          month: "short",
          day: "numeric",
        }).format(new Date(value)),
      formatDateTime: (value) =>
        new Intl.DateTimeFormat(locale, {
          year: "numeric",
          month: "short",
          day: "numeric",
          hour: "2-digit",
          minute: "2-digit",
        }).format(new Date(value)),
      messages,
    };
  }, [locale]);

  return <I18nContext.Provider value={value}>{children}</I18nContext.Provider>;
}

export function useI18n() {
  const context = useContext(I18nContext);
  if (!context) {
    throw new Error("useI18n must be used within I18nProvider");
  }
  return context;
}

export function getStoredLocale(): Locale | null {
  const stored = window.localStorage.getItem(LOCALE_KEY);
  if (stored === "en" || stored === "zh-TW" || stored === "zh-CN") {
    return stored;
  }
  return null;
}
