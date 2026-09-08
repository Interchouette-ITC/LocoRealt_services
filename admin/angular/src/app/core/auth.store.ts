import { Injectable, computed, inject, signal } from '@angular/core';
import { Observable, of } from 'rxjs';
import { catchError, map, switchMap, tap } from 'rxjs/operators';

import { LocorealtAdminApi } from '../api/locorealt-admin.api';
import { MeResponse } from '../api/models';

const TOKEN_KEY = 'locorealt.admin.token';
const STAFF_ROLES = new Set(['Admin', 'Agent']);

@Injectable({ providedIn: 'root' })
export class AuthStore {
  private readonly api = inject(LocorealtAdminApi);
  private readonly tokenSignal = signal<string | null>(localStorage.getItem(TOKEN_KEY));
  private readonly meSignal = signal<MeResponse | null>(null);

  readonly token = this.tokenSignal.asReadonly();
  readonly me = this.meSignal.asReadonly();
  readonly isAuthenticated = computed(() => !!this.tokenSignal());
  readonly isStaff = computed(() => {
    const roles = this.meSignal()?.roles ?? [];
    return roles.some((role) => STAFF_ROLES.has(role));
  });

  setSession(token: string): void {
    localStorage.setItem(TOKEN_KEY, token);
    this.tokenSignal.set(token);
  }

  clearSession(): void {
    localStorage.removeItem(TOKEN_KEY);
    this.tokenSignal.set(null);
    this.meSignal.set(null);
  }

  refreshMe(): Observable<MeResponse> {
    return this.api.me().pipe(tap((profile) => this.meSignal.set(profile)));
  }

  ensureStaff(): Observable<boolean> {
    if (!this.tokenSignal()) {
      return of(false);
    }
    if (this.meSignal()) {
      return of(this.isStaff());
    }
    return this.refreshMe().pipe(
      map(() => this.isStaff()),
      catchError(() => {
        this.clearSession();
        return of(false);
      }),
    );
  }

  logout(): Observable<void> {
    return this.api.logout().pipe(
      switchMap(() => of(undefined)),
      tap(() => this.clearSession()),
      catchError(() => {
        this.clearSession();
        return of(undefined);
      }),
    );
  }
}
