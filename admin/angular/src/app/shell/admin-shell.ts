import { Component, inject } from '@angular/core';
import { Router, RouterLink, RouterLinkActive, RouterOutlet } from '@angular/router';

import { AuthStore } from '../core/auth.store';
import { LangSwitch } from '../i18n/lang-switch';
import { LocaleStore } from '../i18n/locale.store';

@Component({
  selector: 'lr-admin-shell',
  imports: [RouterOutlet, RouterLink, RouterLinkActive, LangSwitch],
  template: `
    <div class="shell">
      <header class="top">
        <div class="lr-container bar">
          <a routerLink="/" class="brand">{{ i18n.t('brand') }}</a>
          <nav>
            <a routerLink="/categories" routerLinkActive="active">{{ i18n.t('navCategories') }}</a>
            <a routerLink="/geo" routerLinkActive="active">{{ i18n.t('navGeo') }}</a>
            <a routerLink="/users" routerLinkActive="active">{{ i18n.t('navUsers') }}</a>
            <a routerLink="/listings" routerLinkActive="active">{{ i18n.t('navListings') }}</a>
            <lr-lang-switch />
            <button type="button" class="lr-btn secondary" (click)="logout()">
              {{ i18n.t('navLogout') }}
            </button>
          </nav>
        </div>
      </header>
      <main class="lr-container main">
        @if (auth.me(); as me) {
          <p class="who">
            {{ i18n.t('signedInAs', { email: me.email, roles: me.roles.join(', ') }) }}
          </p>
        }
        <router-outlet />
      </main>
    </div>
  `,
  styles: `
    .top {
      border-bottom: 1px solid var(--lr-line);
      background: rgba(238, 242, 244, 0.92);
      position: sticky;
      top: 0;
      z-index: 10;
    }
    .bar {
      display: flex;
      justify-content: space-between;
      gap: 1rem;
      align-items: center;
      padding: 0.85rem 0;
      flex-wrap: wrap;
    }
    .brand {
      font-family: var(--lr-display);
      font-weight: 600;
      font-size: 1.15rem;
    }
    nav {
      display: flex;
      flex-wrap: wrap;
      gap: 0.7rem;
      align-items: center;
    }
    nav a.active {
      color: var(--lr-accent);
      font-weight: 600;
    }
    .main {
      padding: 1.2rem 0 2.5rem;
    }
    .who {
      color: var(--lr-muted);
      font-size: 0.9rem;
      margin: 0 0 1rem;
    }
  `,
})
export class AdminShell {
  readonly auth = inject(AuthStore);
  readonly i18n = inject(LocaleStore);
  private readonly router = inject(Router);

  logout(): void {
    this.auth.logout().subscribe({
      next: () => void this.router.navigateByUrl('/login'),
    });
  }
}
