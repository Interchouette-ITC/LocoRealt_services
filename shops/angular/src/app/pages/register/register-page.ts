import { Component, inject, signal } from '@angular/core';
import { FormsModule } from '@angular/forms';
import { Router, RouterLink } from '@angular/router';

import { LocorealtApi } from '../../api/locorealt.api';
import { AuthStore } from '../../core/auth.store';
import { LocaleStore } from '../../i18n/locale.store';

@Component({
  selector: 'lr-register-page',
  imports: [FormsModule, RouterLink],
  template: `
    <div class="row justify-content-center">
      <div class="col-md-6">
        <h1 class="h3">{{ i18n.t('registerTitle') }}</h1>
        <form (ngSubmit)="submit()">
          <div class="row">
            <div class="col-md-6 mb-3">
              <label class="form-label" for="first">{{ i18n.t('firstName') }}</label>
              <input
                id="first"
                class="form-control"
                [(ngModel)]="firstName"
                name="first"
                required
              />
            </div>
            <div class="col-md-6 mb-3">
              <label class="form-label" for="last">{{ i18n.t('lastName') }}</label>
              <input id="last" class="form-control" [(ngModel)]="lastName" name="last" required />
            </div>
          </div>
          <div class="mb-3">
            <label class="form-label" for="email">{{ i18n.t('email') }}</label>
            <input
              id="email"
              class="form-control"
              type="email"
              [(ngModel)]="email"
              name="email"
              required
            />
          </div>
          <div class="mb-3">
            <label class="form-label" for="phone">{{ i18n.t('phone') }}</label>
            <input id="phone" class="form-control" [(ngModel)]="phone" name="phone" />
          </div>
          <div class="mb-3">
            <label class="form-label" for="password">{{ i18n.t('password') }}</label>
            <input
              id="password"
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
            {{ i18n.t('registerSubmit') }}
          </button>
        </form>
        <p class="mt-3">
          {{ i18n.t('alreadyRegistered') }}
          <a routerLink="/login">{{ i18n.t('loginSubmit') }}</a>
        </p>
      </div>
    </div>
  `,
})
export class RegisterPage {
  private readonly api = inject(LocorealtApi);
  private readonly auth = inject(AuthStore);
  private readonly router = inject(Router);
  readonly i18n = inject(LocaleStore);

  firstName = '';
  lastName = '';
  email = '';
  phone = '';
  password = '';
  readonly busy = signal(false);
  readonly error = signal<string | null>(null);

  submit(): void {
    this.busy.set(true);
    this.error.set(null);
    this.api
      .register({
        email: this.email,
        password: this.password,
        first_name: this.firstName,
        last_name: this.lastName,
        phone: this.phone || undefined,
      })
      .subscribe({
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
          this.error.set(this.i18n.t('registerError'));
        },
      });
  }
}
