import { Injectable, computed, inject, signal } from '@angular/core';
import { tap } from 'rxjs/operators';

import { LocorealtApi } from '../api/locorealt.api';
import { MeResponse } from '../api/models';

const TOKEN_KEY = 'locorealt.shop.token';

@Injectable({ providedIn: 'root' })
export class AuthStore {
  private readonly api = inject(LocorealtApi);
  private readonly tokenSignal = signal<string | null>(localStorage.getItem(TOKEN_KEY));
  private readonly meSignal = signal<MeResponse | null>(null);

  readonly token = this.tokenSignal.asReadonly();
  readonly me = this.meSignal.asReadonly();
  readonly isAuthenticated = computed(() => !!this.tokenSignal());

  setSession(token: string): void {
    localStorage.setItem(TOKEN_KEY, token);
    this.tokenSignal.set(token);
  }

  clearSession(): void {
    localStorage.removeItem(TOKEN_KEY);
    this.tokenSignal.set(null);
    this.meSignal.set(null);
  }

  refreshMe() {
    return this.api.me().pipe(tap((profile) => this.meSignal.set(profile)));
  }

  logout() {
    return this.api.logout().pipe(tap(() => this.clearSession()));
  }
}
