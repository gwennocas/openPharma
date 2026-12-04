export type Locale = "en" | "pt-BR";
export type Theme = "light" | "dark";
export const preferences = $state<{ locale: Locale; theme: Theme }>({ locale: "en", theme: "light" });
