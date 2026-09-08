import { TestBed } from '@angular/core/testing';
import { of } from 'rxjs';

import { LocorealtApi } from '../api/locorealt.api';
import { AuthStore } from './auth.store';

describe('AuthStore', () => {
  let store: AuthStore;
  const api = {
    me: vi.fn(),
    logout: vi.fn(),
  };

  beforeEach(() => {
    localStorage.clear();
    api.me.mockReset();
    api.logout.mockReset();
    TestBed.configureTestingModule({
      providers: [AuthStore, { provide: LocorealtApi, useValue: api }],
    });
    store = TestBed.inject(AuthStore);
  });

  it('starts unauthenticated without a token', () => {
    expect(store.isAuthenticated()).toBe(false);
  });

  it('persists a session token', () => {
    store.setSession('tok-1');
    expect(store.token()).toBe('tok-1');
    expect(localStorage.getItem('locorealt.shop.token')).toBe('tok-1');
    expect(store.isAuthenticated()).toBe(true);
  });

  it('clears the session', () => {
    store.setSession('tok-1');
    store.clearSession();
    expect(store.token()).toBeNull();
    expect(localStorage.getItem('locorealt.shop.token')).toBeNull();
  });

  it('loads the profile into me', () => {
    api.me.mockReturnValue(
      of({
        id: 'u1',
        email: 'a@b.c',
        first_name: 'A',
        last_name: 'B',
        phone: '',
        roles: ['User'],
      }),
    );
    store.refreshMe().subscribe();
    expect(store.me()?.email).toBe('a@b.c');
  });
});
