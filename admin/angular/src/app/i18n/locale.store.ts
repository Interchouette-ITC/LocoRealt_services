import { Injectable, computed, inject, signal } from '@angular/core';
import { HttpClient } from '@angular/common/http';
import { Observable, firstValueFrom, map, tap } from 'rxjs';

import { environment } from '../../environments/environment';
import { ApiClient } from '../api/api-client';
import { Locale, MessageKey } from './keys';

export type { Locale, MessageKey };

const STORAGE_KEY = 'locorealt.locale';

interface CatalogueResponse {
  locale: string;
  domain: string;
  messages: Record<string, string>;
}

function readInitial(): Locale {
  const raw = localStorage.getItem(STORAGE_KEY);
  return raw === 'fr' ? 'fr' : 'ru';
}

@Injectable({ providedIn: 'root' })
export class LocaleStore {
  private readonly http = inject(HttpClient);
  private readonly api = inject(ApiClient);
  private readonly localeSignal = signal<Locale>(readInitial());
  private readonly messagesSignal = signal<Record<string, string>>({});
  private readonly domain = environment.i18nDomain;

  readonly locale = this.localeSignal.asReadonly();
  readonly isRu = computed(() => this.localeSignal() === 'ru');
  readonly isFr = computed(() => this.localeSignal() === 'fr');

  /** Loads the Serenade catalogue for the active locale. */
  reload(): Observable<void> {
    const locale = this.localeSignal();
    return this.http
      .get<CatalogueResponse>(this.api.url(`/v1/i18n/${locale}`), {
        params: { domain: this.domain },
      })
      .pipe(
        tap((body) => this.messagesSignal.set(body.messages ?? {})),
        map(() => undefined),
      );
  }

  setLocale(locale: Locale): void {
    this.localeSignal.set(locale);
    localStorage.setItem(STORAGE_KEY, locale);
    document.documentElement.lang = locale;
    void firstValueFrom(this.reload()).catch(() => undefined);
    void firstValueFrom(
      this.http.put(this.api.url('/v1/i18n/locale'), { locale }).pipe(map(() => undefined)),
    ).catch(() => undefined);
  }

  t(key: MessageKey, params: Record<string, string | number> = {}): string {
    let text: string = this.messagesSignal()[key] ?? key;
    for (const [name, value] of Object.entries(params)) {
      text = text.replaceAll(`{${name}}`, String(value));
    }
    return text;
  }
}

/** APP_INITIALIZER factory: fetch catalogues before first paint. */
export function initLocaleStore(store: LocaleStore): () => Promise<void> {
  return () => firstValueFrom(store.reload()).catch(() => undefined);
}
