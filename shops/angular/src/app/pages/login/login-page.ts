import { Component, inject, signal } from '@angular/core';
import { FormsModule } from '@angular/forms';
import { Router, RouterLink } from '@angular/router';

import { LocorealtApi } from '../../api/locorealt.api';
import { AuthStore } from '../../core/auth.store';
import { LocaleStore } from '../../i18n/locale.store';

@Component({
  selector: 'lr-login-page',
  imports: [FormsModule, RouterLink],
  template: `
    <div class="row justify-content-center">
      <div class="col-md-5">
        <h1 class="h3">{{ i18n.t('loginTitle') }}</h1>
        <form (ngSubmit)="submit()">
          <div class="mb-3">
            <label class="form-label" for="login-email">{{ i18n.t('email') }}</label>
            <input
              id="login-email"
              class="form-control"
              type="email"
              [(ngModel)]="email"
              name="email"
              required
            />
          </div>
          <div class="mb-3">
            <label class="form-label" for="login-password">{{ i18n.t('password') }}</label>
            <input
              id="login-password"
              class="form-control"
              type="password"
              [(ngModel)]="password"
              name="password"
              required
            />
          </div>
          @if (error()) {
            <p class="text-danger">{{ error() }}</p>
          }
          <button class="btn btn-primary" type="submit" [disabled]="busy()">
            {{ i18n.t('loginSubmit') }}
          </button>
        </form>
        <p class="mt-3">
          <a routerLink="/register">{{ i18n.t('createAccount') }}</a>
        </p>
      </div>
    </div>
  `,
})
export class LoginPage {
  private readonly api = inject(LocorealtApi);
  private readonly auth = inject(AuthStore);
  private readonly router = inject(Router);
  readonly i18n = inject(LocaleStore);

  email = '';
  password = '';
  readonly busy = signal(false);
  readonly error = signal<string | null>(null);

  submit(): void {
    this.busy.set(true);
    this.error.set(null);
    this.api.login({ email: this.email, password: this.password }).subscribe({
      next: (token) => {
        this.auth.setSession(token.token);
        this.auth.refreshMe().subscribe({
          next: () => {
            this.busy.set(false);
            void this.router.navigateByUrl('/my-listings');
          },
          error: () => {
            this.busy.set(false);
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
