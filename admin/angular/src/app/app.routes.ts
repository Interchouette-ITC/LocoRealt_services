import { Routes } from '@angular/router';

import { staffGuard } from './core/staff.guard';

export const routes: Routes = [
  {
    path: 'login',
    loadComponent: () => import('./pages/login/login-page').then((m) => m.LoginPage),
  },
  {
    path: '',
    canActivate: [staffGuard],
    loadComponent: () => import('./shell/admin-shell').then((m) => m.AdminShell),
    children: [
      { path: '', pathMatch: 'full', redirectTo: 'categories' },
      {
        path: 'categories',
        loadComponent: () =>
          import('./pages/categories/categories-page').then((m) => m.CategoriesPage),
      },
      {
        path: 'geo',
        loadComponent: () => import('./pages/geo/geo-page').then((m) => m.GeoPage),
      },
      {
        path: 'users',
        loadComponent: () => import('./pages/users/users-page').then((m) => m.UsersPage),
      },
      {
        path: 'listings',
        loadComponent: () => import('./pages/listings/listings-page').then((m) => m.ListingsPage),
      },
    ],
  },
  { path: '**', redirectTo: '' },
];
