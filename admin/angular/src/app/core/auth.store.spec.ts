import { TestBed } from '@angular/core/testing';

import { LocorealtAdminApi } from '../api/locorealt-admin.api';
import { AuthStore } from './auth.store';

describe('AuthStore', () => {
  beforeEach(() => {
    localStorage.clear();
    TestBed.configureTestingModule({
      providers: [
        AuthStore,
        { provide: LocorealtAdminApi, useValue: { me: vi.fn(), logout: vi.fn() } },
      ],
    });
  });

  it('starts unauthenticated', () => {
    expect(TestBed.inject(AuthStore).isAuthenticated()).toBe(false);
  });
});
