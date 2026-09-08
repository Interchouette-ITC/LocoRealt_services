import { inject } from '@angular/core';
import { CanActivateFn, Router } from '@angular/router';
import { map } from 'rxjs/operators';

import { AuthStore } from './auth.store';

export const staffGuard: CanActivateFn = () => {
  const auth = inject(AuthStore);
  const router = inject(Router);
  return auth.ensureStaff().pipe(
    map((ok) => {
      if (ok) {
        return true;
      }
      auth.clearSession();
      return router.createUrlTree(['/login']);
    }),
  );
};
