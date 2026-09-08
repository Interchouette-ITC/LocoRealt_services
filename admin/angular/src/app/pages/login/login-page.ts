import { Component, inject, signal } from '@angular/core';
import { FormsModule } from '@angular/forms';
import { Router } from '@angular/router';

import { LocorealtAdminApi } from '../../api/locorealt-admin.api';
import { AuthStore } from '../../core/auth.store';
import { LocaleStore } from '../../i18n/locale.store';

@Component({
  selector: 'lr-login-page',
  imports: [FormsModule],
  template: `
    <div class="lr-container" style="max-width: 420px; padding: 3rem 0">
      <h1>{{ i18n.t('loginTitle') }}</h1>
      <p>{{ i18n.t('loginLead') }}</p>
      <form class="lr-panel" (ngSubmit)="submit()">
        <label class="lr-field"
          ><span>{{ i18n.t('email') }}</span>
          <input type="email" [(ngModel)]="email" name="email" required />
        </label>
        <label class="lr-field"
          ><span>{{ i18n.t('password') }}</span>
          <input type="password" [(ngModel)]="password" name="password" required />
        </label>
        @if (error()) {
          <p class="lr-error">{{ error() }}</p>
        }
        <button class="lr-btn" type="submit" [disabled]="busy()">
          {{ i18n.t('loginSubmit') }}
        </button>
      </form>
    </div>
  `,
})
export class LoginPage {
  private readonly api = inject(LocorealtAdminApi);
  private readonly auth = inject(AuthStore);
  private readonly router = inject(Router);
  readonly i18n = inject(LocaleStore);

  email = 'admin@locorealt.local';
  password = '';
  readonly busy = signal(false);
  readonly error = signal<string | null>(null);

  submit(): void {
    this.busy.set(true);
    this.error.set(null);
    this.api.login({ email: this.email, password: this.password }).subscribe({
      next: (token) => {
        this.auth.setSession(token.token);
        this.auth.ensureStaff().subscribe({
          next: (ok) => {
            this.busy.set(false);
            if (!ok) {
              this.auth.clearSession();
              this.error.set(this.i18n.t('staffRequired'));
              return;
            }
            void this.router.navigateByUrl('/');
          },
        });
      },
      error: () => {
        this.busy.set(false);
        this.error.set(this.i18n.t('loginError'));
      },
    });
  }
}
