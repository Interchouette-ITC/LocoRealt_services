import { Injectable, computed, signal } from '@angular/core';

import { Locale, MessageKey, messagesFr, messagesRu } from './messages';

export type { Locale };

const STORAGE_KEY = 'locorealt.admin.locale';

function readInitial(): Locale {
  const raw = localStorage.getItem(STORAGE_KEY);
  return raw === 'fr' ? 'fr' : 'ru';
}

@Injectable({ providedIn: 'root' })
export class LocaleStore {
  private readonly localeSignal = signal<Locale>(readInitial());

  readonly locale = this.localeSignal.asReadonly();
  readonly isRu = computed(() => this.localeSignal() === 'ru');
  readonly isFr = computed(() => this.localeSignal() === 'fr');

  setLocale(locale: Locale): void {
    this.localeSignal.set(locale);
    localStorage.setItem(STORAGE_KEY, locale);
    document.documentElement.lang = locale;
  }

  t(key: MessageKey, params: Record<string, string | number> = {}): string {
    const table = this.localeSignal() === 'fr' ? messagesFr : messagesRu;
    let text: string = table[key];
    for (const [name, value] of Object.entries(params)) {
      text = text.replaceAll(`{${name}}`, String(value));
    }
    return text;
  }
}
