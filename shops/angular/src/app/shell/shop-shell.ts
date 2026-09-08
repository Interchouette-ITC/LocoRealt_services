import { Component, OnInit, inject } from '@angular/core';
import { RouterLink, RouterLinkActive, RouterOutlet } from '@angular/router';

import { AuthStore } from '../core/auth.store';
import { LangSwitch } from '../i18n/lang-switch';
import { LocaleStore } from '../i18n/locale.store';

@Component({
  selector: 'lr-shop-shell',
  imports: [RouterOutlet, RouterLink, RouterLinkActive, LangSwitch],
  template: `
    <header>
      <nav class="navbar navbar-expand-lg navbar-dark shadow-sm px-0">
        <div class="container">
          <a class="navbar-brand fw-bold d-flex align-items-center gap-2" routerLink="/">
            <i class="bi bi-house-door-fill text-warning"></i>
            <span>{{ i18n.t('brand') }}</span>
          </a>

          <button
            class="navbar-toggler"
            type="button"
            data-bs-toggle="collapse"
            data-bs-target="#navbarNav"
            aria-controls="navbarNav"
            aria-expanded="false"
            [attr.aria-label]="i18n.t('navCatalog')"
          >
            <span class="navbar-toggler-icon"></span>
          </button>

          <div class="collapse navbar-collapse" id="navbarNav">
            <ul class="navbar-nav me-auto gap-1">
              <li class="nav-item">
                <a
                  class="nav-link"
                  routerLink="/"
                  routerLinkActive="active"
                  [routerLinkActiveOptions]="{ exact: true }"
                >
                  <i class="bi bi-list-ul"></i> {{ i18n.t('navCatalog') }}
                </a>
              </li>
            </ul>

            <ul class="navbar-nav align-items-center gap-2">
              <li class="nav-item">
                <lr-lang-switch />
              </li>
              @if (auth.isAuthenticated()) {
                <li class="nav-item">
                  <a class="nav-link" routerLink="/my-listings" routerLinkActive="active">
                    <i class="bi bi-card-list"></i> {{ i18n.t('navMyListings') }}
                  </a>
                </li>
                <li class="nav-item">
                  <button
                    type="button"
                    class="nav-link btn btn-link text-danger"
                    (click)="logout()"
                  >
                    <i class="bi bi-box-arrow-right"></i> {{ i18n.t('navLogout') }}
                  </button>
                </li>
              } @else {
                <li class="nav-item">
                  <a class="nav-link" routerLink="/login" routerLinkActive="active">
                    <i class="bi bi-box-arrow-in-right"></i> {{ i18n.t('navLogin') }}
                  </a>
                </li>
                <li class="nav-item">
                  <a class="nav-link" routerLink="/register" routerLinkActive="active">
                    <i class="bi bi-person-plus"></i> {{ i18n.t('navRegister') }}
                  </a>
                </li>
              }
            </ul>
          </div>
        </div>
      </nav>
    </header>

    <main class="container" data-fade>
      <router-outlet />
    </main>

    <footer class="mt-auto py-4 border-top border-secondary">
      <div class="container">
        <div class="row gy-4">
          <div class="col-md-6">
            <h5>{{ i18n.t('brand') }}</h5>
            <p>{{ i18n.t('footerTagline') }}</p>
          </div>
          <div class="col-md-6">
            <h5>{{ i18n.t('footerNav') }}</h5>
            <ul class="list-unstyled mb-0">
              <li>
                <a routerLink="/">{{ i18n.t('footerHome') }}</a>
              </li>
              <li>
                <a routerLink="/">{{ i18n.t('navCatalog') }}</a>
              </li>
            </ul>
          </div>
        </div>
        <hr class="my-3 border-secondary" />
        <div class="text-center small">
          &copy; {{ year }} - <strong>{{ i18n.t('brand') }}</strong
          >. {{ i18n.t('footerRights') }}
        </div>
      </div>
    </footer>
  `,
})
export class ShopShell implements OnInit {
  readonly auth = inject(AuthStore);
  readonly i18n = inject(LocaleStore);
  readonly year = new Date().getFullYear();

  ngOnInit(): void {
    if (this.auth.isAuthenticated() && !this.auth.me()) {
      this.auth.refreshMe().subscribe({ error: () => this.auth.clearSession() });
    }
  }

  logout(): void {
    this.auth.logout().subscribe({
      error: () => this.auth.clearSession(),
    });
  }
}
