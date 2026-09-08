import { Component, OnInit, inject, signal } from '@angular/core';
import { FormsModule } from '@angular/forms';

import { LocorealtAdminApi } from '../../api/locorealt-admin.api';
import { AdminUser } from '../../api/models';
import { LocaleStore } from '../../i18n/locale.store';

const ALL_ROLES = ['Admin', 'Agent', 'User'] as const;

@Component({
  selector: 'lr-users-page',
  imports: [FormsModule],
  template: `
    <h1>{{ i18n.t('usersTitle') }}</h1>
    @if (error()) {
      <p class="lr-error">{{ error() }}</p>
    }
    <table class="lr-table">
      <thead>
        <tr>
          <th>{{ i18n.t('colEmail') }}</th>
          <th>{{ i18n.t('colName') }}</th>
          <th>{{ i18n.t('colRoles') }}</th>
          <th></th>
        </tr>
      </thead>
      <tbody>
        @for (user of users(); track user.id) {
          <tr>
            <td>{{ user.email }}</td>
            <td>{{ user.first_name }} {{ user.last_name }}</td>
            <td>
              @for (role of allRoles; track role) {
                <label style="margin-right: 0.75rem">
                  <input
                    type="checkbox"
                    [checked]="hasRole(user, role)"
                    (change)="toggleRole(user, role, $event)"
                  />
                  {{ role }}
                </label>
              }
            </td>
            <td>
              <button class="lr-btn" type="button" (click)="saveRoles(user)">
                {{ i18n.t('saveRoles') }}
              </button>
            </td>
          </tr>
        }
      </tbody>
    </table>
  `,
})
export class UsersPage implements OnInit {
  private readonly api = inject(LocorealtAdminApi);
  readonly i18n = inject(LocaleStore);

  readonly users = signal<AdminUser[]>([]);
  readonly drafts = signal<Record<string, string[]>>({});
  readonly error = signal<string | null>(null);
  readonly allRoles = ALL_ROLES;

  ngOnInit(): void {
    this.reload();
  }

  reload(): void {
    this.api.listUsers().subscribe({
      next: (page) => {
        this.users.set(page.items);
        const next: Record<string, string[]> = {};
        for (const user of page.items) {
          next[user.id] = [...user.roles];
        }
        this.drafts.set(next);
      },
      error: () => this.error.set(this.i18n.t('loadFailed')),
    });
  }

  hasRole(user: AdminUser, role: string): boolean {
    return (this.drafts()[user.id] ?? user.roles).includes(role);
  }

  toggleRole(user: AdminUser, role: string, event: Event): void {
    const checked = (event.target as HTMLInputElement).checked;
    const current = new Set(this.drafts()[user.id] ?? user.roles);
    if (checked) {
      current.add(role);
    } else {
      current.delete(role);
    }
    this.drafts.update((map) => ({ ...map, [user.id]: [...current] }));
  }

  saveRoles(user: AdminUser): void {
    const roles = this.drafts()[user.id] ?? user.roles;
    this.api.setUserRoles(user.id, roles).subscribe({
      next: () => this.reload(),
      error: () => this.error.set(this.i18n.t('saveRolesFailed')),
    });
  }
}
